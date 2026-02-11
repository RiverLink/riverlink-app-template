use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use ed25519_dalek::{Signature, SigningKey, Verifier, VerifyingKey};
#[cfg(debug_assertions)]
use ed25519_dalek::Signer;
use hkdf::Hkdf;
use rand::rngs::OsRng;
use sha2::Sha256;

use crate::error::LicenseError;
use crate::license::ticket::{LicenseTicket, SignedTicket};

// =============================================================================
// Ed25519 鍵管理
// =============================================================================

/// 開発・ステージング用の Ed25519 鍵ペア（シード値）
/// 本番環境では秘密鍵はサーバーサイドのみに保持し、
/// アプリには公開鍵のみを埋め込む
///
/// このシードは開発専用。本番リリース前に必ず置き換える。
/// IMPORTANT: Replace this seed before production release!
const DEV_SIGNING_KEY_SEED: [u8; 32] = [
    0x4d, 0x79, 0x41, 0x70, 0x70, 0x54, 0x65, 0x6d, // "MyAppTem"
    0x70, 0x6c, 0x61, 0x74, 0x65, 0x44, 0x65, 0x76, // "plateDev"
    0x4b, 0x65, 0x79, 0x53, 0x65, 0x65, 0x64, 0x56, // "KeySeedV"
    0x31, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // "1\0\0\0\0\0\0\0"
];

/// 開発用の署名鍵を取得（デバッグビルドのみ）
/// 本番ビルドではこの関数は存在しない
#[cfg(debug_assertions)]
pub fn get_dev_signing_key() -> SigningKey {
    SigningKey::from_bytes(&DEV_SIGNING_KEY_SEED)
}

/// 署名検証用の公開鍵を取得
/// 開発ビルド: シード値から導出
/// 本番ビルド: ハードコードされた公開鍵を使用（将来実装）
pub fn get_verifying_key() -> VerifyingKey {
    let signing_key = SigningKey::from_bytes(&DEV_SIGNING_KEY_SEED);
    signing_key.verifying_key()
}

/// ライセンスチケットに Ed25519 署名を付与
#[cfg(debug_assertions)]
pub fn sign_ticket(ticket: &LicenseTicket) -> Result<SignedTicket, LicenseError> {
    let ticket_json = serde_json::to_string(ticket)
        .map_err(|e| LicenseError::SerializationError(e.to_string()))?;

    let signing_key = get_dev_signing_key();
    let signature = signing_key.sign(ticket_json.as_bytes());
    let signature_b64 = BASE64.encode(signature.to_bytes());

    Ok(SignedTicket {
        ticket_json,
        signature: signature_b64,
    })
}

/// 署名付きチケットの Ed25519 署名を検証
pub fn verify_signature(signed_ticket: &SignedTicket) -> Result<LicenseTicket, LicenseError> {
    let verifying_key = get_verifying_key();

    let sig_bytes = BASE64
        .decode(&signed_ticket.signature)
        .map_err(|_| LicenseError::InvalidSignature)?;

    let signature = Signature::from_slice(&sig_bytes)
        .map_err(|_| LicenseError::InvalidSignature)?;

    verifying_key
        .verify(signed_ticket.ticket_json.as_bytes(), &signature)
        .map_err(|_| LicenseError::InvalidSignature)?;

    let ticket: LicenseTicket = serde_json::from_str(&signed_ticket.ticket_json)
        .map_err(|e| LicenseError::ParseError(e.to_string()))?;

    Ok(ticket)
}

// =============================================================================
// AES-256-GCM 暗号化
// =============================================================================

/// AES-256-GCM の Nonce サイズ (96 bit = 12 bytes)
const AES_NONCE_SIZE: usize = 12;

/// AES-256-GCM 暗号化鍵の情報文字列
const HKDF_INFO: &[u8] = b"my-app-license-encryption-v1";

/// マシンフィンガープリントから AES-256-GCM 暗号化鍵を導出
/// HKDF-SHA256 を使用
pub fn derive_encryption_key(machine_fingerprint: &str) -> [u8; 32] {
    // IKM: マシンフィンガープリント
    let ikm = machine_fingerprint.as_bytes();
    // Salt: アプリ固有の値
    let salt = b"my-app-license-salt-v1";

    let hkdf = Hkdf::<Sha256>::new(Some(salt), ikm);
    let mut key = [0u8; 32];
    hkdf.expand(HKDF_INFO, &mut key)
        .expect("HKDF expand should not fail with valid length");
    key
}

