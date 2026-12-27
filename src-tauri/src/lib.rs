mod commands;
mod db;
mod domain;
mod error;
mod services;
mod state;

use tauri::Manager;

use crate::error::AppError;
use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir().map_err(|error| {
                eprintln!("Unknown app data directory: {error}");
                AppError::io("Brak katalogu danych aplikacji.")
            })?;

            let connection = db::open_database(&app_data_dir).map_err(|error| {
                eprintln!("{}: {}", error.code.as_str(), error.message);
                error
            })?;

            app.manage(AppState::new(connection));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::companies::get_companies,
            commands::companies::create_company,
            commands::companies::rename_company,
            commands::companies::delete_company,
            commands::entries::get_entries,
            commands::entries::delete_entry,
            commands::settings::get_settings,
            commands::settings::update_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running application");
}
