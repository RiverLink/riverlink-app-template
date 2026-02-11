use serde::{Deserialize, Serialize};

/// テレメトリ送信ペイロード（サーバーに送信する JSON）
#[derive(Debug, Serialize, Deserialize)]
pub struct TelemetryPayload {
    pub user_id: String,
    pub payload_version: i32,
    pub app_version: String,
    pub os_name: String,
    pub os_version: String,
    pub logged_in_at: String, // ISO 8601
    pub feature_summary: Vec<FeatureSummary>,
    pub solver_summary: Vec<SolverSummary>,
}

/// 機能利用サマリー（集計済み）
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FeatureSummary {
    pub feature_id: String,
    pub count: i64,
    pub total_duration_s: i64,
}

/// ソルバー利用サマリー（集計済み）
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SolverSummary {
    pub solver_name: String,
    pub solver_version: String,
    pub count: i64,
    pub total_duration_s: i64,
    pub avg_mesh_cells: i64,
}

/// アプリバージョン（Cargo.toml から取得）
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// テレメトリ ペイロードバージョン
pub const PAYLOAD_VERSION: i32 = 1;

impl TelemetryPayload {
    /// OS 情報を自動取得してペイロードを構築
    pub fn new(
        user_id: String,
        feature_summary: Vec<FeatureSummary>,
        solver_summary: Vec<SolverSummary>,
    ) -> Self {
        Self {
            user_id,
            payload_version: PAYLOAD_VERSION,
            app_version: APP_VERSION.to_string(),
            os_name: std::env::consts::OS.to_string(),
            os_version: os_version_string(),
            logged_in_at: chrono::Utc::now().to_rfc3339(),
            feature_summary,
            solver_summary,
        }
    }
}

/// OS バージョン文字列を取得
fn os_version_string() -> String {
    #[cfg(target_os = "windows")]
    {
        // Windows のバージョン情報
        format!(
            "{} {}",
            std::env::consts::OS,
            std::env::consts::ARCH
        )
    }
    #[cfg(not(target_os = "windows"))]
    {
        format!(
            "{} {}",
            std::env::consts::OS,
            std::env::consts::ARCH
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payload_creation() {
        let payload = TelemetryPayload::new(
            "test-user-id".to_string(),
            vec![FeatureSummary {
                feature_id: "gis_edit".to_string(),
                count: 5,
                total_duration_s: 300,
            }],
            vec![],
        );
        assert_eq!(payload.payload_version, PAYLOAD_VERSION);
        assert_eq!(payload.app_version, APP_VERSION);
        assert!(!payload.os_name.is_empty());
        assert!(!payload.logged_in_at.is_empty());
        assert_eq!(payload.feature_summary.len(), 1);
    }
}
