use crate::AppState;
use crate::errors::MoraError;
use crate::services::thumbnail_gen::ThumbnailGenerator;
use crate::services::folder_manager::FolderManager;
use crate::types::ThumbnailSize;
use std::collections::HashMap;
use tauri::Manager;
use tauri::State;

#[tauri::command]
pub fn get_thumbnail(
    state: State<'_, AppState>,
    app_handle: tauri::AppHandle,
    file_id: String,
    size: ThumbnailSize,
) -> Result<String, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    let file = fm.get_file_info(&file_id)?;

    let app_data_dir = app_handle.path().app_data_dir()
        .map_err(|e| MoraError::Thumbnail(format!("Failed to get app data dir: {}", e)))?;
    let gen = ThumbnailGenerator::new(&app_data_dir);

    let hash = file.content_hash.as_deref().unwrap_or("no-hash");
    gen.get_thumbnail(hash, &file.local_path, &file.media_type, &size)
}

#[tauri::command]
pub fn batch_get_thumbnails(
    state: State<'_, AppState>,
    app_handle: tauri::AppHandle,
    file_ids: Vec<String>,
    size: ThumbnailSize,
) -> Result<HashMap<String, String>, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    let app_data_dir = app_handle.path().app_data_dir()
        .map_err(|e| MoraError::Thumbnail(format!("Failed to get app data dir: {}", e)))?;
    let gen = ThumbnailGenerator::new(&app_data_dir);

    let mut file_infos = Vec::new();
    for fid in &file_ids {
        if let Ok(file) = fm.get_file_info(fid) {
            let hash = file.content_hash.clone().unwrap_or_default();
            file_infos.push((file.id, hash, file.local_path, file.media_type));
        }
    }

    Ok(gen.batch_get_thumbnails(&file_infos, &size))
}

#[tauri::command]
pub fn clear_thumbnail_cache(app_handle: tauri::AppHandle) -> Result<(), MoraError> {
    let app_data_dir = app_handle.path().app_data_dir()
        .map_err(|e| MoraError::Thumbnail(format!("Failed to get app data dir: {}", e)))?;
    let cache_dir = app_data_dir.join("thumbnails");
    if cache_dir.exists() {
        std::fs::remove_dir_all(&cache_dir)?;
        std::fs::create_dir_all(&cache_dir)?;
    }
    Ok(())
}
