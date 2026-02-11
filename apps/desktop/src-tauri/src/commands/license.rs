use crate::error::AppError;
use crate::license::storage;
use crate::license::ticket::LicenseInfo;
use crate::license::verify::verify_license;

/// ライセンスの検証結果を取得
///
/// フロントエンドから invoke("verify_license") で呼び出し
/// 保存済みチケットの署名・有効期限・マシンフィンガープリントを検証
#[tauri::command]
pub fn cmd_verify_license() -> Result<LicenseInfo, AppError> {
    let result = verify_license();
    Ok(result.info)
}

/// ライセンスの存在確認（軽量チェック）
///
/// フロントエンドから invoke("check_license_exists") で呼び出し
#[tauri::command]
pub fn cmd_check_license_exists() -> bool {
    storage::ticket_exists()
}

/// ライセンスの削除（ログアウト時に使用）
///
/// フロントエンドから invoke("clear_license") で呼び出し
#[tauri::command]
pub fn cmd_clear_license() -> Result<(), AppError> {
    storage::delete_ticket().map_err(AppError::from)
}

/// ログイン成功後にライセンスチケットを発行・保存
///
/// Phase 0 開発用: フロントエンドのJWT情報からローカルでチケットを発行
/// 本番環境ではサーバーAPIから署名済みチケットを受け取る
///
/// フロントエンドから invoke("issue_license_ticket", { userId, email, plan, features, maxMeshSize }) で呼び出し
#[cfg(debug_assertions)]
#[tauri::command]
pub fn cmd_issue_license_ticket(
    user_id: String,
    email: String,
    plan: Option<String>,
    features: Option<Vec<String>>,
    max_mesh_size: Option<u64>,
) -> Result<LicenseInfo, AppError> {
    use crate::license::crypto::sign_ticket;
    use crate::license::fingerprint::generate_fingerprint;
    use crate::license::ticket::{LicenseTicket, LICENSE_VALIDITY_DAYS};
    use chrono::Utc;

    let now = Utc::now().timestamp();
    let expires_at = now + (LICENSE_VALIDITY_DAYS * 86400);

    // デフォルト値
    let plan = plan.unwrap_or_else(|| "free".to_string());
    let features = features.unwrap_or_else(|| vec!["basic".to_string()]);
    let max_mesh_size = max_mesh_size.unwrap_or(100_000);

    let fingerprint = generate_fingerprint();

    let ticket = LicenseTicket {
        user_id,
        email,
        plan,
        features,
        max_mesh_size,
        machine_fingerprint: fingerprint,
        issued_at: now,
        expires_at,
    };

    // 署名
    let signed_ticket = sign_ticket(&ticket).map_err(AppError::from)?;

    // 暗号化して保存
    storage::save_ticket(&signed_ticket).map_err(AppError::from)?;

    // 保存したチケットを検証して結果を返す
    let result = verify_license();
    Ok(result.info)
}

/// ライセンスチケットを発行・保存（リリースビルド用スタブ）
///
/// 本番環境ではサーバーAPIから受け取った署名済みチケットを保存する
#[cfg(not(debug_assertions))]
#[tauri::command]
pub fn cmd_issue_license_ticket(
    _user_id: String,
    _email: String,
    _plan: Option<String>,
    _features: Option<Vec<String>>,
    _max_mesh_size: Option<u64>,
) -> Result<LicenseInfo, AppError> {
    // リリースビルドではサーバーAPI経由でチケットを取得する（Phase 1で実装）
    Err(AppError {
        code: "license.serverRequired".to_string(),
        params: None,
    })
}
