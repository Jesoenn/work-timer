use serde::Serialize;

use crate::error::AppError;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: i64,
    pub company_id: Option<i64>,
    pub company_name: String,
    pub started_at_ms: i64,
    pub stopped_at_ms: i64,
    pub duration_seconds: i64,
    pub note: Option<String>,
}

pub fn validate_range(from_ms: i64, to_ms: i64) -> Result<(), AppError> {
    if from_ms > to_ms {
        return Err(AppError::validation(
            "Początek zakresu nie może być późniejszy niż koniec.",
        ));
    }
    Ok(())
}
