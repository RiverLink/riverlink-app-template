use serde::{Deserialize, Serialize};

/// アプリケーション統一エラー型
/// フロントエンドには翻訳キー（code）とパラメータを返す
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppError {
    /// 翻訳キー (例: "auth.offlineExpired", "license.invalid")
    pub code: String,
    /// 翻訳パラメータ (例: { "days": 7 })
    pub params: Option<serde_json::Value>,
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AppError({})", self.code)
    }
}

impl std::error::Error for AppError {}

/// 内部エラー型 (thiserror)
/// Rust 内部のエラーハンドリング用。フロントエンドには AppError に変換して返す
#[derive(Debug, thiserror::Error)]
pub enum LicenseError {
    #[error("License file not found")]
    NotFound,

    #[error("Failed to read license file: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Failed to decrypt license: {0}")]
    DecryptionError(String),

    #[error("Failed to parse license: {0}")]
    ParseError(String),

    #[error("Invalid signature")]
    InvalidSignature,

    #[error("Machine fingerprint mismatch")]
    FingerprintMismatch,

    #[error("Clock rollback detected")]
    ClockRollback,

    #[error("Serialization error: {0}")]
    #[allow(dead_code)]
    SerializationError(String),

    #[error("Key generation error: {0}")]
    KeyError(String),
}

impl From<LicenseError> for AppError {
    fn from(err: LicenseError) -> Self {
        match err {
            LicenseError::NotFound => AppError {
                code: "license.notFound".to_string(),
                params: None,
            },
            LicenseError::IoError(_) => AppError {
                code: "license.storageError".to_string(),
                params: None,
            },
            LicenseError::DecryptionError(_) => AppError {
                code: "license.decryptionFailed".to_string(),
                params: None,
            },
            LicenseError::ParseError(_) => AppError {
                code: "license.invalid".to_string(),
                params: None,
            },
            LicenseError::InvalidSignature => AppError {
                code: "license.invalid".to_string(),
                params: None,
            },
            LicenseError::FingerprintMismatch => AppError {
                code: "license.invalid".to_string(),
                params: None,
            },
            LicenseError::ClockRollback => AppError {
                code: "license.clockRollback".to_string(),
                params: None,
            },
            LicenseError::SerializationError(_) => AppError {
                code: "license.storageError".to_string(),
                params: None,
            },
            LicenseError::KeyError(_) => AppError {
                code: "license.invalid".to_string(),
                params: None,
            },
        }
    }
}

/// テレメトリ内部エラー型
#[derive(Debug, thiserror::Error)]
pub enum TelemetryError {
    #[error("Telemetry storage error: {0}")]
    Storage(String),

    #[error("Telemetry HTTP error: {0}")]
    HttpError(String),

    #[error("Telemetry serialization error: {0}")]
    #[allow(dead_code)]
    SerializationError(String),
}

impl From<TelemetryError> for AppError {
    fn from(err: TelemetryError) -> Self {
        match err {
            TelemetryError::Storage(_) => AppError {
                code: "telemetry.storageError".to_string(),
                params: None,
            },
            TelemetryError::HttpError(_) => AppError {
                code: "telemetry.sendFailed".to_string(),
                params: None,
            },
            TelemetryError::SerializationError(_) => AppError {
                code: "telemetry.serializationError".to_string(),
                params: None,
            },
        }
    }
}

// Tauri IPC でエラーを返すための変換:
// AppError は Serialize を実装しているため、
// Tauri の blanket impl (From<T: Serialize> for InvokeError) により
// 自動的に InvokeError に変換される。手動実装は不要。
