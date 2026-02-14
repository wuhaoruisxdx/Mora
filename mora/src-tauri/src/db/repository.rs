use crate::db::models::{
    FavoriteRow, FavoriteWithFolder, FileRow, FolderRow, ProjectRow, RecentFolderRow,
    RecentFolderWithFolder, StorageConfigRow, SyncRecordRow,
};
use crate::db::Database;
use crate::errors::MoraError;
use rusqlite::params;

// ─── Projects ───────────────────────────────────────────────────────────────

impl Database {
    pub fn insert_project(&self, project: &ProjectRow) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO projects (id, name, root_path, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                project.id,
                project.name,
                project.root_path,
                project.created_at,
                project.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_all_projects(&self) -> Result<Vec<ProjectRow>, MoraError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, name, root_path, created_at, updated_at
             FROM projects ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(ProjectRow {
                id: row.get(0)?,
                name: row.get(1)?,
                root_path: row.get(2)?,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
            })
        })?;
        let mut projects = Vec::new();
        for row in rows {
            projects.push(row?);
        }
        Ok(projects)
    }

    pub fn get_project_by_id(&self, id: &str) -> Result<ProjectRow, MoraError> {
        let conn = self.conn()?;
        let project = conn.query_row(
            "SELECT id, name, root_path, created_at, updated_at
             FROM projects WHERE id = ?1",
            params![id],
            |row| {
                Ok(ProjectRow {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    root_path: row.get(2)?,
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            },
        )?;
        Ok(project)
    }

    pub fn delete_project(&self, id: &str) -> Result<(), MoraError> {
        let conn = self.conn()?;
        // Delete folders belonging to this project first (cascade will handle files)
        conn.execute(
            "DELETE FROM folders WHERE project_id = ?1",
            params![id],
        )?;
        conn.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn get_folders_by_project(&self, project_id: &str) -> Result<Vec<FolderRow>, MoraError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, parent_id, name, path, created_at, updated_at, remote_path, sync_status, project_id
             FROM folders WHERE project_id = ?1 ORDER BY path ASC",
        )?;
        let rows = stmt.query_map(params![project_id], |row| {
            Ok(FolderRow {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                name: row.get(2)?,
                path: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
                remote_path: row.get(6)?,
                sync_status: row.get(7)?,
                project_id: row.get(8)?,
            })
        })?;
        let mut folders = Vec::new();
        for row in rows {
            folders.push(row?);
        }
        Ok(folders)
    }
}

// ─── Folders ────────────────────────────────────────────────────────────────

