use tauri::State;

use crate::domain::entry::Entry;
use crate::error::AppError;
use crate::services;
use crate::state::AppState;

#[tauri::command]
pub fn get_entries(
    state: State<AppState>,
    from_ms: i64,
    to_ms: i64,
) -> Result<Vec<Entry>, AppError> {
    services::entries::get_range(&state, from_ms, to_ms)
}

#[tauri::command]
pub fn delete_entry(state: State<AppState>, id: i64) -> Result<(), AppError> {
    services::entries::delete(&state, id)
}
