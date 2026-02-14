use crate::AppState;
use crate::errors::MoraError;
use crate::services::folder_manager::FolderManager;
use crate::types::{FavoriteItem, FolderNode, RecentFolderItem};
use tauri::State;

#[tauri::command]
pub fn get_folder_tree(state: State<'_, AppState>) -> Result<Vec<FolderNode>, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.get_folder_tree()
}

#[tauri::command]
pub fn get_folder_children(
    state: State<'_, AppState>,
    folder_id: String,
) -> Result<Vec<FolderNode>, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.get_folder_children(&folder_id)
}

#[tauri::command]
pub fn create_folder(
    state: State<'_, AppState>,
    parent_id: Option<String>,
    name: String,
) -> Result<FolderNode, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.create_folder(parent_id.as_deref(), &name)
}

#[tauri::command]
pub fn rename_folder(
    state: State<'_, AppState>,
    folder_id: String,
    new_name: String,
) -> Result<FolderNode, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.rename_folder(&folder_id, &new_name)
}

#[tauri::command]
pub fn move_folder(
    state: State<'_, AppState>,
    folder_id: String,
    new_parent_id: String,
) -> Result<FolderNode, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.move_folder(&folder_id, &new_parent_id)
}

#[tauri::command]
pub fn copy_folder(
    state: State<'_, AppState>,
    folder_id: String,
    target_id: String,
) -> Result<FolderNode, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.copy_folder(&folder_id, &target_id)
}

#[tauri::command]
pub fn delete_folder(
    state: State<'_, AppState>,
    folder_id: String,
) -> Result<(), MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.delete_folder(&folder_id)
}

#[tauri::command]
pub fn get_favorites(state: State<'_, AppState>) -> Result<Vec<FavoriteItem>, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.get_favorites()
}

#[tauri::command]
pub fn add_favorite(
    state: State<'_, AppState>,
    folder_id: String,
) -> Result<FavoriteItem, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.add_favorite(&folder_id)
}

#[tauri::command]
pub fn remove_favorite(
    state: State<'_, AppState>,
    folder_id: String,
) -> Result<(), MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.remove_favorite(&folder_id)
}

#[tauri::command]
pub fn get_recent_folders(
    state: State<'_, AppState>,
) -> Result<Vec<RecentFolderItem>, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.get_recent_folders()
}

#[tauri::command]
pub fn record_folder_access(
    state: State<'_, AppState>,
    folder_id: String,
) -> Result<(), MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.record_access(&folder_id)
}
