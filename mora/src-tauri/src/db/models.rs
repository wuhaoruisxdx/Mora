use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRow {
    pub id: String,
    pub name: String,
    pub root_path: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FolderRow {
    pub id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub path: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub remote_path: Option<String>,
    pub sync_status: String,
    pub project_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRow {
    pub id: String,
    pub folder_id: String,
    pub name: String,
    pub extension: String,
    pub media_type: String,
    pub size: i64,
    pub local_path: String,
    pub remote_path: Option<String>,
    pub content_hash: Option<String>,
    pub thumbnail_path: Option<String>,
    pub sync_status: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FavoriteRow {
    pub id: String,
    pub folder_id: String,
    pub sort_order: i32,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FavoriteWithFolder {
    pub id: String,
    pub folder_id: String,
    pub sort_order: i32,
    pub created_at: i64,
    pub folder_name: String,
    pub folder_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentFolderRow {
    pub id: String,
    pub folder_id: String,
    pub accessed_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentFolderWithFolder {
    pub id: String,
    pub folder_id: String,
    pub accessed_at: i64,
    pub folder_name: String,
    pub folder_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageConfigRow {
    pub id: String,
    pub provider: String,
    pub endpoint: String,
    pub access_key: String,
    pub secret_key: String,
    pub bucket: String,
    pub region: String,
    pub is_active: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncRecordRow {
    pub id: String,
    pub file_id: String,
    pub storage_config_id: String,
    pub action: String,
    pub status: String,
    pub error_message: Option<String>,
    pub started_at: Option<i64>,
    pub completed_at: Option<i64>,
}
