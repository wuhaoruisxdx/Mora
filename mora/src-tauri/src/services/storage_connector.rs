use crate::errors::MoraError;
use async_trait::async_trait;
use s3::bucket::Bucket;
use s3::creds::Credentials;
use s3::Region;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteObject {
    pub key: String,
    pub size: u64,
    pub etag: String,
    pub last_modified: i64,
}

#[async_trait]
pub trait StorageConnectorTrait: Send + Sync {
    async fn test_connection(&self) -> Result<(), MoraError>;
    async fn list_objects(&self, prefix: &str) -> Result<Vec<RemoteObject>, MoraError>;
    async fn upload_file(&self, local_path: &Path, remote_key: &str) -> Result<(), MoraError>;
    async fn download_file(&self, remote_key: &str, local_path: &Path) -> Result<(), MoraError>;
    async fn delete_object(&self, remote_key: &str) -> Result<(), MoraError>;
}

pub struct S3Connector {
    bucket: Box<Bucket>,
}

impl S3Connector {
    pub fn new(
        endpoint: &str,
        access_key: &str,
        secret_key: &str,
        bucket_name: &str,
        region: &str,
    ) -> Result<Self, MoraError> {
        let region = if endpoint.is_empty() {
            region.parse::<Region>().unwrap_or(Region::UsEast1)
        } else {
            Region::Custom {
                region: region.to_string(),
                endpoint: endpoint.to_string(),
            }
        };

        let credentials = Credentials::new(
            Some(access_key),
            Some(secret_key),
            None,
            None,
            None,
        )
        .map_err(|e| MoraError::Storage(format!("Invalid credentials: {}", e)))?;

        let bucket = Bucket::new(bucket_name, region, credentials)
            .map_err(|e| MoraError::Storage(format!("Failed to create bucket: {}", e)))?
            .with_path_style();

        Ok(S3Connector { bucket })
    }
}

#[async_trait]
impl StorageConnectorTrait for S3Connector {
    async fn test_connection(&self) -> Result<(), MoraError> {
        self.bucket
            .list("".to_string(), Some("/".to_string()))
            .await
            .map_err(|e| MoraError::Storage(format!("Connection test failed: {}", e)))?;
        Ok(())
    }

    async fn list_objects(&self, prefix: &str) -> Result<Vec<RemoteObject>, MoraError> {
        let results = self
            .bucket
            .list(prefix.to_string(), None)
            .await
            .map_err(|e| MoraError::Storage(format!("List objects failed: {}", e)))?;

        let mut objects = Vec::new();
        for result in results {
            for obj in result.contents {
                objects.push(RemoteObject {
                    key: obj.key,
                    size: obj.size,
                    etag: obj.e_tag.unwrap_or_default().trim_matches('"').to_string(),
                    last_modified: chrono::DateTime::parse_from_rfc3339(&obj.last_modified)
                        .map(|dt| dt.timestamp_millis())
                        .unwrap_or(0),
                });
            }
        }
        Ok(objects)
    }

    async fn upload_file(&self, local_path: &Path, remote_key: &str) -> Result<(), MoraError> {
        let content = tokio::fs::read(local_path)
            .await
            .map_err(|e| MoraError::Storage(format!("Failed to read file: {}", e)))?;

        self.bucket
            .put_object(remote_key, &content)
            .await
            .map_err(|e| MoraError::Storage(format!("Upload failed: {}", e)))?;
        Ok(())
    }

    async fn download_file(&self, remote_key: &str, local_path: &Path) -> Result<(), MoraError> {
        let response = self
            .bucket
            .get_object(remote_key)
            .await
            .map_err(|e| MoraError::Storage(format!("Download failed: {}", e)))?;

        if let Some(parent) = local_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| MoraError::Storage(format!("Failed to create directory: {}", e)))?;
        }

        tokio::fs::write(local_path, response.bytes())
            .await
            .map_err(|e| MoraError::Storage(format!("Failed to write file: {}", e)))?;
        Ok(())
    }

    async fn delete_object(&self, remote_key: &str) -> Result<(), MoraError> {
        self.bucket
            .delete_object(remote_key)
            .await
            .map_err(|e| MoraError::Storage(format!("Delete failed: {}", e)))?;
        Ok(())
    }
}
