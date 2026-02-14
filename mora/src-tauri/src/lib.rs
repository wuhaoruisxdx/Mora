mod commands;
mod db;
mod errors;
mod services;
pub mod types;

use std::sync::Arc;
use tauri::Manager;

pub struct AppState {
    pub db: Arc<db::Database>,
    pub crypto: Arc<services::crypto::CryptoService>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_http::init())
        .invoke_handler(tauri::generate_handler![
            commands::folder::get_folder_tree,
            commands::folder::get_folder_children,
            commands::folder::create_folder,
            commands::folder::rename_folder,
            commands::folder::move_folder,
            commands::folder::copy_folder,
            commands::folder::delete_folder,
            commands::folder::get_favorites,
            commands::folder::add_favorite,
            commands::folder::remove_favorite,
            commands::folder::get_recent_folders,
            commands::folder::record_folder_access,
            commands::file::list_files,
            commands::file::rename_file,
            commands::file::move_files,
            commands::file::copy_files,
            commands::file::delete_files,
            commands::file::get_file_info,
            commands::thumbnail::get_thumbnail,
            commands::thumbnail::batch_get_thumbnails,
            commands::thumbnail::clear_thumbnail_cache,
            // Storage commands
            commands::storage::get_storage_configs,
            commands::storage::save_storage_config,
            commands::storage::delete_storage_config,
            commands::storage::test_connection,
            commands::storage::set_active_config,
            // Sync commands
            commands::sync::get_sync_status,
            commands::sync::set_sync_mode,
            commands::sync::trigger_sync,
            commands::sync::get_sync_progress,
            commands::sync::resolve_conflict,
            commands::sync::get_conflicts,
            commands::sync::get_setting,
            commands::sync::set_setting,
            // Project commands
            commands::project::get_projects,
            commands::project::create_project,
            commands::project::delete_project,
            commands::project::refresh_project,
            commands::project::get_project_folder_tree,
        ])
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to get app data dir");

            // Initialize database
            let database =
                db::Database::init(&app_data_dir).expect("Failed to initialize database");

            // Initialize crypto service
            let crypto = services::crypto::CryptoService::init()
                .expect("Failed to initialize crypto service");

            // Register managed state
            let state = AppState {
                db: Arc::new(database),
                crypto: Arc::new(crypto),
            };
            app.manage(state);

            log::info!("Mora initialized successfully");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
