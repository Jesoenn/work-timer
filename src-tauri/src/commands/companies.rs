use tauri::State;

use crate::domain::company::{Company, CompanyListItem};
use crate::error::AppError;
use crate::services;
use crate::state::AppState;

#[tauri::command]
pub fn get_companies(state: State<AppState>) -> Result<Vec<CompanyListItem>, AppError> {
    services::companies::get_companies(&state)
}

#[tauri::command]
pub fn create_company(state: State<AppState>, name: String) -> Result<Company, AppError> {
    services::companies::create(&state, &name)
}

#[tauri::command]
pub fn rename_company(
    state: State<AppState>,
    id: i64,
    name: String,
) -> Result<Company, AppError> {
    services::companies::rename(&state, id, &name)
}

#[tauri::command]
pub fn delete_company(state: State<AppState>, id: i64) -> Result<(), AppError> {
    services::companies::delete(&state, id)
}
