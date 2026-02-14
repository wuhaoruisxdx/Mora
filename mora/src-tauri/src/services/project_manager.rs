use crate::db::models::FolderRow;
use crate::db::models::ProjectRow;
use crate::db::Database;
use crate::errors::MoraError;
use crate::types::{FolderNode, ProjectItem, SyncStatus};
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;

pub struct ProjectManager {
    db: Arc<Database>,
}

impl ProjectManager {
    pub fn new(db: Arc<Database>) -> Self {
        ProjectManager { db }
    }

    /// Create a new project from a local directory.
    /// Only scans folder structure — files are read from disk on demand.
    pub fn create_project(&self, name: &str, root_path: &str) -> Result<ProjectItem, MoraError> {
        let root = PathBuf::from(root_path);
        if !root.is_dir() {
            return Err(MoraError::Validation(format!(
                "Path is not a directory: {}",
                root_path
            )));
        }

        let now = chrono::Utc::now().timestamp_millis();
        let project_id = Uuid::new_v4().to_string();

        let row = ProjectRow {
            id: project_id.clone(),
            name: name.to_string(),
            root_path: root_path.to_string(),
            created_at: now,
            updated_at: now,
        };

        self.db.insert_project(&row)?;

        // Scan only the directory structure (folders), not files
        self.scan_folders(&project_id, &root)?;

        Ok(project_row_to_item(&row))
    }

    /// Recursively scan directory structure and create folder records only.
    fn scan_folders(&self, project_id: &str, root_path: &Path) -> Result<(), MoraError> {
        self.scan_folders_recursive(project_id, root_path, root_path, None)
    }

    fn scan_folders_recursive(
        &self,
        project_id: &str,
        root_path: &Path,
        current_dir: &Path,
        parent_folder_id: Option<&str>,
    ) -> Result<(), MoraError> {
        let now = chrono::Utc::now().timestamp_millis();

        // Create folder record for current directory
        let folder_id = if current_dir == root_path {
            let folder_name = root_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "root".to_string());
            let folder_id = Uuid::new_v4().to_string();
            let row = FolderRow {
                id: folder_id.clone(),
                parent_id: None,
                name: folder_name,
                path: "".to_string(),
                created_at: now,
                updated_at: now,
                remote_path: None,
                sync_status: "synced".to_string(),
                project_id: Some(project_id.to_string()),
            };
            self.db.insert_folder(&row)?;
            folder_id
        } else {
            let rel_path = current_dir
                .strip_prefix(root_path)
                .unwrap_or(current_dir)
                .to_string_lossy()
                .replace('\\', "/");
            let folder_name = current_dir
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let folder_id = Uuid::new_v4().to_string();
            let row = FolderRow {
                id: folder_id.clone(),
                parent_id: parent_folder_id.map(|s| s.to_string()),
                name: folder_name,
                path: rel_path,
                created_at: now,
                updated_at: now,
                remote_path: None,
                sync_status: "synced".to_string(),
                project_id: Some(project_id.to_string()),
            };
            self.db.insert_folder(&row)?;
            folder_id
        };

        // Recurse into subdirectories only
        let entries = std::fs::read_dir(current_dir).map_err(MoraError::FileSystem)?;
        let mut dirs: Vec<std::fs::DirEntry> = Vec::new();
        for entry in entries {
            let entry = entry.map_err(MoraError::FileSystem)?;
            if entry.file_type().map_err(MoraError::FileSystem)?.is_dir() {
                let dir_name = entry.file_name().to_string_lossy().to_string();
                if !dir_name.starts_with('.') {
                    dirs.push(entry);
                }
            }
        }
        dirs.sort_by_key(|e| e.file_name());

        for dir_entry in &dirs {
            self.scan_folders_recursive(
                project_id,
                root_path,
                &dir_entry.path(),
                Some(&folder_id),
            )?;
        }

