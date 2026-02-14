use crate::errors::MoraError;
use crate::services::storage_connector::{S3Connector, StorageConnectorTrait};
use crate::types::{ConnectionTestResult, StorageConfig, StorageConfigInput};
use crate::AppState;
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub fn get_storage_configs(state: State<'_, AppState>) -> Result<Vec<StorageConfig>, MoraError> {
    let rows = state.db.get_all_storage_configs()?;
    let mut configs = Vec::new();
    for row in rows {
        configs.push(StorageConfig {
            id: row.id,
            provider: row.provider,
            endpoint: state.crypto.decrypt(&row.endpoint).unwrap_or_default(),
            access_key: "\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}"
                .to_string(), // Don't expose key
            secret_key: "\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}"
                .to_string(),
            bucket: state.crypto.decrypt(&row.bucket).unwrap_or_default(),
            region: row.region,
            is_active: row.is_active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        });
    }
    Ok(configs)
}

#[tauri::command]
pub fn save_storage_config(
    state: State<'_, AppState>,
    config: StorageConfigInput,
) -> Result<StorageConfig, MoraError> {
    let now = chrono::Utc::now().timestamp_millis();
    let id = Uuid::new_v4().to_string();

    let row = crate::db::models::StorageConfigRow {
        id: id.clone(),
        provider: config.provider.clone(),
        endpoint: state.crypto.encrypt(&config.endpoint)?,
        access_key: state.crypto.encrypt(&config.access_key)?,
        secret_key: state.crypto.encrypt(&config.secret_key)?,
        bucket: state.crypto.encrypt(&config.bucket)?,
        region: config.region.clone(),
        is_active: false,
        created_at: now,
        updated_at: now,
    };

    state.db.insert_storage_config(&row)?;

    Ok(StorageConfig {
        id,
        provider: config.provider,
        endpoint: config.endpoint,
        access_key: "\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}"
            .to_string(),
        secret_key: "\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}"
            .to_string(),
        bucket: config.bucket,
        region: config.region,
        is_active: false,
        created_at: now,
        updated_at: now,
    })
}

#[tauri::command]
pub fn delete_storage_config(
    state: State<'_, AppState>,
    config_id: String,
) -> Result<(), MoraError> {
    state.db.delete_storage_config(&config_id)?;
    Ok(())
}

#[tauri::command]
pub async fn test_connection(
    config: StorageConfigInput,
) -> Result<ConnectionTestResult, MoraError> {
    let connector = S3Connector::new(
        &config.endpoint,
        &config.access_key,
        &config.secret_key,
        &config.bucket,
        &config.region,
    )?;

    match connector.test_connection().await {
        Ok(()) => Ok(ConnectionTestResult {
            success: true,
            message: "Connection successful".to_string(),
        }),
        Err(e) => Ok(ConnectionTestResult {
            success: false,
            message: format!("Connection failed: {}", e),
        }),
    }
}

#[tauri::command]
pub fn set_active_config(
    state: State<'_, AppState>,
    config_id: String,
) -> Result<(), MoraError> {
    state.db.set_active_config(&config_id)?;
    Ok(())
}