/// データを AES-256-GCM で暗号化
/// 戻り値: nonce (12 bytes) || ciphertext
pub fn encrypt_data(plaintext: &[u8], encryption_key: &[u8; 32]) -> Result<Vec<u8>, LicenseError> {
    let cipher = Aes256Gcm::new_from_slice(encryption_key)
        .map_err(|e| LicenseError::KeyError(e.to_string()))?;

    // ランダムな Nonce を生成
    let mut nonce_bytes = [0u8; AES_NONCE_SIZE];
    rand::Rng::fill(&mut OsRng, &mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext)
        .map_err(|e| LicenseError::DecryptionError(format!("Encryption failed: {}", e)))?;

    // nonce || ciphertext を結合して返す
    let mut result = Vec::with_capacity(AES_NONCE_SIZE + ciphertext.len());
    result.extend_from_slice(&nonce_bytes);
    result.extend_from_slice(&ciphertext);

    Ok(result)
}

/// AES-256-GCM で暗号化されたデータを復号
/// 入力: nonce (12 bytes) || ciphertext
pub fn decrypt_data(encrypted: &[u8], encryption_key: &[u8; 32]) -> Result<Vec<u8>, LicenseError> {
    if encrypted.len() < AES_NONCE_SIZE {
        return Err(LicenseError::DecryptionError(
            "Encrypted data too short".to_string(),
        ));
    }

    let (nonce_bytes, ciphertext) = encrypted.split_at(AES_NONCE_SIZE);
    let nonce = Nonce::from_slice(nonce_bytes);

    let cipher = Aes256Gcm::new_from_slice(encryption_key)
        .map_err(|e| LicenseError::KeyError(e.to_string()))?;

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| LicenseError::DecryptionError(format!("Decryption failed: {}", e)))?;

    Ok(plaintext)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let key = derive_encryption_key("test-fingerprint");
        let plaintext = b"Hello, My App!";

        let encrypted = encrypt_data(plaintext, &key).unwrap();
        let decrypted = decrypt_data(&encrypted, &key).unwrap();

        assert_eq!(plaintext.to_vec(), decrypted);
    }

    #[test]
    fn test_wrong_key_fails_decryption() {
        let key1 = derive_encryption_key("fingerprint-1");
        let key2 = derive_encryption_key("fingerprint-2");
        let plaintext = b"Secret data";

        let encrypted = encrypt_data(plaintext, &key1).unwrap();
        let result = decrypt_data(&encrypted, &key2);

        assert!(result.is_err());
    }

    #[test]
    fn test_sign_and_verify() {
        let ticket = LicenseTicket {
            user_id: "test-user-id".to_string(),
            email: "test@example.com".to_string(),
            plan: "professional".to_string(),
            features: vec!["gis_edit".to_string(), "solver_local".to_string()],
            max_mesh_size: 1_000_000,
            machine_fingerprint: "test-fp".to_string(),
            issued_at: 1700000000,
            expires_at: 1702592000,
        };

        let signed = sign_ticket(&ticket).unwrap();
        let verified = verify_signature(&signed).unwrap();

        assert_eq!(verified.user_id, ticket.user_id);
        assert_eq!(verified.plan, ticket.plan);
    }

    #[test]
    fn test_tampered_signature_fails() {
        let ticket = LicenseTicket {
            user_id: "test-user-id".to_string(),
            email: "test@example.com".to_string(),
            plan: "professional".to_string(),
            features: vec![],
            max_mesh_size: 100_000,
            machine_fingerprint: "test-fp".to_string(),
            issued_at: 1700000000,
            expires_at: 1702592000,
        };

        let mut signed = sign_ticket(&ticket).unwrap();
        // チケット内容を改ざん
        signed.ticket_json = signed.ticket_json.replace("professional", "enterprise");

        let result = verify_signature(&signed);
        assert!(result.is_err());
    }
}
