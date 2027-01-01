//! ゲームデータの読込 (JSON -> 構造体)

pub mod armor;
pub mod skill;

use thiserror::Error;

/// データ読込時のエラー
#[derive(Debug, Error)]
pub enum DataError {
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unknown skill category: {0}")]
    UnknownCategory(String),
}
