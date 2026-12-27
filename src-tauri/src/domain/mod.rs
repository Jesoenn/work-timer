pub mod company;
pub mod entry;
pub mod settings;

use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::AppError;

pub fn now_ms() -> Result<i64, AppError> {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| AppError::io("Nie udało się odczytać czasu systemowego."))?;

    i64::try_from(duration.as_millis())
        .map_err(|_| AppError::io("Nie udało się odczytać czasu systemowego."))
}
