use crate::db;
use crate::domain::entry::{validate_range, Entry};
use crate::error::AppError;
use crate::state::AppState;

pub fn get_range(state: &AppState, from_ms: i64, to_ms: i64) -> Result<Vec<Entry>, AppError> {
    validate_range(from_ms, to_ms)?;
    let connection = state.lock_db()?;
    db::entries::get_range(&connection, from_ms, to_ms)
}

pub fn delete(state: &AppState, id: i64) -> Result<(), AppError> {
    let connection = state.lock_db()?;
    db::entries::delete(&connection, id)
}
