use thiserror::Error;
use serde::Serialize;

#[derive(Debug, Error)]
pub enum MoraError {
    #[error("File system error: {0}")]
    FileSystem(#[from] std::io::Error),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Storage error: {0}")]
    Storage(String),

    #[error("Sync error: {0}")]
    Sync(String),

    #[error("Thumbnail error: {0}")]
    Thumbnail(String),

    #[error("Crypto error: {0}")]
    Crypto(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("R2D2 pool error: {0}")]
    Pool(#[from] r2d2::Error),
}

// Implement Serialize for Tauri command return
impl Serialize for MoraError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display_messages() {
        let err = MoraError::Storage("bucket not found".to_string());
        assert_eq!(err.to_string(), "Storage error: bucket not found");

        let err = MoraError::Validation("name is empty".to_string());
        assert_eq!(err.to_string(), "Validation error: name is empty");

        let err = MoraError::NotFound("folder xyz".to_string());
        assert_eq!(err.to_string(), "Not found: folder xyz");

        let err = MoraError::Conflict("hash mismatch".to_string());
        assert_eq!(err.to_string(), "Conflict: hash mismatch");

        let err = MoraError::Crypto("decryption failed".to_string());
        assert_eq!(err.to_string(), "Crypto error: decryption failed");

        let err = MoraError::Thumbnail("bad format".to_string());
        assert_eq!(err.to_string(), "Thumbnail error: bad format");

        let err = MoraError::Sync("timeout".to_string());
        assert_eq!(err.to_string(), "Sync error: timeout");
    }

    #[test]
    fn test_error_serialization() {
        let err = MoraError::Storage("test error".to_string());
        let json = serde_json::to_string(&err).unwrap();
        assert_eq!(json, "\"Storage error: test error\"");
    }

    #[test]
    fn test_io_error_conversion() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file gone");
        let mora_err: MoraError = io_err.into();
        assert!(mora_err.to_string().contains("file gone"));
    }
}
