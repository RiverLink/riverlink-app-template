use sha2::{Digest, Sha256};

/// マシンフィンガープリントを生成
/// hostname + OS + ユーザー名 のハッシュ値を使用
///
/// Phase 0 では簡易実装。将来的には:
/// - Windows: SMBIOS UUID, HDD serial 等のハードウェアID
/// - macOS: IOPlatformSerialNumber
/// - Linux: /etc/machine-id
pub fn generate_fingerprint() -> String {
    let hostname = whoami::fallible::hostname().unwrap_or_else(|_| "unknown-host".to_string());
    let username = whoami::username();
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;

    // 各要素をハッシュ化してフィンガープリントを生成
    let mut hasher = Sha256::new();
    hasher.update(b"my-app-fingerprint-v1:");
    hasher.update(hostname.as_bytes());
    hasher.update(b":");
    hasher.update(username.as_bytes());
    hasher.update(b":");
    hasher.update(os.as_bytes());
    hasher.update(b":");
    hasher.update(arch.as_bytes());

    let hash = hasher.finalize();
    hex::encode(hash)
}

/// hex エンコーディング (依存クレートを追加しないためのヘルパー)
mod hex {
    pub fn encode(bytes: impl AsRef<[u8]>) -> String {
        bytes
            .as_ref()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fingerprint_is_deterministic() {
        let fp1 = generate_fingerprint();
        let fp2 = generate_fingerprint();
        assert_eq!(fp1, fp2);
    }

    #[test]
    fn test_fingerprint_is_hex_string() {
        let fp = generate_fingerprint();
        // SHA-256 = 64 hex characters
        assert_eq!(fp.len(), 64);
        assert!(fp.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
