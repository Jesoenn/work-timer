use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub always_on_top: bool,
    pub compact: bool,
    pub last_company_id: Option<i64>,
    pub window_x: Option<i32>,
    pub window_y: Option<i32>,
}
