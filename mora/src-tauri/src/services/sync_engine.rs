use crate::db::Database;
use crate::errors::MoraError;
use crate::services::crypto::CryptoService;
use crate::services::storage_connector::{RemoteObject, S3Connector, StorageConnectorTrait};
use crate::types::{ConflictItem, ConflictResolution, SyncAction, SyncMode, SyncProgress, SyncState};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};

pub struct SyncEngine {
    db: Arc<Database>,
    crypto: Arc<CryptoService>,
    connector: RwLock<Option<Arc<dyn StorageConnectorTrait>>>,
    mode: RwLock<SyncMode>,
    state: RwLock<SyncState>,
    sync_lock: Mutex<()>,
}

impl SyncEngine {
    pub fn new(db: Arc<Database>, crypto: Arc<CryptoService>) -> Self {
        SyncEngine {
            db,
            crypto,
            connector: RwLock::new(None),
            mode: RwLock::new(SyncMode::Manual),
            state: RwLock::new(SyncState::Idle),
            sync_lock: Mutex::new(()),
        }
    }

    /// Initialize connector from active storage config
    pub async fn init_connector(&self) -> Result<(), MoraError> {
        let config = self.db.get_active_storage_config()?;
        if let Some(cfg) = config {
            let endpoint = self.crypto.decrypt(&cfg.endpoint)?;
            let access_key = self.crypto.decrypt(&cfg.access_key)?;
            let secret_key = self.crypto.decrypt(&cfg.secret_key)?;
            let bucket = self.crypto.decrypt(&cfg.bucket)?;

            let connector = S3Connector::new(
                &endpoint,
                &access_key,
                &secret_key,
                &bucket,
                &cfg.region,
            )?;
            *self.connector.write().await = Some(Arc::new(connector));
        }
        Ok(())
    }

    /// Get current sync state
    pub async fn get_state(&self) -> SyncState {
        self.state.read().await.clone()
    }

    /// Set sync mode
    pub async fn set_mode(&self, mode: SyncMode) -> Result<(), MoraError> {
        *self.mode.write().await = mode.clone();
        self.db.set_setting(
            "sync_mode",
            &serde_json::to_string(&mode).map_err(|e| MoraError::Sync(e.to_string()))?,
        )?;
        Ok(())
    }

    /// Get current sync mode
    pub async fn get_mode(&self) -> SyncMode {
        self.mode.read().await.clone()
    }

    /// Trigger a full sync
    pub async fn trigger_sync(&self) -> Result<(), MoraError> {
        let _guard = self.sync_lock.lock().await;

        let connector = self.connector.read().await;
        let connector = connector
            .as_ref()
            .ok_or_else(|| MoraError::Sync("No storage configured".to_string()))?;

        // Update state to syncing
        *self.state.write().await = SyncState::Syncing {
            progress: SyncProgress::default(),
        };

        // Get local files
        let local_files = self.db.get_all_files()?;

        // Get remote objects
        let remote_objects = connector.list_objects("").await?;

        // Compute diff
        let actions = self.compute_diff(&local_files, &remote_objects);

        let total = actions.len() as u64;
        let mut completed = 0u64;

        for action in &actions {
            match action {
                SyncAction::Upload {
                    local_path,
                    remote_key,
                } => {
                    connector.upload_file(local_path, remote_key).await?;
                }
                SyncAction::Download {
                    remote_key,
                    local_path,
                } => {
                    connector.download_file(remote_key, local_path).await?;
                }
                SyncAction::DeleteRemote { remote_key } => {
                    connector.delete_object(remote_key).await?;
                }
                SyncAction::DeleteLocal { local_path } => {
                    tokio::fs::remove_file(local_path).await.ok();
                }
                SyncAction::Conflict { .. } => {
                    // Store conflict for user resolution
                }
            }
            completed += 1;
            *self.state.write().await = SyncState::Syncing {
                progress: SyncProgress {
                    total_files: total,
                    completed_files: completed,
                    total_bytes: 0,
                    transferred_bytes: 0,
                    current_file: None,
                },
            };
        }

        *self.state.write().await = SyncState::Idle;
        Ok(())
    }