impl Database {
    pub fn insert_folder(&self, folder: &FolderRow) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO folders (id, parent_id, name, path, created_at, updated_at, remote_path, sync_status, project_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                folder.id,
                folder.parent_id,
                folder.name,
                folder.path,
                folder.created_at,
                folder.updated_at,
                folder.remote_path,
                folder.sync_status,
                folder.project_id,
            ],
        )?;
        Ok(())
    }

    pub fn get_folder_by_id(&self, id: &str) -> Result<FolderRow, MoraError> {
        let conn = self.conn()?;
        let folder = conn.query_row(
            "SELECT id, parent_id, name, path, created_at, updated_at, remote_path, sync_status, project_id
             FROM folders WHERE id = ?1",
            params![id],
            |row| {
                Ok(FolderRow {
                    id: row.get(0)?,
                    parent_id: row.get(1)?,
                    name: row.get(2)?,
                    path: row.get(3)?,
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                    remote_path: row.get(6)?,
                    sync_status: row.get(7)?,
                    project_id: row.get(8)?,
                })
            },
        )?;
        Ok(folder)
    }

    pub fn get_children(&self, parent_id: &str) -> Result<Vec<FolderRow>, MoraError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, parent_id, name, path, created_at, updated_at, remote_path, sync_status, project_id
             FROM folders WHERE parent_id = ?1 ORDER BY name ASC",
        )?;
        let rows = stmt.query_map(params![parent_id], |row| {
            Ok(FolderRow {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                name: row.get(2)?,
                path: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
                remote_path: row.get(6)?,
                sync_status: row.get(7)?,
                project_id: row.get(8)?,
            })
        })?;
        let mut folders = Vec::new();
        for row in rows {
            folders.push(row?);
        }
        Ok(folders)
    }

    pub fn get_all_folders(&self) -> Result<Vec<FolderRow>, MoraError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, parent_id, name, path, created_at, updated_at, remote_path, sync_status, project_id
             FROM folders ORDER BY path ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(FolderRow {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                name: row.get(2)?,
                path: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
                remote_path: row.get(6)?,
                sync_status: row.get(7)?,
                project_id: row.get(8)?,
            })
        })?;
        let mut folders = Vec::new();
        for row in rows {
            folders.push(row?);
        }
        Ok(folders)
    }

    pub fn update_folder(&self, folder: &FolderRow) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute(
            "UPDATE folders SET parent_id = ?1, name = ?2, path = ?3, updated_at = ?4,
             remote_path = ?5, sync_status = ?6 WHERE id = ?7",
            params![
                folder.parent_id,
                folder.name,
                folder.path,
                folder.updated_at,
                folder.remote_path,
                folder.sync_status,
                folder.id,
            ],
        )?;
        Ok(())
    }

    /// Update all folder paths that start with `old_prefix` to start with `new_prefix` instead.
    /// This is useful when renaming or moving a folder and all its descendants need path updates.
    pub fn update_folder_paths_prefix(
        &self,
        old_prefix: &str,
        new_prefix: &str,
    ) -> Result<usize, MoraError> {
        let conn = self.conn()?;
        let pattern = format!("{}%", old_prefix);
        let changed = conn.execute(
            "UPDATE folders SET path = ?1 || substr(path, length(?2) + 1),
             updated_at = strftime('%s','now') * 1000
             WHERE path LIKE ?3",
            params![new_prefix, old_prefix, pattern],
        )?;
        Ok(changed)
    }

    pub fn delete_folder(&self, id: &str) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute("DELETE FROM folders WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn get_folder_by_path(&self, path: &str) -> Result<Option<FolderRow>, MoraError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, parent_id, name, path, created_at, updated_at, remote_path, sync_status, project_id
             FROM folders WHERE path = ?1",
        )?;
        let result = stmt.query_row(params![path], |row| {
            Ok(FolderRow {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                name: row.get(2)?,
                path: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
                remote_path: row.get(6)?,
                sync_status: row.get(7)?,
                project_id: row.get(8)?,
            })
        });
        match result {
            Ok(row) => Ok(Some(row)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(MoraError::Database(e)),
        }
    }
}

// ─── Files ──────────────────────────────────────────────────────────────────

