use serde::Serialize;

use crate::error::AppError;
use crate::telemetry::{db, sender};

/// テレメトリ送信結果（フロントエンド向け）
#[derive(Debug, Serialize)]
pub struct TelemetrySendResult {
    pub success: bool,
    pub features_sent: usize,
    pub solvers_sent: usize,
}

/// テレメトリを送信（ログイン成功後に呼び出し）
///
/// フロントエンドから invoke("cmd_send_telemetry", { userId, accessToken, supabaseUrl, supabaseAnonKey })
#[tauri::command]
pub async fn cmd_send_telemetry(
    user_id: String,
    access_token: String,
    supabase_url: String,
    supabase_anon_key: String,
) -> Result<TelemetrySendResult, AppError> {
    let result = sender::send_telemetry(
        &user_id,
        &access_token,
        &supabase_url,
        &supabase_anon_key,
    )
    .await
    .map_err(AppError::from)?;

    Ok(TelemetrySendResult {
        success: result.success,
        features_sent: result.features_sent,
        solvers_sent: result.solvers_sent,
    })
}

/// 機能利用イベントを記録（アプリ内で機能使用時に呼び出し）
///
/// フロントエンドから invoke("cmd_record_feature_event", { featureId, durationS })
#[tauri::command]
pub fn cmd_record_feature_event(
    feature_id: String,
    duration_s: i64,
) -> Result<(), AppError> {
    db::record_feature_event(&feature_id, duration_s).map_err(AppError::from)
}

/// ソルバー実行イベントを記録
///
/// フロントエンドから invoke("cmd_record_solver_event", { ... })
#[tauri::command]
pub fn cmd_record_solver_event(
    solver_name: String,
    solver_version: String,
    duration_s: i64,
    mesh_cells: i64,
    status: String,
) -> Result<(), AppError> {
    db::record_solver_event(&solver_name, &solver_version, duration_s, mesh_cells, &status)
        .map_err(AppError::from)
}

/// テレメトリのオプトアウト状態を取得
///
/// フロントエンドから invoke("cmd_get_telemetry_opt_out")
#[tauri::command]
pub fn cmd_get_telemetry_opt_out() -> Result<bool, AppError> {
    db::is_opted_out().map_err(AppError::from)
}

/// テレメトリのオプトアウト設定を変更
///
/// フロントエンドから invoke("cmd_set_telemetry_opt_out", { optedOut })
#[tauri::command]
pub fn cmd_set_telemetry_opt_out(opted_out: bool) -> Result<(), AppError> {
    db::set_opted_out(opted_out).map_err(AppError::from)
}

/// ダミーデータ挿入（Phase 0 テスト用、デバッグビルドのみ）
///
/// フロントエンドから invoke("cmd_insert_dummy_telemetry")
#[cfg(debug_assertions)]
#[tauri::command]
pub fn cmd_insert_dummy_telemetry() -> Result<String, AppError> {
    db::insert_dummy_data().map_err(AppError::from)?;
    Ok("Dummy telemetry data inserted".to_string())
}

/// ダミーデータ挿入（リリースビルド用スタブ）
#[cfg(not(debug_assertions))]
#[tauri::command]
pub fn cmd_insert_dummy_telemetry() -> Result<String, AppError> {
    Err(AppError {
        code: "telemetry.debugOnly".to_string(),
        params: None,
    })
}