    /// Compute diff between local and remote
    fn compute_diff(
        &self,
        local_files: &[crate::db::models::FileRow],
        remote_objects: &[RemoteObject],
    ) -> Vec<SyncAction> {
        let mut local_map: HashMap<String, &crate::db::models::FileRow> = HashMap::new();
        for f in local_files {
            if let Some(rp) = &f.remote_path {
                local_map.insert(rp.clone(), f);
            }
        }

        let mut remote_map: HashMap<String, &RemoteObject> = HashMap::new();
        for obj in remote_objects {
            remote_map.insert(obj.key.clone(), obj);
        }

        let mut actions = Vec::new();

        // Check all local files
        for (key, local) in &local_map {
            if let Some(remote) = remote_map.get(key) {
                // Both exist - compare hash
                let local_hash = local.content_hash.as_deref().unwrap_or("");
                if local_hash != remote.etag {
                    if local.updated_at > remote.last_modified + 2000 {
                        actions.push(SyncAction::Upload {
                            local_path: std::path::PathBuf::from(&local.local_path),
                            remote_key: key.clone(),
                        });
                    } else if remote.last_modified > local.updated_at + 2000 {
                        actions.push(SyncAction::Download {
                            remote_key: key.clone(),
                            local_path: std::path::PathBuf::from(&local.local_path),
                        });
                    } else {
                        actions.push(SyncAction::Conflict {
                            file_id: local.id.clone(),
                            local_hash: local_hash.to_string(),
                            remote_hash: remote.etag.clone(),
                        });
                    }
                }
            } else {
                // Only local exists - upload
                actions.push(SyncAction::Upload {
                    local_path: std::path::PathBuf::from(&local.local_path),
                    remote_key: key.clone(),
                });
            }
        }

        // Check remote-only files
        for (key, _remote) in &remote_map {
            if !local_map.contains_key(key) {
                // Only remote exists - download
                // Need to determine local path
                actions.push(SyncAction::Download {
                    remote_key: key.clone(),
                    local_path: std::path::PathBuf::from(key),
                });
            }
        }

        actions
    }

    /// Get conflicts list
    pub fn get_conflicts(&self) -> Result<Vec<ConflictItem>, MoraError> {
        // Query files with conflict status
        let files = self.db.get_all_files()?;
        let conflicts: Vec<ConflictItem> = files
            .iter()
            .filter(|f| f.sync_status == "conflict")
            .map(|f| ConflictItem {
                file_id: f.id.clone(),
                file_name: f.name.clone(),
                local_hash: f.content_hash.clone().unwrap_or_default(),
                remote_hash: String::new(),
                local_modified: f.updated_at,
                remote_modified: 0,
            })
            .collect();
        Ok(conflicts)
    }

    /// Resolve a conflict
    pub async fn resolve_conflict(
        &self,
        file_id: &str,
        resolution: &ConflictResolution,
    ) -> Result<(), MoraError> {
        let file = self.db.get_file_by_id(file_id)?;

        let connector = self.connector.read().await;
        let connector = connector
            .as_ref()
            .ok_or_else(|| MoraError::Sync("No storage configured".to_string()))?;

        match resolution {
            ConflictResolution::KeepLocal => {
                if let Some(rp) = &file.remote_path {
                    connector
                        .upload_file(std::path::Path::new(&file.local_path), rp)
                        .await?;
                }
            }
            ConflictResolution::KeepRemote => {
                if let Some(rp) = &file.remote_path {
                    connector
                        .download_file(rp, std::path::Path::new(&file.local_path))
                        .await?;
                }
            }
            ConflictResolution::KeepBoth => {
                // Download remote with conflict suffix
                if let Some(rp) = &file.remote_path {
                    let conflict_name = format!(
                        "{}_conflict_{}",
                        file.name.rsplit('.').last().unwrap_or(&file.name),
                        chrono::Utc::now().timestamp()
                    );
                    let conflict_path = std::path::Path::new(&file.local_path)
                        .parent()
                        .unwrap_or(std::path::Path::new("."))
                        .join(&conflict_name);
                    connector.download_file(rp, &conflict_path).await?;
                    // Upload local version
                    connector
                        .upload_file(std::path::Path::new(&file.local_path), rp)
                        .await?;
                }
            }
        }

        // Update file status to synced
        let mut updated = file;
        updated.sync_status = "synced".to_string();
        self.db.update_file(&updated)?;
        Ok(())
    }
}