impl Database {
    pub fn insert_file(&self, file: &FileRow) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO files (id, folder_id, name, extension, media_type, size, local_path,
             remote_path, content_hash, thumbnail_path, sync_status, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                file.id,
                file.folder_id,
                file.name,
                file.extension,
                file.media_type,
                file.size,
                file.local_path,
                file.remote_path,
                file.content_hash,
                file.thumbnail_path,
                file.sync_status,
                file.created_at,
                file.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_files_by_folder(&self, folder_id: &str) -> Result<Vec<FileRow>, MoraError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, folder_id, name, extension, media_type, size, local_path,
             remote_path, content_hash, thumbnail_path, sync_status, created_at, updated_at
             FROM files WHERE folder_id = ?1 ORDER BY name ASC",
        )?;
        let rows = stmt.query_map(params![folder_id], |row| {
            Ok(FileRow {
                id: row.get(0)?,
                folder_id: row.get(1)?,
                name: row.get(2)?,
                extension: row.get(3)?,
                media_type: row.get(4)?,
                size: row.get(5)?,
                local_path: row.get(6)?,
                remote_path: row.get(7)?,
                content_hash: row.get(8)?,
                thumbnail_path: row.get(9)?,
                sync_status: row.get(10)?,
                created_at: row.get(11)?,
                updated_at: row.get(12)?,
            })
        })?;
        let mut files = Vec::new();
        for row in rows {
            files.push(row?);
        }
        Ok(files)
    }

    pub fn get_file_by_id(&self, id: &str) -> Result<FileRow, MoraError> {
        let conn = self.conn()?;
        let file = conn.query_row(
            "SELECT id, folder_id, name, extension, media_type, size, local_path,
             remote_path, content_hash, thumbnail_path, sync_status, created_at, updated_at
             FROM files WHERE id = ?1",
            params![id],
            |row| {
                Ok(FileRow {
                    id: row.get(0)?,
                    folder_id: row.get(1)?,
                    name: row.get(2)?,
                    extension: row.get(3)?,
                    media_type: row.get(4)?,
                    size: row.get(5)?,
                    local_path: row.get(6)?,
                    remote_path: row.get(7)?,
                    content_hash: row.get(8)?,
                    thumbnail_path: row.get(9)?,
                    sync_status: row.get(10)?,
                    created_at: row.get(11)?,
                    updated_at: row.get(12)?,
                })
            },
        )?;
        Ok(file)
    }

    pub fn get_file_by_path(&self, local_path: &str) -> Result<FileRow, MoraError> {
        let conn = self.conn()?;
        let file = conn.query_row(
            "SELECT id, folder_id, name, extension, media_type, size, local_path,
             remote_path, content_hash, thumbnail_path, sync_status, created_at, updated_at
             FROM files WHERE local_path = ?1",
            params![local_path],
            |row| {
                Ok(FileRow {
                    id: row.get(0)?,
                    folder_id: row.get(1)?,
                    name: row.get(2)?,
                    extension: row.get(3)?,
                    media_type: row.get(4)?,
                    size: row.get(5)?,
                    local_path: row.get(6)?,
                    remote_path: row.get(7)?,
                    content_hash: row.get(8)?,
                    thumbnail_path: row.get(9)?,
                    sync_status: row.get(10)?,
                    created_at: row.get(11)?,
                    updated_at: row.get(12)?,
                })
            },
        )?;
        Ok(file)
    }

    pub fn get_all_files(&self) -> Result<Vec<FileRow>, MoraError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, folder_id, name, extension, media_type, size, local_path,
             remote_path, content_hash, thumbnail_path, sync_status, created_at, updated_at
             FROM files ORDER BY name ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(FileRow {
                id: row.get(0)?,
                folder_id: row.get(1)?,
                name: row.get(2)?,
                extension: row.get(3)?,
                media_type: row.get(4)?,
                size: row.get(5)?,
                local_path: row.get(6)?,
                remote_path: row.get(7)?,
                content_hash: row.get(8)?,
                thumbnail_path: row.get(9)?,
                sync_status: row.get(10)?,
                created_at: row.get(11)?,
                updated_at: row.get(12)?,
            })
        })?;
        let mut files = Vec::new();
        for row in rows {
            files.push(row?);
        }
        Ok(files)
    }

    pub fn update_file(&self, file: &FileRow) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute(
            "UPDATE files SET folder_id = ?1, name = ?2, extension = ?3, media_type = ?4,
             size = ?5, local_path = ?6, remote_path = ?7, content_hash = ?8,
             thumbnail_path = ?9, sync_status = ?10, updated_at = ?11 WHERE id = ?12",
            params![
                file.folder_id,
                file.name,
                file.extension,
                file.media_type,
                file.size,
                file.local_path,
                file.remote_path,
                file.content_hash,
                file.thumbnail_path,
                file.sync_status,
                file.updated_at,
                file.id,
            ],
        )?;
        Ok(())
    }

    /// Update all file local_path and thumbnail_path values that start with `old_prefix`
    /// to start with `new_prefix`. Used when a parent folder is renamed or moved.
    pub fn update_file_paths_prefix(
        &self,
        old_prefix: &str,
        new_prefix: &str,
    ) -> Result<usize, MoraError> {
        let conn = self.conn()?;
        let pattern = format!("{}%", old_prefix);
        let changed = conn.execute(
            "UPDATE files SET
             local_path = ?1 || substr(local_path, length(?2) + 1),
             thumbnail_path = CASE
                 WHEN thumbnail_path IS NOT NULL AND thumbnail_path LIKE ?3
                 THEN ?1 || substr(thumbnail_path, length(?2) + 1)
                 ELSE thumbnail_path
             END,
             updated_at = strftime('%s','now') * 1000
             WHERE local_path LIKE ?3",
            params![new_prefix, old_prefix, pattern],
        )?;
        Ok(changed)
    }

    pub fn delete_file(&self, id: &str) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute("DELETE FROM files WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn delete_files_by_ids(&self, ids: &[String]) -> Result<usize, MoraError> {
        if ids.is_empty() {
            return Ok(0);
        }
        let conn = self.conn()?;
        let placeholders: Vec<String> = ids.iter().enumerate().map(|(i, _)| format!("?{}", i + 1)).collect();
        let sql = format!(
            "DELETE FROM files WHERE id IN ({})",
            placeholders.join(", ")
        );
        let params: Vec<&dyn rusqlite::types::ToSql> =
            ids.iter().map(|id| id as &dyn rusqlite::types::ToSql).collect();
        let deleted = conn.execute(&sql, params.as_slice())?;
        Ok(deleted)
    }
}

