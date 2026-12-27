use tauri::State;

use crate::domain::settings::Settings;
use crate::error::AppError;
use crate::services;
use crate::state::AppState;

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Result<Settings, AppError> {
    services::settings::get(&state)
}

#[tauri::command]
pub fn update_settings(state: State<AppState>, settings: Settings) -> Result<Settings, AppError> {
    services::settings::update(&state, settings)
}
