use crate::db::Database;
use crate::db::models::{FavoriteRow, FileRow, FolderRow, RecentFolderRow};
use crate::errors::MoraError;
use crate::types::{
    FavoriteItem, FileItem, FolderNode, MediaType, RecentFolderItem, SyncStatus,
    SUPPORTED_EXTENSIONS,
};
use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;

pub struct FolderManager {
    db: Arc<Database>,
}

impl FolderManager {
    pub fn new(db: Arc<Database>) -> Self {
        FolderManager { db }
    }

    /// Build complete folder tree
    pub fn get_folder_tree(&self) -> Result<Vec<FolderNode>, MoraError> {
        let all_folders = self.db.get_all_folders()?;
        Ok(build_tree(&all_folders, None))
    }

    /// Get direct children of a folder
    pub fn get_folder_children(&self, folder_id: &str) -> Result<Vec<FolderNode>, MoraError> {
        let children = self.db.get_children(folder_id)?;
        Ok(children.iter().map(|r| row_to_node(r, vec![])).collect())
    }

    /// Create a new folder
    pub fn create_folder(
        &self,
        parent_id: Option<&str>,
        name: &str,
    ) -> Result<FolderNode, MoraError> {
        validate_folder_name(name)?;

        let (parent_path, project_id) = if let Some(pid) = parent_id {
            let parent = self
                .db
                .get_folder_by_id(pid)
                .map_err(|_| MoraError::NotFound(format!("Parent folder not found: {}", pid)))?;
            (parent.path.clone(), parent.project_id.clone())
        } else {
            // Root level
            ("".to_string(), None)
        };

        let new_path = if parent_path.is_empty() {
            name.to_string()
        } else {
            format!("{}/{}", parent_path, name)
        };

        // Check uniqueness
        if let Some(_) = self.db.get_folder_by_path(&new_path)? {
            return Err(MoraError::Validation(format!(
                "Folder already exists: {}",
                new_path
            )));
        }

        // If folder belongs to a project, create the real directory on disk
        if let Some(ref proj_id) = project_id {
            let project = self.db.get_project_by_id(proj_id).map_err(|_| {
                MoraError::NotFound(format!("Project not found: {}", proj_id))
            })?;
            let real_path = std::path::Path::new(&project.root_path).join(&new_path);
            std::fs::create_dir_all(&real_path)?;
        }

        let now = chrono::Utc::now().timestamp_millis();
        let row = FolderRow {
            id: Uuid::new_v4().to_string(),
            parent_id: parent_id.map(|s| s.to_string()),
            name: name.to_string(),
            path: new_path,
            created_at: now,
            updated_at: now,
            remote_path: None,
            sync_status: "pending".to_string(),
            project_id,
        };

        self.db.insert_folder(&row)?;
        Ok(row_to_node(&row, vec![]))
    }

    /// Rename a folder
    pub fn rename_folder(
        &self,
        folder_id: &str,
        new_name: &str,
    ) -> Result<FolderNode, MoraError> {
        validate_folder_name(new_name)?;

        let folder = self
            .db
            .get_folder_by_id(folder_id)
            .map_err(|_| MoraError::NotFound(format!("Folder not found: {}", folder_id)))?;

        let old_path = folder.path.clone();
        let new_path = if let Some(last_sep) = old_path.rfind('/') {
            format!("{}/{}", &old_path[..last_sep], new_name)
        } else {
            new_name.to_string()
        };

        // If folder belongs to a project, rename the real directory on disk
        if let Some(ref proj_id) = folder.project_id {
            let project = self.db.get_project_by_id(proj_id).map_err(|_| {
                MoraError::NotFound(format!("Project not found: {}", proj_id))
            })?;
            let old_real = std::path::Path::new(&project.root_path).join(&old_path);
            let new_real = std::path::Path::new(&project.root_path).join(&new_path);
            if old_real.exists() {
                std::fs::rename(&old_real, &new_real)?;
            }
        }

        let now = chrono::Utc::now().timestamp_millis();
        let updated = FolderRow {
            name: new_name.to_string(),
            path: new_path.clone(),
            updated_at: now,
            sync_status: "pending".to_string(),
            ..folder
        };

        self.db.update_folder(&updated)?;
        // Update all descendant paths
        self.db.update_folder_paths_prefix(&old_path, &new_path)?;
        self.db.update_file_paths_prefix(&old_path, &new_path)?;

        Ok(row_to_node(&updated, vec![]))
    }

