use crate::db;
use crate::domain::company::{normalize_name, Company, CompanyListItem};
use crate::domain::now_ms;
use crate::error::AppError;
use crate::state::AppState;

pub fn get_companies(state: &AppState) -> Result<Vec<CompanyListItem>, AppError> {
    let connection = state.lock_db()?;
    db::companies::get_all(&connection)
}

pub fn create(state: &AppState, name: &str) -> Result<Company, AppError> {
    let name = normalize_name(name)?;
    let connection = state.lock_db()?;

    if db::companies::name_taken(&connection, &name, None)? {
        return Err(AppError::conflict("Firma o tej nazwie już istnieje."));
    }

    db::companies::insert(&connection, &name, now_ms()?)
}

pub fn rename(state: &AppState, id: i64, name: &str) -> Result<Company, AppError> {
    let name = normalize_name(name)?;
    let connection = state.lock_db()?;

    db::companies::get(&connection, id)?;

    if db::companies::name_taken(&connection, &name, Some(id))? {
        return Err(AppError::conflict("Firma o tej nazwie już istnieje."));
    }

    db::companies::rename(&connection, id, &name)
}

pub fn delete(state: &AppState, id: i64) -> Result<(), AppError> {
    let connection = state.lock_db()?;
    db::companies::delete(&connection, id)
}
