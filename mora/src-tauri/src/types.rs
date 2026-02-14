use serde::{Deserialize, Serialize};

// ---- Sync ----
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SyncStatus {
    Synced,
    Pending,
    Conflict,
}

impl SyncStatus {
    pub fn as_str(&self) -> &str {
        match self {
            SyncStatus::Synced => "synced",
            SyncStatus::Pending => "pending",
            SyncStatus::Conflict => "conflict",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "synced" => SyncStatus::Synced,
            "conflict" => SyncStatus::Conflict,
            _ => SyncStatus::Pending,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncMode {
    Auto,
    Manual,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum SyncState {
    Idle,
    Unconfigured,
    Syncing { progress: SyncProgress },
    Error { message: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SyncProgress {
    pub total_files: u64,
    pub completed_files: u64,
    pub total_bytes: u64,
    pub transferred_bytes: u64,
    pub current_file: Option<String>,
}

// ---- Thumbnail ----
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThumbnailSize {
    Xs,  // 32x32
    Sm,  // 64x64
    Md,  // 128x128
    Lg,  // 256x256
}

impl ThumbnailSize {
    pub fn pixels(&self) -> u32 {
        match self {
            ThumbnailSize::Xs => 32,
            ThumbnailSize::Sm => 64,
            ThumbnailSize::Md => 128,
            ThumbnailSize::Lg => 256,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            ThumbnailSize::Xs => "xs",
            ThumbnailSize::Sm => "sm",
            ThumbnailSize::Md => "md",
            ThumbnailSize::Lg => "lg",
        }
    }
}

// ---- Media Type ----
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MediaType {
    Image,
    Video,
    Audio,
}

impl MediaType {
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "svg" | "heic" => {
                Some(MediaType::Image)
            }
            "mp4" | "mov" | "avi" | "mkv" | "webm" => Some(MediaType::Video),
            "mp3" | "wav" | "flac" | "aac" | "ogg" => Some(MediaType::Audio),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            MediaType::Image => "image",
            MediaType::Video => "video",
            MediaType::Audio => "audio",
        }
    }
}

// ---- Folder Node (for frontend) ----
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FolderNode {
    pub id: String,
    pub name: String,
    pub path: String,
    pub parent_id: Option<String>,
    pub children: Vec<FolderNode>,
    pub sync_status: SyncStatus,
    pub created_at: i64,
    pub updated_at: i64,
    pub project_id: Option<String>,
}

// ---- Project Item (for frontend) ----
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectItem {
    pub id: String,
    pub name: String,
    pub root_path: String,
    pub created_at: i64,
    pub updated_at: i64,
}

// ---- File Item (for frontend) ----
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileItem {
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
    pub sync_status: SyncStatus,
    pub created_at: i64,
    pub updated_at: i64,
}

// ---- Favorite Item ----
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FavoriteItem {
    pub id: String,
    pub folder_id: String,
    pub folder_name: String,
    pub folder_path: String,
    pub sort_order: i32,
}

// ---- Recent Folder Item ----
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentFolderItem {
    pub id: String,
    pub folder_id: String,
    pub folder_name: String,
    pub folder_path: String,
    pub accessed_at: i64,
}

// ---- Storage Config ----
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StorageProvider {
    AwsS3,
    TencentCos,
    AliyunOss,
    CustomS3,
}

impl StorageProvider {
    pub fn as_str(&self) -> &str {
        match self {
            StorageProvider::AwsS3 => "aws_s3",
            StorageProvider::TencentCos => "tencent_cos",
            StorageProvider::AliyunOss => "aliyun_oss",
            StorageProvider::CustomS3 => "custom_s3",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageConfig {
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
pub struct StorageConfigInput {
    pub provider: String,
    pub endpoint: String,
    pub access_key: String,
    pub secret_key: String,
    pub bucket: String,
    pub region: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionTestResult {
    pub success: bool,
    pub message: String,
}

// ---- Conflict ----
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictResolution {
    KeepLocal,
    KeepRemote,
    KeepBoth,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictItem {
    pub file_id: String,
    pub file_name: String,
    pub local_hash: String,
    pub remote_hash: String,
    pub local_modified: i64,
    pub remote_modified: i64,
}

// ---- Sync Action (internal, not sent to frontend) ----
#[derive(Debug, Clone)]
pub enum SyncAction {
    Upload {
        local_path: std::path::PathBuf,
        remote_key: String,
    },
    Download {
        remote_key: String,
        local_path: std::path::PathBuf,
    },
    DeleteLocal {
        local_path: std::path::PathBuf,
    },
    DeleteRemote {
        remote_key: String,
    },
    Conflict {
        file_id: String,
        local_hash: String,
        remote_hash: String,
    },
}

// ---- Supported Extensions ----
pub const SUPPORTED_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "bmp", "webp", "svg", "heic",
    "mp4", "mov", "avi", "mkv", "webm",
    "mp3", "wav", "flac", "aac", "ogg",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sync_status_roundtrip() {
        assert_eq!(SyncStatus::from_str("synced"), SyncStatus::Synced);
        assert_eq!(SyncStatus::from_str("conflict"), SyncStatus::Conflict);
        assert_eq!(SyncStatus::from_str("pending"), SyncStatus::Pending);
        assert_eq!(SyncStatus::from_str("unknown"), SyncStatus::Pending);

        assert_eq!(SyncStatus::Synced.as_str(), "synced");
        assert_eq!(SyncStatus::Pending.as_str(), "pending");
        assert_eq!(SyncStatus::Conflict.as_str(), "conflict");
    }

    #[test]
    fn test_thumbnail_size_pixels() {
        assert_eq!(ThumbnailSize::Xs.pixels(), 32);
        assert_eq!(ThumbnailSize::Sm.pixels(), 64);
        assert_eq!(ThumbnailSize::Md.pixels(), 128);
        assert_eq!(ThumbnailSize::Lg.pixels(), 256);
    }

    #[test]
    fn test_thumbnail_size_str() {
        assert_eq!(ThumbnailSize::Xs.as_str(), "xs");
        assert_eq!(ThumbnailSize::Sm.as_str(), "sm");
        assert_eq!(ThumbnailSize::Md.as_str(), "md");
        assert_eq!(ThumbnailSize::Lg.as_str(), "lg");
    }

    #[test]
    fn test_media_type_from_extension() {
        // Images
        assert_eq!(MediaType::from_extension("jpg"), Some(MediaType::Image));
        assert_eq!(MediaType::from_extension("JPEG"), Some(MediaType::Image));
        assert_eq!(MediaType::from_extension("png"), Some(MediaType::Image));
        assert_eq!(MediaType::from_extension("gif"), Some(MediaType::Image));
        assert_eq!(MediaType::from_extension("webp"), Some(MediaType::Image));
        assert_eq!(MediaType::from_extension("svg"), Some(MediaType::Image));
        assert_eq!(MediaType::from_extension("heic"), Some(MediaType::Image));
        assert_eq!(MediaType::from_extension("bmp"), Some(MediaType::Image));

        // Videos
        assert_eq!(MediaType::from_extension("mp4"), Some(MediaType::Video));
        assert_eq!(MediaType::from_extension("MOV"), Some(MediaType::Video));
        assert_eq!(MediaType::from_extension("avi"), Some(MediaType::Video));
        assert_eq!(MediaType::from_extension("mkv"), Some(MediaType::Video));
        assert_eq!(MediaType::from_extension("webm"), Some(MediaType::Video));

        // Audio
        assert_eq!(MediaType::from_extension("mp3"), Some(MediaType::Audio));
        assert_eq!(MediaType::from_extension("WAV"), Some(MediaType::Audio));
        assert_eq!(MediaType::from_extension("flac"), Some(MediaType::Audio));
        assert_eq!(MediaType::from_extension("aac"), Some(MediaType::Audio));
        assert_eq!(MediaType::from_extension("ogg"), Some(MediaType::Audio));

        // Unknown
        assert_eq!(MediaType::from_extension("txt"), None);
        assert_eq!(MediaType::from_extension("pdf"), None);
        assert_eq!(MediaType::from_extension("exe"), None);
    }

    #[test]
    fn test_media_type_as_str() {
        assert_eq!(MediaType::Image.as_str(), "image");
        assert_eq!(MediaType::Video.as_str(), "video");
        assert_eq!(MediaType::Audio.as_str(), "audio");
    }

    #[test]
    fn test_storage_provider_as_str() {
        assert_eq!(StorageProvider::AwsS3.as_str(), "aws_s3");
        assert_eq!(StorageProvider::TencentCos.as_str(), "tencent_cos");
        assert_eq!(StorageProvider::AliyunOss.as_str(), "aliyun_oss");
        assert_eq!(StorageProvider::CustomS3.as_str(), "custom_s3");
    }

    #[test]
    fn test_sync_state_serialization() {
        let idle = SyncState::Idle;
        let json = serde_json::to_string(&idle).unwrap();
        assert!(json.contains("idle"));

        let syncing = SyncState::Syncing {
            progress: SyncProgress {
                total_files: 10,
                completed_files: 5,
                total_bytes: 1000,
                transferred_bytes: 500,
                current_file: Some("test.jpg".to_string()),
            },
        };
        let json = serde_json::to_string(&syncing).unwrap();
        assert!(json.contains("syncing"));
        assert!(json.contains("test.jpg"));

        let error = SyncState::Error {
            message: "connection refused".to_string(),
        };
        let json = serde_json::to_string(&error).unwrap();
        assert!(json.contains("error"));
        assert!(json.contains("connection refused"));
    }

    #[test]
    fn test_supported_extensions_count() {
        assert_eq!(SUPPORTED_EXTENSIONS.len(), 18);
    }

    #[test]
    fn test_conflict_resolution_serialization() {
        let keep_local = ConflictResolution::KeepLocal;
        let json = serde_json::to_string(&keep_local).unwrap();
        assert!(json.contains("keep_local"));

        let keep_remote = ConflictResolution::KeepRemote;
        let json = serde_json::to_string(&keep_remote).unwrap();
        assert!(json.contains("keep_remote"));

        let keep_both = ConflictResolution::KeepBoth;
        let json = serde_json::to_string(&keep_both).unwrap();
        assert!(json.contains("keep_both"));
    }
}