    /// Move folder to a new parent
    pub fn move_folder(
        &self,
        folder_id: &str,
        new_parent_id: &str,
    ) -> Result<FolderNode, MoraError> {
        let folder = self
            .db
            .get_folder_by_id(folder_id)
            .map_err(|_| MoraError::NotFound(format!("Folder not found: {}", folder_id)))?;

        let new_parent = self.db.get_folder_by_id(new_parent_id).map_err(|_| {
            MoraError::NotFound(format!("Target folder not found: {}", new_parent_id))
        })?;

        // Cycle detection: walk up from new_parent, must not find folder_id
        self.check_no_cycle(folder_id, new_parent_id)?;

        let old_path = folder.path.clone();
        let new_path = format!("{}/{}", new_parent.path, folder.name);

        let now = chrono::Utc::now().timestamp_millis();
        let updated = FolderRow {
            parent_id: Some(new_parent_id.to_string()),
            path: new_path.clone(),
            updated_at: now,
            sync_status: "pending".to_string(),
            ..folder
        };

        self.db.update_folder(&updated)?;
        self.db.update_folder_paths_prefix(&old_path, &new_path)?;
        self.db.update_file_paths_prefix(&old_path, &new_path)?;

        Ok(row_to_node(&updated, vec![]))
    }

    /// Copy folder and all contents
    pub fn copy_folder(
        &self,
        folder_id: &str,
        target_parent_id: &str,
    ) -> Result<FolderNode, MoraError> {
        let source = self
            .db
            .get_folder_by_id(folder_id)
            .map_err(|_| MoraError::NotFound(format!("Folder not found: {}", folder_id)))?;

        let _target_parent =
            self.db.get_folder_by_id(target_parent_id).map_err(|_| {
                MoraError::NotFound(format!("Target folder not found: {}", target_parent_id))
            })?;

        let new_root = self.create_folder(Some(target_parent_id), &source.name)?;

        // Recursively copy children
        let children = self.db.get_children(folder_id)?;
        for child in &children {
            self.copy_folder(&child.id, &new_root.id)?;
        }

        // Copy files
        let files = self.db.get_files_by_folder(folder_id)?;
        for file in &files {
            let new_file = FileRow {
                id: Uuid::new_v4().to_string(),
                folder_id: new_root.id.clone(),
                local_path: format!("{}/{}", new_root.path, file.name),
                sync_status: "pending".to_string(),
                ..file.clone()
            };
            self.db.insert_file(&new_file)?;
        }

        Ok(new_root)
    }

    /// Delete folder and all contents (cascade via DB foreign keys)
    pub fn delete_folder(&self, folder_id: &str) -> Result<(), MoraError> {
        let folder = self
            .db
            .get_folder_by_id(folder_id)
            .map_err(|_| MoraError::NotFound(format!("Folder not found: {}", folder_id)))?;

        // If folder belongs to a project, delete the real directory on disk
        if let Some(ref proj_id) = folder.project_id {
            let project = self.db.get_project_by_id(proj_id).map_err(|_| {
                MoraError::NotFound(format!("Project not found: {}", proj_id))
            })?;
            let real_path = std::path::Path::new(&project.root_path).join(&folder.path);
            if real_path.exists() {
                std::fs::remove_dir_all(&real_path)?;
            }
        }

        self.db.delete_folder(folder_id)?;
        Ok(())
    }

    // ---- Favorites ----
    pub fn add_favorite(&self, folder_id: &str) -> Result<FavoriteItem, MoraError> {
        let folder = self
            .db
            .get_folder_by_id(folder_id)
            .map_err(|_| MoraError::NotFound(format!("Folder not found: {}", folder_id)))?;

        let row = FavoriteRow {
            id: Uuid::new_v4().to_string(),
            folder_id: folder_id.to_string(),
            sort_order: 0,
            created_at: chrono::Utc::now().timestamp_millis(),
        };
        self.db.insert_favorite(&row)?;

        Ok(FavoriteItem {
            id: row.id,
            folder_id: folder_id.to_string(),
            folder_name: folder.name,
            folder_path: folder.path,
            sort_order: 0,
        })
    }

