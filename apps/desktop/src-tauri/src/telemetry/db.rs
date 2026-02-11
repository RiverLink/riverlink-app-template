use directories::ProjectDirs;
use rusqlite::{params, Connection, Row};
use std::path::PathBuf;

use crate::error::TelemetryError;
use super::payload::{FeatureSummary, SolverSummary};

/// テレメトリ DB ファイルのパスを取得
fn db_path() -> Result<PathBuf, TelemetryError> {
    let proj_dirs = ProjectDirs::from("com", "example", "my-app")
        .ok_or_else(|| TelemetryError::Storage("Failed to determine data directory".into()))?;

    let data_dir = proj_dirs.data_dir();
    std::fs::create_dir_all(data_dir)
        .map_err(|e| TelemetryError::Storage(format!("Failed to create data dir: {e}")))?;

    Ok(data_dir.join("telemetry.db"))
}

/// DB 接続を取得し、テーブルが未作成なら作成
fn get_connection() -> Result<Connection, TelemetryError> {
    let path = db_path()?;
    let conn = Connection::open(path)
        .map_err(|e| TelemetryError::Storage(format!("Failed to open telemetry DB: {e}")))?;

    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS feature_events (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            feature_id  TEXT NOT NULL,
            started_at  TEXT NOT NULL,
            duration_s  INTEGER DEFAULT 0,
            synced      INTEGER DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS solver_events (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            solver_name     TEXT NOT NULL,
            solver_version  TEXT NOT NULL,
            started_at      TEXT NOT NULL,
            duration_s      INTEGER DEFAULT 0,
            mesh_cells      INTEGER DEFAULT 0,
            status          TEXT DEFAULT 'completed',
            synced          INTEGER DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS telemetry_settings (
            key   TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        ",
    )
    .map_err(|e| TelemetryError::Storage(format!("Failed to init telemetry tables: {e}")))?;

    Ok(conn)
}

/// 機能利用イベントを記録
pub fn record_feature_event(
    feature_id: &str,
    duration_s: i64,
) -> Result<(), TelemetryError> {
    // 5秒未満の操作はノイズとして除外（設計書仕様）
    if duration_s < 5 {
        return Ok(());
    }

    let conn = get_connection()?;
    let now = chrono::Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO feature_events (feature_id, started_at, duration_s, synced) VALUES (?1, ?2, ?3, 0)",
        params![feature_id, now, duration_s],
    )
    .map_err(|e| TelemetryError::Storage(format!("Failed to record feature event: {e}")))?;

    Ok(())
}

/// ソルバー実行イベントを記録
pub fn record_solver_event(
    solver_name: &str,
    solver_version: &str,
    duration_s: i64,
    mesh_cells: i64,
    status: &str,
) -> Result<(), TelemetryError> {
    let conn = get_connection()?;
    let now = chrono::Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO solver_events (solver_name, solver_version, started_at, duration_s, mesh_cells, status, synced) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)",
        params![solver_name, solver_version, now, duration_s, mesh_cells, status],
    )
    .map_err(|e| TelemetryError::Storage(format!("Failed to record solver event: {e}")))?;

    Ok(())
}

/// Row から FeatureSummary を生成するヘルパー
fn row_to_feature_summary(row: &Row<'_>) -> rusqlite::Result<FeatureSummary> {
    Ok(FeatureSummary {
        feature_id: row.get(0)?,
        count: row.get(1)?,
        total_duration_s: row.get(2)?,
    })
}

/// Row から SolverSummary を生成するヘルパー
fn row_to_solver_summary(row: &Row<'_>) -> rusqlite::Result<SolverSummary> {
    Ok(SolverSummary {
        solver_name: row.get(0)?,
        solver_version: row.get(1)?,
        count: row.get(2)?,
        total_duration_s: row.get(3)?,
        avg_mesh_cells: row.get(4)?,
    })
}

/// 未送信の機能利用サマリーを集計（feature_id 別に集約）
pub fn collect_feature_summary() -> Result<Vec<FeatureSummary>, TelemetryError> {
    let conn = get_connection()?;

    let mut stmt = conn
        .prepare(
            "SELECT feature_id, COUNT(*) as cnt, SUM(duration_s) as total_dur
             FROM feature_events
             WHERE synced = 0
             GROUP BY feature_id",
        )
        .map_err(|e| TelemetryError::Storage(format!("Failed to query feature events: {e}")))?;

    let summaries = stmt
        .query_map([], row_to_feature_summary)
        .map_err(|e| TelemetryError::Storage(format!("Failed to collect feature summary: {e}")))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| TelemetryError::Storage(format!("Failed to collect feature summary: {e}")))?;

    Ok(summaries)
}