// ─── Favorites ──────────────────────────────────────────────────────────────

impl Database {
    pub fn insert_favorite(&self, fav: &FavoriteRow) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO favorites (id, folder_id, sort_order, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![fav.id, fav.folder_id, fav.sort_order, fav.created_at],
        )?;
        Ok(())
    }

    pub fn get_all_favorites(&self) -> Result<Vec<FavoriteWithFolder>, MoraError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT f.id, f.folder_id, f.sort_order, f.created_at, fo.name, fo.path
             FROM favorites f
             JOIN folders fo ON fo.id = f.folder_id
             ORDER BY f.sort_order ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(FavoriteWithFolder {
                id: row.get(0)?,
                folder_id: row.get(1)?,
                sort_order: row.get(2)?,
                created_at: row.get(3)?,
                folder_name: row.get(4)?,
                folder_path: row.get(5)?,
            })
        })?;
        let mut favorites = Vec::new();
        for row in rows {
            favorites.push(row?);
        }
        Ok(favorites)
    }

    pub fn delete_favorite_by_folder(&self, folder_id: &str) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute(
            "DELETE FROM favorites WHERE folder_id = ?1",
            params![folder_id],
        )?;
        Ok(())
    }
}

// ─── Recent Folders ─────────────────────────────────────────────────────────

impl Database {
    /// Insert or replace a recent folder entry, then trim to keep at most 5 entries.
    pub fn upsert_recent_folder(&self, recent: &RecentFolderRow) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT OR REPLACE INTO recent_folders (id, folder_id, accessed_at)
             VALUES (?1, ?2, ?3)",
            params![recent.id, recent.folder_id, recent.accessed_at],
        )?;
        // Keep only the 5 most recently accessed entries
        conn.execute(
            "DELETE FROM recent_folders WHERE id NOT IN (
                SELECT id FROM recent_folders ORDER BY accessed_at DESC LIMIT 5
            )",
            [],
        )?;
        Ok(())
    }

    pub fn get_recent_folders(&self, limit: i64) -> Result<Vec<RecentFolderWithFolder>, MoraError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT r.id, r.folder_id, r.accessed_at, fo.name, fo.path
             FROM recent_folders r
             JOIN folders fo ON fo.id = r.folder_id
             ORDER BY r.accessed_at DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| {
            Ok(RecentFolderWithFolder {
                id: row.get(0)?,
                folder_id: row.get(1)?,
                accessed_at: row.get(2)?,
                folder_name: row.get(3)?,
                folder_path: row.get(4)?,
            })
        })?;
        let mut recents = Vec::new();
        for row in rows {
            recents.push(row?);
        }
        Ok(recents)
    }
}

