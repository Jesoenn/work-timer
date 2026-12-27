use rusqlite::{params, Connection};

use crate::domain::settings::Settings;
use crate::error::AppError;

pub fn get(connection: &Connection) -> Result<Settings, AppError> {
    connection
        .query_row(
            "SELECT always_on_top, compact, last_company_id, window_x, window_y
             FROM settings
             WHERE id = 1",
            [],
            |row| {
                Ok(Settings {
                    always_on_top: row.get::<_, i64>(0)? != 0,
                    compact: row.get::<_, i64>(1)? != 0,
                    last_company_id: row.get(2)?,
                    window_x: row.get(3)?,
                    window_y: row.get(4)?,
                })
            },
        )
        .map_err(|error| {
            eprintln!("Nie udało się odczytać ustawień: {error}");
            AppError::from(error)
        })
}

pub fn update(connection: &Connection, settings: &Settings) -> Result<Settings, AppError> {
    let updated = connection.execute(
        "UPDATE settings
         SET always_on_top = ?1,
             compact = ?2,
             last_company_id = ?3,
             window_x = ?4,
             window_y = ?5
         WHERE id = 1",
        params![
            i64::from(settings.always_on_top),
            i64::from(settings.compact),
            settings.last_company_id,
            settings.window_x,
            settings.window_y
        ],
    )?;

    if updated == 0 {
        return Err(AppError::db("Nie udało się zapisać ustawień."));
    }

    get(connection)
}