        Ok(())
    }

    /// Refresh project: re-scan folder structure from disk.
    /// Adds new directories, removes directories that no longer exist.
    pub fn refresh_project(&self, project_id: &str) -> Result<ProjectItem, MoraError> {
        let project = self.db.get_project_by_id(project_id)?;
        let root_path = PathBuf::from(&project.root_path);

        if !root_path.is_dir() {
            return Err(MoraError::Validation(format!(
                "Project root no longer exists: {}",
                project.root_path
            )));
        }

        let existing_folders = self.db.get_folders_by_project(project_id)?;

        // Collect all current directories on disk as relative paths
        let mut disk_dirs: std::collections::HashSet<String> = std::collections::HashSet::new();
        disk_dirs.insert("".to_string()); // root
        collect_dirs_recursive(&root_path, &root_path, &mut disk_dirs);

        // Remove folders from DB that no longer exist on disk
        for folder in &existing_folders {
            if !disk_dirs.contains(&folder.path) {
                self.db.delete_folder(&folder.id)?;
            }
        }

        // Rebuild the map of existing relative paths after deletions
        let remaining_folders = self.db.get_folders_by_project(project_id)?;
        let existing_paths: std::collections::HashSet<String> =
            remaining_folders.iter().map(|f| f.path.clone()).collect();

        // Add new folders that exist on disk but not in DB
        let now = chrono::Utc::now().timestamp_millis();
        for rel_path in &disk_dirs {
            if !existing_paths.contains(rel_path) {
                self.ensure_folder_exists(project_id, &root_path, rel_path, now)?;
            }
        }

        Ok(project_row_to_item(&project))
    }

    /// Ensure a folder record exists for a relative path within a project.
    fn ensure_folder_exists(
        &self,
        project_id: &str,
        root_path: &Path,
        rel_path: &str,
        now: i64,
    ) -> Result<String, MoraError> {
        let existing = self.db.get_folders_by_project(project_id)?;
        for f in &existing {
            if f.path == rel_path {
                return Ok(f.id.clone());
            }
        }

        if rel_path.is_empty() {
            let folder_name = root_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "root".to_string());
            let folder_id = Uuid::new_v4().to_string();
            let row = FolderRow {
                id: folder_id.clone(),
                parent_id: None,
                name: folder_name,
                path: "".to_string(),
                created_at: now,
                updated_at: now,
                remote_path: None,
                sync_status: "synced".to_string(),
                project_id: Some(project_id.to_string()),
            };
            self.db.insert_folder(&row)?;
            return Ok(folder_id);
        }

        // Ensure parent exists first
        let parent_rel = if let Some(pos) = rel_path.rfind('/') {
            &rel_path[..pos]
        } else {
            ""
        };
        let parent_id = self.ensure_folder_exists(project_id, root_path, parent_rel, now)?;

        let folder_name = rel_path.rsplit('/').next().unwrap_or(rel_path).to_string();
        let folder_id = Uuid::new_v4().to_string();
        let row = FolderRow {
            id: folder_id.clone(),
            parent_id: Some(parent_id),
            name: folder_name,
            path: rel_path.to_string(),
            created_at: now,
            updated_at: now,
            remote_path: None,
            sync_status: "synced".to_string(),
            project_id: Some(project_id.to_string()),
        };
        self.db.insert_folder(&row)?;
        Ok(folder_id)
    }

    /// List all projects.
    pub fn get_projects(&self) -> Result<Vec<ProjectItem>, MoraError> {
        let rows = self.db.get_all_projects()?;
        Ok(rows.iter().map(project_row_to_item).collect())
    }

    /// Delete a project (DB records only, not disk files).
    pub fn delete_project(&self, project_id: &str) -> Result<(), MoraError> {
        let _project = self.db.get_project_by_id(project_id).map_err(|_| {
            MoraError::NotFound(format!("Project not found: {}", project_id))
        })?;
        self.db.delete_project(project_id)?;
        Ok(())
    }

    /// Get the folder tree for a specific project.
    pub fn get_project_folder_tree(
        &self,
        project_id: &str,
    ) -> Result<Vec<FolderNode>, MoraError> {
        let folders = self.db.get_folders_by_project(project_id)?;
        Ok(build_project_tree(&folders, None))
    }
}

fn project_row_to_item(row: &ProjectRow) -> ProjectItem {
    ProjectItem {
        id: row.id.clone(),
        name: row.name.clone(),
        root_path: row.root_path.clone(),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn build_project_tree(rows: &[FolderRow], parent_id: Option<&str>) -> Vec<FolderNode> {
    rows.iter()
        .filter(|r| r.parent_id.as_deref() == parent_id)
        .map(|r| {
            let children = build_project_tree(rows, Some(&r.id));
            FolderNode {
                id: r.id.clone(),
                name: r.name.clone(),
                path: r.path.clone(),
                parent_id: r.parent_id.clone(),
                children,
                sync_status: SyncStatus::from_str(&r.sync_status),
                created_at: r.created_at,
                updated_at: r.updated_at,
                project_id: r.project_id.clone(),
            }
        })
        .collect()
}

/// Recursively collect all directory relative paths.
fn collect_dirs_recursive(
    root: &Path,
    current: &Path,
    result: &mut std::collections::HashSet<String>,
) {
    let entries = match std::fs::read_dir(current) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        let path = entry.path();
        if path.is_dir() {
            let dir_name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if !dir_name.starts_with('.') {
                let rel = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                result.insert(rel);
                collect_dirs_recursive(root, &path, result);
            }
        }
    }
}
