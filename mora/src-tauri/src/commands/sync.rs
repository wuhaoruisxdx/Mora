use crate::errors::MoraError;
use crate::types::{ConflictItem, ConflictResolution, SyncMode, SyncProgress, SyncState};
use crate::AppState;
use tauri::State;

#[tauri::command]
pub fn get_sync_status(state: State<'_, AppState>) -> Result<SyncState, MoraError> {
    let active = state.db.get_active_storage_config()?;
    if active.is_none() {
        return Ok(SyncState::Unconfigured);
    }
    Ok(SyncState::Idle)
}

#[tauri::command]
pub fn set_sync_mode(state: State<'_, AppState>, mode: SyncMode) -> Result<(), MoraError> {
    let mode_str =
        serde_json::to_string(&mode).map_err(|e| MoraError::Sync(e.to_string()))?;
    state.db.set_setting("sync_mode", &mode_str)?;
    Ok(())
}

#[tauri::command]
pub fn trigger_sync(state: State<'_, AppState>) -> Result<(), MoraError> {
    let active = state.db.get_active_storage_config()?;
    if active.is_none() {
        return Err(MoraError::Sync("storage_not_configured".to_string()));
    }
    // Will be connected to SyncEngine in a later phase
    Ok(())
}

#[tauri::command]
pub fn get_sync_progress() -> Result<SyncProgress, MoraError> {
    Ok(SyncProgress::default())
}

#[tauri::command]
pub fn resolve_conflict(
    _file_id: String,
    _resolution: ConflictResolution,
) -> Result<(), MoraError> {
    Ok(())
}

#[tauri::command]
pub fn get_conflicts(state: State<'_, AppState>) -> Result<Vec<ConflictItem>, MoraError> {
    // Query conflict files
    let files = state.db.get_all_files()?;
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

// Settings commands
#[tauri::command]
pub fn get_setting(state: State<'_, AppState>, key: String) -> Result<String, MoraError> {
    state
        .db
        .get_setting(&key)?
        .ok_or_else(|| MoraError::NotFound(format!("Setting not found: {}", key)))
}

#[tauri::command]
pub fn set_setting(
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> Result<(), MoraError> {
    state.db.set_setting(&key, &value)?;
    Ok(())
}
