use crate::db;
use crate::domain::settings::Settings;
use crate::error::AppError;
use crate::state::AppState;

pub fn get(state: &AppState) -> Result<Settings, AppError> {
    let connection = state.lock_db()?;
    db::settings::get(&connection)
}

pub fn update(state: &AppState, settings: Settings) -> Result<Settings, AppError> {
    let connection = state.lock_db()?;

    if let Some(company_id) = settings.last_company_id {
        if !db::companies::exists(&connection, company_id)? {
            return Err(AppError::not_found("Nie znaleziono firmy."));
        }
    }

    db::settings::update(&connection, &settings)
}