    pub fn remove_favorite(&self, folder_id: &str) -> Result<(), MoraError> {
        self.db.delete_favorite_by_folder(folder_id)?;
        Ok(())
    }

    pub fn get_favorites(&self) -> Result<Vec<FavoriteItem>, MoraError> {
        let rows = self.db.get_all_favorites()?;
        Ok(rows
            .into_iter()
            .map(|r| FavoriteItem {
                id: r.id,
                folder_id: r.folder_id,
                folder_name: r.folder_name,
                folder_path: r.folder_path,
                sort_order: r.sort_order,
            })
            .collect())
    }

    // ---- Recent folders ----
    pub fn record_access(&self, folder_id: &str) -> Result<(), MoraError> {
        // Verify folder exists
        let _folder = self
            .db
            .get_folder_by_id(folder_id)
            .map_err(|_| MoraError::NotFound(format!("Folder not found: {}", folder_id)))?;

        let row = RecentFolderRow {
            id: Uuid::new_v4().to_string(),
            folder_id: folder_id.to_string(),
            accessed_at: chrono::Utc::now().timestamp_millis(),
        };
        self.db.upsert_recent_folder(&row)?;
        Ok(())
    }

    pub fn get_recent_folders(&self) -> Result<Vec<RecentFolderItem>, MoraError> {
        let rows = self.db.get_recent_folders(5)?;
        Ok(rows
            .into_iter()
            .map(|r| RecentFolderItem {
                id: r.id,
                folder_id: r.folder_id,
                folder_name: r.folder_name,
                folder_path: r.folder_path,
                accessed_at: r.accessed_at,
            })
            .collect())
    }

    // ---- File operations ----

    /// List files in a folder.
    /// For project folders: reads directly from disk (always fresh).
    /// For non-project folders: reads from DB.
    pub fn list_files(&self, folder_id: &str) -> Result<Vec<FileItem>, MoraError> {
        let folder = self
            .db
            .get_folder_by_id(folder_id)
            .map_err(|_| MoraError::NotFound(format!("Folder not found: {}", folder_id)))?;

        if let Some(ref proj_id) = folder.project_id {
            return self.list_local_media(&folder, proj_id);
        }

        let rows = self.db.get_files_by_folder(folder_id)?;
        Ok(rows.iter().map(file_row_to_item).collect())
    }

    /// Read media files directly from the local directory for a project folder.
    fn list_local_media(
        &self,
        folder: &FolderRow,
        project_id: &str,
    ) -> Result<Vec<FileItem>, MoraError> {
        let project = self.db.get_project_by_id(project_id).map_err(|_| {
            MoraError::NotFound(format!("Project not found: {}", project_id))
        })?;

        let dir_path = if folder.path.is_empty() {
            PathBuf::from(&project.root_path)
        } else {
            PathBuf::from(&project.root_path).join(&folder.path)
        };

        if !dir_path.is_dir() {
            return Ok(vec![]);
        }

        let mut items: Vec<FileItem> = Vec::new();
        let entries = std::fs::read_dir(&dir_path).map_err(MoraError::FileSystem)?;

        for entry in entries {
            let entry = entry.map_err(MoraError::FileSystem)?;
            let ft = entry.file_type().map_err(MoraError::FileSystem)?;
            if !ft.is_file() {
                continue;
            }

            let path = entry.path();
            let ext = match path.extension() {
                Some(e) => e.to_string_lossy().to_lowercase(),
                None => continue,
            };

            if !SUPPORTED_EXTENSIONS.contains(&ext.as_str()) {
                continue;
            }

            let media_type = match MediaType::from_extension(&ext) {
                Some(mt) => mt,
                None => continue,
            };

            let file_name = entry.file_name().to_string_lossy().to_string();
            let metadata = std::fs::metadata(&path).map_err(MoraError::FileSystem)?;
            let size = metadata.len() as i64;
            let abs_path = path.to_string_lossy().to_string();
            let modified = metadata
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);

            items.push(FileItem {
                id: abs_path.clone(), // use absolute path as stable ID
                folder_id: folder.id.clone(),
                name: file_name,
                extension: ext,
                media_type: media_type.as_str().to_string(),
                size,
                local_path: abs_path,
                remote_path: None,
                content_hash: None,
                thumbnail_path: None,
                sync_status: SyncStatus::Synced,
                created_at: modified,
                updated_at: modified,
            });
        }