// ─── Storage Configs ────────────────────────────────────────────────────────

impl Database {
    pub fn insert_storage_config(&self, config: &StorageConfigRow) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO storage_configs (id, provider, endpoint, access_key, secret_key, bucket,
             region, is_active, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                config.id,
                config.provider,
                config.endpoint,
                config.access_key,
                config.secret_key,
                config.bucket,
                config.region,
                config.is_active as i32,
                config.created_at,
                config.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_all_storage_configs(&self) -> Result<Vec<StorageConfigRow>, MoraError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, provider, endpoint, access_key, secret_key, bucket, region,
             is_active, created_at, updated_at
             FROM storage_configs ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(StorageConfigRow {
                id: row.get(0)?,
                provider: row.get(1)?,
                endpoint: row.get(2)?,
                access_key: row.get(3)?,
                secret_key: row.get(4)?,
                bucket: row.get(5)?,
                region: row.get(6)?,
                is_active: row.get::<_, i32>(7)? != 0,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        })?;
        let mut configs = Vec::new();
        for row in rows {
            configs.push(row?);
        }
        Ok(configs)
    }

    pub fn get_active_storage_config(&self) -> Result<Option<StorageConfigRow>, MoraError> {
        let conn = self.conn()?;
        let result = conn.query_row(
            "SELECT id, provider, endpoint, access_key, secret_key, bucket, region,
             is_active, created_at, updated_at
             FROM storage_configs WHERE is_active = 1 LIMIT 1",
            [],
            |row| {
                Ok(StorageConfigRow {
                    id: row.get(0)?,
                    provider: row.get(1)?,
                    endpoint: row.get(2)?,
                    access_key: row.get(3)?,
                    secret_key: row.get(4)?,
                    bucket: row.get(5)?,
                    region: row.get(6)?,
                    is_active: row.get::<_, i32>(7)? != 0,
                    created_at: row.get(8)?,
                    updated_at: row.get(9)?,
                })
            },
        );

        match result {
            Ok(config) => Ok(Some(config)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Deactivate all storage configs, then activate the one with the given id.
    pub fn set_active_config(&self, config_id: &str) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute("UPDATE storage_configs SET is_active = 0", [])?;
        conn.execute(
            "UPDATE storage_configs SET is_active = 1 WHERE id = ?1",
            params![config_id],
        )?;
        Ok(())
    }

    pub fn delete_storage_config(&self, id: &str) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute("DELETE FROM storage_configs WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn update_storage_config(&self, config: &StorageConfigRow) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute(
            "UPDATE storage_configs SET provider = ?1, endpoint = ?2, access_key = ?3,
             secret_key = ?4, bucket = ?5, region = ?6, is_active = ?7, updated_at = ?8
             WHERE id = ?9",
            params![
                config.provider,
                config.endpoint,
                config.access_key,
                config.secret_key,
                config.bucket,
                config.region,
                config.is_active as i32,
                config.updated_at,
                config.id,
            ],
        )?;
        Ok(())
    }
}

// ─── Sync Records ───────────────────────────────────────────────────────────

impl Database {
    pub fn insert_sync_record(&self, record: &SyncRecordRow) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO sync_records (id, file_id, storage_config_id, action, status,
             error_message, started_at, completed_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                record.id,
                record.file_id,
                record.storage_config_id,
                record.action,
                record.status,
                record.error_message,
                record.started_at,
                record.completed_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_pending_sync_records(&self) -> Result<Vec<SyncRecordRow>, MoraError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, file_id, storage_config_id, action, status, error_message,
             started_at, completed_at
             FROM sync_records WHERE status = 'pending'
             ORDER BY rowid ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(SyncRecordRow {
                id: row.get(0)?,
                file_id: row.get(1)?,
                storage_config_id: row.get(2)?,
                action: row.get(3)?,
                status: row.get(4)?,
                error_message: row.get(5)?,
                started_at: row.get(6)?,
                completed_at: row.get(7)?,
            })
        })?;
        let mut records = Vec::new();
        for row in rows {
            records.push(row?);
        }
        Ok(records)
    }

    pub fn update_sync_record_status(
        &self,
        id: &str,
        status: &str,
        error_message: Option<&str>,
        started_at: Option<i64>,
        completed_at: Option<i64>,
    ) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute(
            "UPDATE sync_records SET status = ?1, error_message = ?2,
             started_at = COALESCE(?3, started_at), completed_at = ?4
             WHERE id = ?5",
            params![status, error_message, started_at, completed_at, id],
        )?;
        Ok(())
    }
}

