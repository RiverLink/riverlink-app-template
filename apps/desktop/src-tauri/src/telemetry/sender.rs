use crate::error::TelemetryError;
use super::db;
use super::payload::TelemetryPayload;

/// テレメトリ送信結果
#[derive(Debug)]
pub struct SendResult {
    pub success: bool,
    pub features_sent: usize,
    pub solvers_sent: usize,
    #[allow(dead_code)]
    pub cleaned_up: u64,
}

/// テレメトリを Supabase に送信
///
/// 1. オプトアウトチェック
/// 2. ローカル SQLite から未送信データを集計
/// 3. Supabase REST API (PostgREST) に POST
/// 4. 成功時: synced=1 にマーク + 古いデータ削除
/// 5. 失敗時: データを保持（次回ログイン時に再送）
pub async fn send_telemetry(
    user_id: &str,
    access_token: &str,
    supabase_url: &str,
    supabase_anon_key: &str,
) -> Result<SendResult, TelemetryError> {
    // オプトアウトチェック
    if db::is_opted_out()? {
        return Ok(SendResult {
            success: true,
            features_sent: 0,
            solvers_sent: 0,
            cleaned_up: 0,
        });
    }

    // 未送信データを集計
    let feature_summary = db::collect_feature_summary()?;
    let solver_summary = db::collect_solver_summary()?;

    let features_count = feature_summary.len();
    let solvers_count = solver_summary.len();

    // ペイロード構築
    let payload = TelemetryPayload::new(
        user_id.to_string(),
        feature_summary,
        solver_summary,
    );

    // Supabase REST API に送信（タイムアウト 10 秒）
    let url = format!("{}/rest/v1/telemetry_payloads", supabase_url);

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| TelemetryError::HttpError(format!("Failed to create HTTP client: {e}")))?;

    let response = client
        .post(&url)
        .header("apikey", supabase_anon_key)
        .header("Authorization", format!("Bearer {}", access_token))
        .header("Content-Type", "application/json")
        .header("Prefer", "return=minimal")
        .json(&payload)
        .send()
        .await
        .map_err(|e| TelemetryError::HttpError(format!("Failed to send telemetry: {e}")))?;

    if response.status().is_success() {
        // 送信成功: synced マーク + クリーンアップ
        db::mark_as_synced()?;
        let cleaned = db::cleanup_old_data()?;

        Ok(SendResult {
            success: true,
            features_sent: features_count,
            solvers_sent: solvers_count,
            cleaned_up: cleaned,
        })
    } else {
        let status = response.status();
        let body = response
            .text()
            .await
            .unwrap_or_else(|_| "unknown".to_string());
        eprintln!(
            "Telemetry send failed: status={}, body={}",
            status, body
        );

        // 失敗してもエラーにはしない（次回再送）
        Ok(SendResult {
            success: false,
            features_sent: 0,
            solvers_sent: 0,
            cleaned_up: 0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_send_result_debug() {
        let result = SendResult {
            success: true,
            features_sent: 2,
            solvers_sent: 1,
            cleaned_up: 0,
        };
        assert!(result.success);
        assert_eq!(result.features_sent, 2);
    }
}
