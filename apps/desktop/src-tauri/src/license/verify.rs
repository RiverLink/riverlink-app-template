use chrono::Utc;

use crate::error::LicenseError;
use crate::license::crypto::verify_signature;
use crate::license::fingerprint::generate_fingerprint;
use crate::license::storage::{load_last_verified, load_ticket, update_last_verified};
use crate::license::ticket::{
    LicenseInfo, LicenseStatus, GRACE_PERIOD_DAYS, WARNING_THRESHOLD_DAYS,
};

/// ライセンスの検証結果
pub struct VerificationResult {
    pub info: LicenseInfo,
}

/// ライセンスチケットをフルに検証する
///
/// 検証手順:
/// 1. ライセンスファイルの読み込みと復号
/// 2. Ed25519 署名の検証
/// 3. マシンフィンガープリントの一致確認
/// 4. 時計巻き戻しの検知
/// 5. 有効期限の確認とステータス判定
pub fn verify_license() -> VerificationResult {
    match verify_license_inner() {
        Ok(info) => VerificationResult { info },
        Err(err) => {
            let status = match &err {
                LicenseError::NotFound => LicenseStatus::NotFound,
                LicenseError::InvalidSignature => LicenseStatus::Invalid,
                LicenseError::FingerprintMismatch => LicenseStatus::Invalid,
                LicenseError::ClockRollback => LicenseStatus::Invalid,
                _ => LicenseStatus::Invalid,
            };

            VerificationResult {
                info: LicenseInfo {
                    status,
                    plan: None,
                    features: None,
                    max_mesh_size: None,
                    email: None,
                    expires_at: None,
                    days_remaining: None,
                },
            }
        }
    }
}

/// 内部検証ロジック（エラーを返す）
fn verify_license_inner() -> Result<LicenseInfo, LicenseError> {
    // 1. ライセンスファイルの読み込みと復号
    let signed_ticket = load_ticket()?;

    // 2. Ed25519 署名の検証
    let ticket = verify_signature(&signed_ticket)?;

    // 3. マシンフィンガープリントの一致確認
    let current_fingerprint = generate_fingerprint();
    if ticket.machine_fingerprint != current_fingerprint {
        return Err(LicenseError::FingerprintMismatch);
    }

    // 4. 時計巻き戻しの検知
    let now = Utc::now().timestamp();
    let last_verified = load_last_verified()?;
    if last_verified > 0 && now < last_verified - 300 {
        // 5分以上の巻き戻しは不正とみなす
        return Err(LicenseError::ClockRollback);
    }

    // 5. 有効期限の確認とステータス判定
    let expires_at = ticket.expires_at;
    let seconds_remaining = expires_at - now;
    let days_remaining = seconds_remaining / 86400; // 1日 = 86400秒

    let status = if seconds_remaining > 0 {
        if days_remaining <= WARNING_THRESHOLD_DAYS {
            LicenseStatus::ValidWithWarning {
                days_remaining: days_remaining as u32,
            }
        } else {
            LicenseStatus::Valid
        }
    } else {
        // 期限切れ
        let days_overdue = (-seconds_remaining) / 86400;
        if days_overdue <= GRACE_PERIOD_DAYS {
            let grace_remaining = GRACE_PERIOD_DAYS - days_overdue;
            LicenseStatus::GracePeriod {
                days_remaining: grace_remaining as u32,
            }
        } else {
            LicenseStatus::Expired
        }
    };

    // 最終検証時刻を更新
    let _ = update_last_verified();

    // 有効期限を ISO 8601 形式で返す
    let expires_at_str = chrono::DateTime::from_timestamp(expires_at, 0)
        .map(|dt| dt.to_rfc3339())
        .unwrap_or_default();

    Ok(LicenseInfo {
        status,
        plan: Some(ticket.plan),
        features: Some(ticket.features),
        max_mesh_size: Some(ticket.max_mesh_size),
        email: Some(ticket.email),
        expires_at: Some(expires_at_str),
        days_remaining: Some(days_remaining),
    })
}
