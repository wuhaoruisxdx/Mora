use crate::AppState;
use crate::errors::MoraError;
use crate::services::project_manager::ProjectManager;
use crate::types::{FolderNode, ProjectItem};
use tauri::State;

#[tauri::command]
pub fn get_projects(state: State<'_, AppState>) -> Result<Vec<ProjectItem>, MoraError> {
    let pm = ProjectManager::new(state.db.clone());
    pm.get_projects()
}

#[tauri::command]
pub fn create_project(
    state: State<'_, AppState>,
    name: String,
    root_path: String,
) -> Result<ProjectItem, MoraError> {
    let pm = ProjectManager::new(state.db.clone());
    pm.create_project(&name, &root_path)
}

#[tauri::command]
pub fn delete_project(
    state: State<'_, AppState>,
    project_id: String,
) -> Result<(), MoraError> {
    let pm = ProjectManager::new(state.db.clone());
    pm.delete_project(&project_id)
}

#[tauri::command]
pub fn refresh_project(
    state: State<'_, AppState>,
    project_id: String,
) -> Result<ProjectItem, MoraError> {
    let pm = ProjectManager::new(state.db.clone());
    pm.refresh_project(&project_id)
}

#[tauri::command]
pub fn get_project_folder_tree(
    state: State<'_, AppState>,
    project_id: String,
) -> Result<Vec<FolderNode>, MoraError> {
    let pm = ProjectManager::new(state.db.clone());
    pm.get_project_folder_tree(&project_id)
}