// ─── App Settings ───────────────────────────────────────────────────────────

impl Database {
    pub fn get_setting(&self, key: &str) -> Result<Option<String>, MoraError> {
        let conn = self.conn()?;
        let result = conn.query_row(
            "SELECT value FROM app_settings WHERE key = ?1",
            params![key],
            |row| row.get::<_, String>(0),
        );

        match result {
            Ok(val) => Ok(Some(val)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), MoraError> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT OR REPLACE INTO app_settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::models::*;
    use tempfile::TempDir;

    fn setup_db() -> (Database, TempDir) {
        let tmp = TempDir::new().unwrap();
        let db = Database::init(tmp.path()).unwrap();
        (db, tmp)
    }

    fn now_ms() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64
    }

    fn make_folder(id: &str, name: &str, path: &str, parent_id: Option<&str>) -> FolderRow {
        FolderRow {
            id: id.to_string(),
            parent_id: parent_id.map(|s| s.to_string()),
            name: name.to_string(),
            path: path.to_string(),
            created_at: now_ms(),
            updated_at: now_ms(),
            remote_path: None,
            sync_status: "pending".to_string(),
            project_id: None,
        }
    }

    fn make_file(id: &str, folder_id: &str, name: &str) -> FileRow {
        FileRow {
            id: id.to_string(),
            folder_id: folder_id.to_string(),
            name: name.to_string(),
            extension: "jpg".to_string(),
            media_type: "image".to_string(),
            size: 1024,
            local_path: format!("/media/{}", name),
            remote_path: None,
            content_hash: None,
            thumbnail_path: None,
            sync_status: "pending".to_string(),
            created_at: now_ms(),
            updated_at: now_ms(),
        }
    }

    // ---- Folder tests ----

    #[test]
    fn test_folder_crud() {
        let (db, _tmp) = setup_db();
        let folder = make_folder("f1", "Photos", "/Photos", None);
        db.insert_folder(&folder).unwrap();

        let retrieved = db.get_folder_by_id("f1").unwrap();
        assert_eq!(retrieved.name, "Photos");
        assert_eq!(retrieved.path, "/Photos");
    }

    #[test]
    fn test_folder_children() {
        let (db, _tmp) = setup_db();
        db.insert_folder(&make_folder("root", "Root", "/Root", None)).unwrap();
        db.insert_folder(&make_folder("c1", "Child1", "/Root/Child1", Some("root"))).unwrap();
        db.insert_folder(&make_folder("c2", "Child2", "/Root/Child2", Some("root"))).unwrap();

        let children = db.get_children("root").unwrap();
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].name, "Child1");
        assert_eq!(children[1].name, "Child2");
    }

    #[test]
    fn test_folder_update() {
        let (db, _tmp) = setup_db();
        let mut folder = make_folder("f1", "Old", "/Old", None);
        db.insert_folder(&folder).unwrap();

        folder.name = "New".to_string();
        folder.path = "/New".to_string();
        db.update_folder(&folder).unwrap();

        let retrieved = db.get_folder_by_id("f1").unwrap();
        assert_eq!(retrieved.name, "New");
    }

    #[test]
    fn test_folder_delete_cascade() {
        let (db, _tmp) = setup_db();
        db.insert_folder(&make_folder("p", "Parent", "/Parent", None)).unwrap();
        db.insert_file(&make_file("file1", "p", "test.jpg")).unwrap();

        db.delete_folder("p").unwrap();

        // File should be cascade-deleted
        let files = db.get_files_by_folder("p").unwrap();
        assert!(files.is_empty());
    }

    #[test]
    fn test_folder_path_prefix_update() {
        let (db, _tmp) = setup_db();
        db.insert_folder(&make_folder("f1", "A", "/A", None)).unwrap();
        db.insert_folder(&make_folder("f2", "B", "/A/B", Some("f1"))).unwrap();
        db.insert_folder(&make_folder("f3", "C", "/A/B/C", Some("f2"))).unwrap();

        let changed = db.update_folder_paths_prefix("/A", "/X").unwrap();
        assert_eq!(changed, 3);

        let f1 = db.get_folder_by_id("f1").unwrap();
        assert_eq!(f1.path, "/X");

        let f2 = db.get_folder_by_id("f2").unwrap();
        assert_eq!(f2.path, "/X/B");

        let f3 = db.get_folder_by_id("f3").unwrap();
        assert_eq!(f3.path, "/X/B/C");
    }

    #[test]
    fn test_folder_by_path() {
        let (db, _tmp) = setup_db();
        db.insert_folder(&make_folder("f1", "Photos", "/Photos", None)).unwrap();

        let found = db.get_folder_by_path("/Photos").unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().id, "f1");

        let not_found = db.get_folder_by_path("/Nonexistent").unwrap();
        assert!(not_found.is_none());
    }

    // ---- File tests ----

    #[test]
    fn test_file_crud() {
        let (db, _tmp) = setup_db();
        db.insert_folder(&make_folder("f1", "Folder", "/Folder", None)).unwrap();
        db.insert_file(&make_file("file1", "f1", "photo.jpg")).unwrap();

        let file = db.get_file_by_id("file1").unwrap();
        assert_eq!(file.name, "photo.jpg");
        assert_eq!(file.extension, "jpg");
        assert_eq!(file.size, 1024);
    }

    #[test]
    fn test_files_by_folder() {
        let (db, _tmp) = setup_db();
        db.insert_folder(&make_folder("f1", "Folder", "/Folder", None)).unwrap();
        db.insert_file(&make_file("a", "f1", "a.jpg")).unwrap();
        db.insert_file(&make_file("b", "f1", "b.jpg")).unwrap();
        db.insert_file(&make_file("c", "f1", "c.jpg")).unwrap();

        let files = db.get_files_by_folder("f1").unwrap();
        assert_eq!(files.len(), 3);
    }

    #[test]
    fn test_batch_delete_files() {
        let (db, _tmp) = setup_db();
        db.insert_folder(&make_folder("f1", "F", "/F", None)).unwrap();
        db.insert_file(&make_file("a", "f1", "a.jpg")).unwrap();
        db.insert_file(&make_file("b", "f1", "b.jpg")).unwrap();
        db.insert_file(&make_file("c", "f1", "c.jpg")).unwrap();

        let deleted = db.delete_files_by_ids(&["a".to_string(), "c".to_string()]).unwrap();
        assert_eq!(deleted, 2);

        let remaining = db.get_files_by_folder("f1").unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, "b");
    }

    #[test]
    fn test_batch_delete_empty() {
        let (db, _tmp) = setup_db();
        let deleted = db.delete_files_by_ids(&[]).unwrap();
        assert_eq!(deleted, 0);
    }

    // ---- Favorites tests ----

    #[test]
    fn test_favorites_crud() {
        let (db, _tmp) = setup_db();
        db.insert_folder(&make_folder("f1", "Photos", "/Photos", None)).unwrap();
        db.insert_favorite(&FavoriteRow {
            id: "fav1".to_string(),
            folder_id: "f1".to_string(),
            sort_order: 0,
            created_at: now_ms(),
        }).unwrap();

        let favs = db.get_all_favorites().unwrap();
        assert_eq!(favs.len(), 1);
        assert_eq!(favs[0].folder_name, "Photos");

        db.delete_favorite_by_folder("f1").unwrap();
        let favs = db.get_all_favorites().unwrap();
        assert_eq!(favs.len(), 0);
    }

    // ---- Recent Folders tests ----

    #[test]
    fn test_recent_folders_limit() {
        let (db, _tmp) = setup_db();

        // Create 7 folders and add them to recents
        for i in 0..7 {
            let id = format!("f{}", i);
            db.insert_folder(&make_folder(&id, &format!("F{}", i), &format!("/{}", i), None)).unwrap();
            db.upsert_recent_folder(&RecentFolderRow {
                id: format!("r{}", i),
                folder_id: id,
                accessed_at: now_ms() + i as i64,
            }).unwrap();
        }

        // Should keep only 5
        let recents = db.get_recent_folders(10).unwrap();
        assert!(recents.len() <= 5);
    }

    // ---- Settings tests ----

    #[test]
    fn test_settings_crud() {
        let (db, _tmp) = setup_db();

        // Default db_version should exist
        let version = db.get_setting("db_version").unwrap();
        assert_eq!(version, Some("2".to_string()));

        // Set and get custom setting
        db.set_setting("theme", "dark").unwrap();
        let theme = db.get_setting("theme").unwrap();
        assert_eq!(theme, Some("dark".to_string()));

        // Overwrite
        db.set_setting("theme", "light").unwrap();
        let theme = db.get_setting("theme").unwrap();
        assert_eq!(theme, Some("light".to_string()));

        // Non-existent key
        let missing = db.get_setting("nonexistent").unwrap();
        assert_eq!(missing, None);
    }

    // ---- Storage Config tests ----

    #[test]
    fn test_storage_config_crud() {
        let (db, _tmp) = setup_db();
        let config = StorageConfigRow {
            id: "sc1".to_string(),
            provider: "aws_s3".to_string(),
            endpoint: "https://s3.amazonaws.com".to_string(),
            access_key: "AKIA...".to_string(),
            secret_key: "secret".to_string(),
            bucket: "my-bucket".to_string(),
            region: "us-east-1".to_string(),
            is_active: false,
            created_at: now_ms(),
            updated_at: now_ms(),
        };
        db.insert_storage_config(&config).unwrap();

        let configs = db.get_all_storage_configs().unwrap();
        assert_eq!(configs.len(), 1);
        assert_eq!(configs[0].provider, "aws_s3");

        // Set active
        db.set_active_config("sc1").unwrap();
        let active = db.get_active_storage_config().unwrap();
        assert!(active.is_some());
        assert_eq!(active.unwrap().id, "sc1");

        // Delete
        db.delete_storage_config("sc1").unwrap();
        let configs = db.get_all_storage_configs().unwrap();
        assert_eq!(configs.len(), 0);
    }

    // ---- Unique constraint test ----

    #[test]
    fn test_folder_unique_id() {
        let (db, _tmp) = setup_db();
        let f = make_folder("f1", "A", "/A", None);
        db.insert_folder(&f).unwrap();
        let result = db.insert_folder(&f);
        assert!(result.is_err());
    }
}
