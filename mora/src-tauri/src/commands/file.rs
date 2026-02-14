use crate::AppState;
use crate::errors::MoraError;
use crate::services::folder_manager::FolderManager;
use crate::types::FileItem;
use tauri::State;

#[tauri::command]
pub fn list_files(state: State<'_, AppState>, folder_id: String) -> Result<Vec<FileItem>, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.list_files(&folder_id)
}

#[tauri::command]
pub fn rename_file(state: State<'_, AppState>, file_id: String, new_name: String) -> Result<FileItem, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.rename_file(&file_id, &new_name)
}

#[tauri::command]
pub fn move_files(state: State<'_, AppState>, file_ids: Vec<String>, target_folder_id: String) -> Result<Vec<FileItem>, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.move_files(&file_ids, &target_folder_id)
}

#[tauri::command]
pub fn copy_files(state: State<'_, AppState>, file_ids: Vec<String>, target_folder_id: String) -> Result<Vec<FileItem>, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.copy_files(&file_ids, &target_folder_id)
}

#[tauri::command]
pub fn delete_files(state: State<'_, AppState>, file_ids: Vec<String>) -> Result<(), MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.delete_files(&file_ids)
}

#[tauri::command]
pub fn get_file_info(state: State<'_, AppState>, file_id: String) -> Result<FileItem, MoraError> {
    let fm = FolderManager::new(state.db.clone());
    fm.get_file_info(&file_id)
}
