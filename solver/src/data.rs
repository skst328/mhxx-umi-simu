pub mod armor;
pub mod skill;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DataError {
    #[error("JSONの形式が不正: {0}")]
    Json(#[from] serde_json::Error),
    #[error("未知のスキル系統: {0}")]
    UnknownCategory(String),
}
