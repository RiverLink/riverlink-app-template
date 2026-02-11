use std::fs;
use std::path::PathBuf;

use crate::error::LicenseError;
use crate::license::crypto::{decrypt_data, derive_encryption_key, encrypt_data};
use crate::license::fingerprint::generate_fingerprint;
use crate::license::ticket::SignedTicket;

/// ライセンスファイル名
const LICENSE_FILE_NAME: &str = "license.enc";

/// 最終検証時刻ファイル名
const LAST_VERIFIED_FILE_NAME: &str = "last_verified.dat";

/// アプリデータディレクトリのパスを取得
/// Tauri の app_data_dir を使用する代わりに、ポータブルなパスを使用
/// (Tauri の AppHandle が利用できない場合のフォールバック)
fn get_license_dir() -> Result<PathBuf, LicenseError> {
    let dir = directories::ProjectDirs::from("com", "example", "MyApp")
        .ok_or_else(|| {
            LicenseError::IoError(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Could not determine app data directory",
            ))
        })?;

    let data_dir = dir.data_local_dir().to_path_buf();
    if !data_dir.exists() {
        fs::create_dir_all(&data_dir)?;
    }

    Ok(data_dir)
}

/// ライセンスファイルのパスを取得
fn get_license_path() -> Result<PathBuf, LicenseError> {
    Ok(get_license_dir()?.join(LICENSE_FILE_NAME))
}

/// 最終検証時刻ファイルのパスを取得
fn get_last_verified_path() -> Result<PathBuf, LicenseError> {
    Ok(get_license_dir()?.join(LAST_VERIFIED_FILE_NAME))
}

/// 署名付きチケットを暗号化してファイルに保存
#[allow(dead_code)]
pub fn save_ticket(signed_ticket: &SignedTicket) -> Result<(), LicenseError> {
    let fingerprint = generate_fingerprint();
    let key = derive_encryption_key(&fingerprint);

    let plaintext = serde_json::to_vec(signed_ticket)
        .map_err(|e| LicenseError::SerializationError(e.to_string()))?;

    let encrypted = encrypt_data(&plaintext, &key)?;

    let path = get_license_path()?;
    fs::write(&path, &encrypted)?;

    // 保存時に最終検証時刻も更新
    update_last_verified()?;

    Ok(())
}

/// 暗号化されたライセンスファイルを読み込み、復号して返す
pub fn load_ticket() -> Result<SignedTicket, LicenseError> {
    let path = get_license_path()?;

    if !path.exists() {
        return Err(LicenseError::NotFound);
    }

    let encrypted = fs::read(&path)?;

    let fingerprint = generate_fingerprint();
    let key = derive_encryption_key(&fingerprint);

    let plaintext = decrypt_data(&encrypted, &key)?;

    let signed_ticket: SignedTicket = serde_json::from_slice(&plaintext)
        .map_err(|e| LicenseError::ParseError(e.to_string()))?;

    Ok(signed_ticket)
}

/// ライセンスファイルを削除
pub fn delete_ticket() -> Result<(), LicenseError> {
    let path = get_license_path()?;
    if path.exists() {
        fs::remove_file(&path)?;
    }

    // 最終検証時刻も削除
    let last_verified_path = get_last_verified_path()?;
    if last_verified_path.exists() {
        fs::remove_file(&last_verified_path)?;
    }

    Ok(())
}

/// ライセンスファイルが存在するか確認
pub fn ticket_exists() -> bool {
    get_license_path().map(|p| p.exists()).unwrap_or(false)
}

/// 最終検証時刻を更新（現在時刻を保存）
pub fn update_last_verified() -> Result<(), LicenseError> {
    let now = chrono::Utc::now().timestamp();
    let path = get_last_verified_path()?;

    let fingerprint = generate_fingerprint();
    let key = derive_encryption_key(&fingerprint);

    let plaintext = now.to_le_bytes();
    let encrypted = encrypt_data(&plaintext, &key)?;

    fs::write(&path, &encrypted)?;
    Ok(())
}

/// 最終検証時刻を読み込み
pub fn load_last_verified() -> Result<i64, LicenseError> {
    let path = get_last_verified_path()?;

    if !path.exists() {
        return Ok(0); // 検証履歴なし → 巻き戻しチェックをスキップ
    }

    let encrypted = fs::read(&path)?;

    let fingerprint = generate_fingerprint();
    let key = derive_encryption_key(&fingerprint);

    let plaintext = decrypt_data(&encrypted, &key)?;

    if plaintext.len() != 8 {
        return Err(LicenseError::ParseError(
            "Invalid last_verified data".to_string(),
        ));
    }

    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&plaintext);
    Ok(i64::from_le_bytes(bytes))
}