        items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        Ok(items)
    }

    /// Rename a file
    pub fn rename_file(&self, file_id: &str, new_name: &str) -> Result<crate::types::FileItem, MoraError> {
        validate_folder_name(new_name)?; // reuse validation

        // file_id may be an absolute path (project files) or a DB id
        if std::path::Path::new(file_id).is_absolute() || file_id.contains('/') || file_id.contains('\\') {
            // Project file: rename directly on disk
            let old_path = PathBuf::from(file_id);
            if !old_path.exists() {
                return Err(MoraError::NotFound(format!("File not found: {}", file_id)));
            }
            let new_path = old_path.parent().unwrap_or(&old_path).join(new_name);
            std::fs::rename(&old_path, &new_path)?;

            let ext = new_path
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            let media_type = MediaType::from_extension(&ext)
                .map(|m| m.as_str().to_string())
                .unwrap_or_else(|| "image".to_string());
            let metadata = std::fs::metadata(&new_path).map_err(MoraError::FileSystem)?;
            let abs = new_path.to_string_lossy().to_string();

            return Ok(FileItem {
                id: abs.clone(),
                folder_id: String::new(),
                name: new_name.to_string(),
                extension: ext,
                media_type,
                size: metadata.len() as i64,
                local_path: abs,
                remote_path: None,
                content_hash: None,
                thumbnail_path: None,
                sync_status: SyncStatus::Synced,
                created_at: 0,
                updated_at: chrono::Utc::now().timestamp_millis(),
            });
        }

        // DB-based file
        let file = self.db.get_file_by_id(file_id)
            .map_err(|_| MoraError::NotFound(format!("File not found: {}", file_id)))?;

        let now = chrono::Utc::now().timestamp_millis();
        let ext = new_name.rsplit('.').next().unwrap_or(&file.extension).to_string();
        let new_local_path = if let Some(dir) = std::path::Path::new(&file.local_path).parent() {
            dir.join(new_name).to_string_lossy().to_string()
        } else {
            new_name.to_string()
        };

        let updated = crate::db::models::FileRow {
            name: new_name.to_string(),
            extension: ext,
            local_path: new_local_path,
            updated_at: now,
            sync_status: "pending".to_string(),
            ..file
        };

        self.db.update_file(&updated)?;
        Ok(file_row_to_item(&updated))
    }

    /// Move files to target folder
    pub fn move_files(&self, file_ids: &[String], target_folder_id: &str) -> Result<Vec<crate::types::FileItem>, MoraError> {
        let target_folder = self.db.get_folder_by_id(target_folder_id)
            .map_err(|_| MoraError::NotFound(format!("Target folder not found: {}", target_folder_id)))?;

        let now = chrono::Utc::now().timestamp_millis();
        let mut results = Vec::new();

        // Determine absolute target dir if project-based
        let target_dir = if let Some(ref proj_id) = target_folder.project_id {
            let project = self.db.get_project_by_id(proj_id).map_err(|_| {
                MoraError::NotFound(format!("Project not found: {}", proj_id))
            })?;
            Some(
                PathBuf::from(&project.root_path).join(&target_folder.path),
            )
        } else {
            None
        };

        for fid in file_ids {
            let is_path = std::path::Path::new(fid.as_str()).is_absolute()
                || fid.contains('/')
                || fid.contains('\\');

            if is_path {
                // Project file: move on disk
                let old_path = PathBuf::from(fid);
                if !old_path.exists() {
                    continue;
                }
                let file_name = old_path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let new_path = target_dir
                    .as_ref()
                    .map(|d| d.join(&file_name))
                    .unwrap_or_else(|| PathBuf::from(format!("{}/{}", target_folder.path, file_name)));

                if let Some(parent) = new_path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::rename(&old_path, &new_path)?;

                let ext = new_path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
                let media_type = MediaType::from_extension(&ext).map(|m| m.as_str().to_string()).unwrap_or_else(|| "image".to_string());
                let metadata = std::fs::metadata(&new_path).map_err(MoraError::FileSystem)?;
                let abs = new_path.to_string_lossy().to_string();
                results.push(FileItem {
                    id: abs.clone(),
                    folder_id: target_folder_id.to_string(),
                    name: file_name,
                    extension: ext,
                    media_type,
                    size: metadata.len() as i64,
                    local_path: abs,
                    remote_path: None,
                    content_hash: None,
                    thumbnail_path: None,
                    sync_status: SyncStatus::Synced,
                    created_at: 0,
                    updated_at: now,
                });
            } else {
                // DB-based file
                let file = self.db.get_file_by_id(fid)
                    .map_err(|_| MoraError::NotFound(format!("File not found: {}", fid)))?;
                let new_local_path = format!("{}/{}", target_folder.path, file.name);
                let updated = crate::db::models::FileRow {
                    folder_id: target_folder_id.to_string(),
                    local_path: new_local_path,
                    updated_at: now,
                    sync_status: "pending".to_string(),
                    ..file
                };
                self.db.update_file(&updated)?;
                results.push(file_row_to_item(&updated));
            }
        }

        Ok(results)
    }

    /// Copy files to target folder
    pub fn copy_files(&self, file_ids: &[String], target_folder_id: &str) -> Result<Vec<crate::types::FileItem>, MoraError> {
        let target_folder = self.db.get_folder_by_id(target_folder_id)
            .map_err(|_| MoraError::NotFound(format!("Target folder not found: {}", target_folder_id)))?;

        let now = chrono::Utc::now().timestamp_millis();
        let mut results = Vec::new();

        let target_dir = if let Some(ref proj_id) = target_folder.project_id {
            let project = self.db.get_project_by_id(proj_id).map_err(|_| {
                MoraError::NotFound(format!("Project not found: {}", proj_id))
            })?;
            Some(PathBuf::from(&project.root_path).join(&target_folder.path))
        } else {
            None
        };

        for fid in file_ids {
            let is_path = std::path::Path::new(fid.as_str()).is_absolute()
                || fid.contains('/')
                || fid.contains('\\');

            if is_path {
                let old_path = PathBuf::from(fid);
                if !old_path.exists() {
                    continue;
                }
                let file_name = old_path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                let new_path = target_dir.as_ref().map(|d| d.join(&file_name))
                    .unwrap_or_else(|| PathBuf::from(format!("{}/{}", target_folder.path, file_name)));
                if let Some(parent) = new_path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::copy(&old_path, &new_path)?;

                let ext = new_path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
                let media_type = MediaType::from_extension(&ext).map(|m| m.as_str().to_string()).unwrap_or_else(|| "image".to_string());
                let metadata = std::fs::metadata(&new_path).map_err(MoraError::FileSystem)?;
                let abs = new_path.to_string_lossy().to_string();
                results.push(FileItem {
                    id: abs.clone(),
                    folder_id: target_folder_id.to_string(),
                    name: file_name,
                    extension: ext,
                    media_type,
                    size: metadata.len() as i64,
                    local_path: abs,
                    remote_path: None,
                    content_hash: None,
                    thumbnail_path: None,
                    sync_status: SyncStatus::Synced,
                    created_at: now,
                    updated_at: now,
                });
            } else {
                let file = self.db.get_file_by_id(fid)
                    .map_err(|_| MoraError::NotFound(format!("File not found: {}", fid)))?;
                let new_file = crate::db::models::FileRow {
                    id: uuid::Uuid::new_v4().to_string(),
                    folder_id: target_folder_id.to_string(),
                    local_path: format!("{}/{}", target_folder.path, file.name),
                    sync_status: "pending".to_string(),
                    created_at: now,
                    updated_at: now,
                    ..file
                };
                self.db.insert_file(&new_file)?;
                results.push(file_row_to_item(&new_file));
            }
        }

        Ok(results)
    }

    /// Delete files
    pub fn delete_files(&self, file_ids: &[String]) -> Result<(), MoraError> {
        let mut db_ids: Vec<String> = Vec::new();

        for fid in file_ids {
            let is_path = std::path::Path::new(fid.as_str()).is_absolute()
                || fid.contains('/')
                || fid.contains('\\');

            if is_path {
                // Project file: delete directly from disk
                let real_path = PathBuf::from(fid);
                if real_path.exists() {
                    std::fs::remove_file(&real_path)?;
                }
            } else {
                // DB-based file: also try to delete from disk if project-based
                if let Ok(file) = self.db.get_file_by_id(fid) {
                    if let Ok(folder) = self.db.get_folder_by_id(&file.folder_id) {
                        if folder.project_id.is_some() {
                            let real_path = PathBuf::from(&file.local_path);
                            if real_path.exists() {
                                let _ = std::fs::remove_file(&real_path);
                            }
                        }
                    }
                }
                db_ids.push(fid.clone());
            }
        }

        if !db_ids.is_empty() {
            self.db.delete_files_by_ids(&db_ids)?;
        }
        Ok(())
    }

    /// Get file detail
    pub fn get_file_info(&self, file_id: &str) -> Result<FileItem, MoraError> {
        // file_id may be an absolute path (project file) or a DB id
        let is_path = std::path::Path::new(file_id).is_absolute()
            || file_id.contains('/')
            || file_id.contains('\\');

        if is_path {
            let path = PathBuf::from(file_id);
            if !path.exists() {
                return Err(MoraError::NotFound(format!("File not found: {}", file_id)));
            }
            let file_name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            let media_type = MediaType::from_extension(&ext).map(|m| m.as_str().to_string()).unwrap_or_else(|| "image".to_string());
            let metadata = std::fs::metadata(&path).map_err(MoraError::FileSystem)?;
            let abs = path.to_string_lossy().to_string();
            return Ok(FileItem {
                id: abs.clone(),
                folder_id: String::new(),
                name: file_name,
                extension: ext,
                media_type,
                size: metadata.len() as i64,
                local_path: abs,
                remote_path: None,
                content_hash: None,
                thumbnail_path: None,
                sync_status: SyncStatus::Synced,
                created_at: 0,
                updated_at: 0,
            });
        }

        let file = self.db.get_file_by_id(file_id)
            .map_err(|_| MoraError::NotFound(format!("File not found: {}", file_id)))?;
        Ok(file_row_to_item(&file))
    }

    // ---- Helpers ----
    fn check_no_cycle(&self, folder_id: &str, target_id: &str) -> Result<(), MoraError> {
        let mut current_id = Some(target_id.to_string());
        while let Some(cid) = current_id {
            if cid == folder_id {
                return Err(MoraError::Validation(
                    "Cannot move a folder into its own descendant".to_string(),
                ));
            }
            match self.db.get_folder_by_id(&cid) {
                Ok(folder) => current_id = folder.parent_id,
                Err(_) => current_id = None,
            }
        }
        Ok(())
    }
}