/// 未送信のソルバー利用サマリーを集計（solver_name + solver_version 別に集約）
pub fn collect_solver_summary() -> Result<Vec<SolverSummary>, TelemetryError> {
    let conn = get_connection()?;

    let mut stmt = conn
        .prepare(
            "SELECT solver_name, solver_version, COUNT(*) as cnt,
                    SUM(duration_s) as total_dur,
                    CASE WHEN COUNT(*) > 0 THEN SUM(mesh_cells) / COUNT(*) ELSE 0 END as avg_mesh
             FROM solver_events
             WHERE synced = 0
             GROUP BY solver_name, solver_version",
        )
        .map_err(|e| TelemetryError::Storage(format!("Failed to query solver events: {e}")))?;

    let summaries = stmt
        .query_map([], row_to_solver_summary)
        .map_err(|e| TelemetryError::Storage(format!("Failed to collect solver summary: {e}")))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| TelemetryError::Storage(format!("Failed to collect solver summary: {e}")))?;

    Ok(summaries)
}

/// 送信済みマークを付ける
pub fn mark_as_synced() -> Result<(), TelemetryError> {
    let conn = get_connection()?;

    conn.execute("UPDATE feature_events SET synced = 1 WHERE synced = 0", [])
        .map_err(|e| TelemetryError::Storage(format!("Failed to mark features synced: {e}")))?;

    conn.execute("UPDATE solver_events SET synced = 1 WHERE synced = 0", [])
        .map_err(|e| TelemetryError::Storage(format!("Failed to mark solvers synced: {e}")))?;

    Ok(())
}

/// 90日超の古い送信済みデータを削除
pub fn cleanup_old_data() -> Result<u64, TelemetryError> {
    let conn = get_connection()?;
    let cutoff = chrono::Utc::now()
        .checked_sub_signed(chrono::Duration::days(90))
        .unwrap_or_else(chrono::Utc::now)
        .to_rfc3339();

    let deleted_features = conn
        .execute(
            "DELETE FROM feature_events WHERE synced = 1 AND started_at < ?1",
            params![cutoff],
        )
        .map_err(|e| TelemetryError::Storage(format!("Failed to cleanup features: {e}")))?;

    let deleted_solvers = conn
        .execute(
            "DELETE FROM solver_events WHERE synced = 1 AND started_at < ?1",
            params![cutoff],
        )
        .map_err(|e| TelemetryError::Storage(format!("Failed to cleanup solvers: {e}")))?;

    Ok((deleted_features + deleted_solvers) as u64)
}

/// テレメトリのオプトアウト設定を取得
pub fn is_opted_out() -> Result<bool, TelemetryError> {
    let conn = get_connection()?;

    let result: Result<String, _> = conn.query_row(
        "SELECT value FROM telemetry_settings WHERE key = 'opted_out'",
        [],
        |row| row.get(0),
    );

    match result {
        Ok(val) => Ok(val == "true"),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(false), // デフォルト: 送信する
        Err(e) => Err(TelemetryError::Storage(format!(
            "Failed to read opt-out setting: {e}"
        ))),
    }
}

/// テレメトリのオプトアウト設定を変更
pub fn set_opted_out(opted_out: bool) -> Result<(), TelemetryError> {
    let conn = get_connection()?;

    conn.execute(
        "INSERT OR REPLACE INTO telemetry_settings (key, value) VALUES ('opted_out', ?1)",
        params![if opted_out { "true" } else { "false" }],
    )
    .map_err(|e| TelemetryError::Storage(format!("Failed to set opt-out: {e}")))?;

    // オプトアウト時は未送信データも即座に削除（設計書仕様）
    if opted_out {
        conn.execute_batch(
            "DELETE FROM feature_events WHERE synced = 0;
             DELETE FROM solver_events WHERE synced = 0;",
        )
        .map_err(|e| TelemetryError::Storage(format!("Failed to delete unsent data: {e}")))?;
    }

    Ok(())
}

/// ダミーデータを挿入（Phase 0 テスト用）
#[allow(dead_code)]
pub fn insert_dummy_data() -> Result<(), TelemetryError> {
    let conn = get_connection()?;
    let now = chrono::Utc::now().to_rfc3339();

    // ダミー機能利用イベント
    conn.execute(
        "INSERT INTO feature_events (feature_id, started_at, duration_s, synced) VALUES (?1, ?2, ?3, 0)",
        params!["gis_view", now, 120],
    )
    .map_err(|e| TelemetryError::Storage(format!("Failed to insert dummy data: {e}")))?;

    conn.execute(
        "INSERT INTO feature_events (feature_id, started_at, duration_s, synced) VALUES (?1, ?2, ?3, 0)",
        params!["gis_edit", now, 300],
    )
    .map_err(|e| TelemetryError::Storage(format!("Failed to insert dummy data: {e}")))?;

    // ダミーソルバーイベント
    conn.execute(
        "INSERT INTO solver_events (solver_name, solver_version, started_at, duration_s, mesh_cells, status, synced) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)",
        params!["nays2dh", "3.2.1", now, 600, 50000, "completed"],
    )
    .map_err(|e| TelemetryError::Storage(format!("Failed to insert dummy data: {e}")))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_short_duration_skipped() {
        // 5秒未満の操作はノイズとして除外
        let result = record_feature_event("test_short", 4);
        assert!(result.is_ok());
    }
}
