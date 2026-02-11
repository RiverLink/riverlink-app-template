use serde::{Deserialize, Serialize};

/// ライセンスチケット本体
/// オンライン認証時にサーバーが発行し、Ed25519で署名される
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseTicket {
    /// ユーザーID (Supabase Auth の sub)
    pub user_id: String,
    /// メールアドレス
    pub email: String,
    /// プラン名 (例: "free", "professional", "enterprise")
    pub plan: String,
    /// 有効な機能一覧
    pub features: Vec<String>,
    /// 最大メッシュサイズ
    pub max_mesh_size: u64,
    /// マシンフィンガープリント (このマシンでのみ有効)
    pub machine_fingerprint: String,
    /// 発行日時 (Unix timestamp, UTC)
    pub issued_at: i64,
    /// 有効期限 (Unix timestamp, UTC) — 発行から30日後
    pub expires_at: i64,
}

/// 署名付きチケット（暗号化前のフォーマット）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedTicket {
    /// LicenseTicket の JSON 文字列
    pub ticket_json: String,
    /// Ed25519 署名 (Base64エンコード)
    pub signature: String,
}

/// ライセンスの検証結果ステータス
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
pub enum LicenseStatus {
    /// 有効（残り8日以上）
    Valid,
    /// 有効だが期限間近（残り7日以内）
    ValidWithWarning { days_remaining: u32 },
    /// 期限切れだが猶予期間内（期限後7日以内）
    GracePeriod { days_remaining: u32 },
    /// 完全に期限切れ
    Expired,
    /// 署名不正・改ざん検知
    Invalid,
    /// ライセンス未取得
    NotFound,
}

/// フロントエンドに返すライセンス情報
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseInfo {
    /// ライセンスステータス
    pub status: LicenseStatus,
    /// プラン名 (ライセンスがある場合)
    pub plan: Option<String>,
    /// 有効な機能一覧 (ライセンスがある場合)
    pub features: Option<Vec<String>>,
    /// 最大メッシュサイズ (ライセンスがある場合)
    pub max_mesh_size: Option<u64>,
    /// ユーザーメールアドレス (ライセンスがある場合)
    pub email: Option<String>,
    /// 有効期限 (ISO 8601 文字列)
    pub expires_at: Option<String>,
    /// 残り日数 (計算値)
    pub days_remaining: Option<i64>,
}

impl LicenseInfo {
    /// ライセンス未取得の状態
    #[allow(dead_code)]
    pub fn not_found() -> Self {
        Self {
            status: LicenseStatus::NotFound,
            plan: None,
            features: None,
            max_mesh_size: None,
            email: None,
            expires_at: None,
            days_remaining: None,
        }
    }
}

/// ライセンスチケットのデフォルト有効期間（30日）
#[allow(dead_code)]
pub const LICENSE_VALIDITY_DAYS: i64 = 30;

/// 期限切れ後の猶予期間（7日）
pub const GRACE_PERIOD_DAYS: i64 = 7;

/// 期限切れ警告表示開始日数（残り7日以内）
pub const WARNING_THRESHOLD_DAYS: i64 = 7;