fn file_row_to_item(row: &crate::db::models::FileRow) -> crate::types::FileItem {
    crate::types::FileItem {
        id: row.id.clone(),
        folder_id: row.folder_id.clone(),
        name: row.name.clone(),
        extension: row.extension.clone(),
        media_type: row.media_type.clone(),
        size: row.size,
        local_path: row.local_path.clone(),
        remote_path: row.remote_path.clone(),
        content_hash: row.content_hash.clone(),
        thumbnail_path: row.thumbnail_path.clone(),
        sync_status: SyncStatus::from_str(&row.sync_status),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn validate_folder_name(name: &str) -> Result<(), MoraError> {
    if name.is_empty() {
        return Err(MoraError::Validation("Folder name cannot be empty".into()));
    }
    let invalid_chars = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
    if name.chars().any(|c| invalid_chars.contains(&c)) {
        return Err(MoraError::Validation(format!(
            "Folder name contains invalid characters: {}",
            name
        )));
    }
    Ok(())
}

fn build_tree(rows: &[FolderRow], parent_id: Option<&str>) -> Vec<FolderNode> {
    rows.iter()
        .filter(|r| r.parent_id.as_deref() == parent_id)
        .map(|r| {
            let children = build_tree(rows, Some(&r.id));
            row_to_node(r, children)
        })
        .collect()
}

fn row_to_node(row: &FolderRow, children: Vec<FolderNode>) -> FolderNode {
    FolderNode {
        id: row.id.clone(),
        name: row.name.clone(),
        path: row.path.clone(),
        parent_id: row.parent_id.clone(),
        children,
        sync_status: SyncStatus::from_str(&row.sync_status),
        created_at: row.created_at,
        updated_at: row.updated_at,
        project_id: row.project_id.clone(),
    }
}
