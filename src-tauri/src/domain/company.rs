use serde::Serialize;

use crate::error::AppError;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Company {
    pub id: i64,
    pub name: String,
    pub created_at_ms: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompanyListItem {
    pub id: i64,
    pub name: String,
    pub created_at_ms: i64,
    pub month_duration_seconds: i64,
    pub last_entry_at_ms: Option<i64>,
}

pub fn normalize_name(name: &str) -> Result<String, AppError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(AppError::validation("Nazwa firmy nie może być pusta."));
    }
    Ok(trimmed.to_string())
}

pub fn names_equal(left: &str, right: &str) -> bool {
    left.to_lowercase() == right.to_lowercase()
}
