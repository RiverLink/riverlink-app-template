-- =============================================================
-- テレメトリペイロード格納テーブル
-- デスクトップアプリからログイン時に送信される利用統計データ
-- =============================================================

CREATE TABLE IF NOT EXISTS telemetry_payloads (
    id              UUID DEFAULT gen_random_uuid() PRIMARY KEY,
    user_id         UUID NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    payload_version INTEGER NOT NULL DEFAULT 1,
    app_version     TEXT NOT NULL,
    os_name         TEXT NOT NULL,
    os_version      TEXT NOT NULL,

    -- ログイン日時（クライアント側のタイムスタンプ）
    logged_in_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    -- 機能利用サマリー: [{ "feature_id": "gis_edit", "count": 12, "total_duration_s": 1800 }]
    feature_summary JSONB NOT NULL DEFAULT '[]'::jsonb,

    -- ソルバー利用サマリー: [{ "solver_name": "nays2dh", "solver_version": "3.2.1", "count": 5, "total_duration_s": 3600, "avg_mesh_cells": 500000 }]
    solver_summary  JSONB NOT NULL DEFAULT '[]'::jsonb,

    -- サーバー側受信タイムスタンプ
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- インデックス
CREATE INDEX idx_telemetry_user_id ON telemetry_payloads(user_id);
CREATE INDEX idx_telemetry_created_at ON telemetry_payloads(created_at DESC);

-- =============================================================
-- Row Level Security (RLS)
-- =============================================================
ALTER TABLE telemetry_payloads ENABLE ROW LEVEL SECURITY;

-- 認証済みユーザーが自分のデータを送信（INSERT）可能
CREATE POLICY "Users can insert own telemetry"
    ON telemetry_payloads FOR INSERT
    TO authenticated
    WITH CHECK (auth.uid() = user_id);

-- 認証済みユーザーが自分のデータを参照（SELECT）可能（デバッグ用）
CREATE POLICY "Users can read own telemetry"
    ON telemetry_payloads FOR SELECT
    TO authenticated
    USING (auth.uid() = user_id);

-- =============================================================
-- 集計ビュー
-- =============================================================

-- ユーザー別サマリー（最終ログイン・OS・アプリバージョン）
CREATE OR REPLACE VIEW v_user_summary AS
SELECT
    user_id,
    MAX(logged_in_at) AS last_login,
    (ARRAY_AGG(os_name ORDER BY logged_in_at DESC))[1] AS latest_os,
    (ARRAY_AGG(os_version ORDER BY logged_in_at DESC))[1] AS latest_os_version,
    (ARRAY_AGG(app_version ORDER BY logged_in_at DESC))[1] AS latest_app_version,
    COUNT(*) AS total_logins
FROM telemetry_payloads
GROUP BY user_id;

-- バージョン別ユーザー分布
CREATE OR REPLACE VIEW v_version_distribution AS
SELECT
    app_version,
    COUNT(DISTINCT user_id) AS unique_users,
    COUNT(*) AS total_logins
FROM telemetry_payloads
GROUP BY app_version
ORDER BY app_version DESC;

-- 月次アクティブユーザー（MAU）
CREATE OR REPLACE VIEW v_monthly_active_users AS
SELECT
    DATE_TRUNC('month', logged_in_at) AS month,
    COUNT(DISTINCT user_id) AS active_users,
    COUNT(*) AS total_logins
FROM telemetry_payloads
GROUP BY DATE_TRUNC('month', logged_in_at)
ORDER BY month DESC;
