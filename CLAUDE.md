# CLAUDE.md - Tauri App Template

## プロジェクト概要

Tauri v2 + React + Next.js のモノレポテンプレート。認証、ライセンス管理、テレメトリ、自動更新、CI/CD を含むデスクトップ + Web アプリケーションの基盤。

## 技術スタック

| レイヤー | 技術 |
|---------|------|
| デスクトップ | Tauri v2 |
| フロントエンド | React + TypeScript + Vite |
| バックエンド (アプリ) | Rust |
| Web | Next.js |
| 認証 | Supabase Auth (JWT) + Ed25519ライセンスチケット |
| DB (サーバー) | PostgreSQL (Supabase) |
| DB (ローカル) | SQLite (rusqlite) |
| i18n | react-i18next |
| パッケージ管理 | pnpm workspaces + Turborepo |
| CI/CD | GitHub Actions |

## ディレクトリ構成

```
my-app/
├── apps/
│   ├── web/                    # Next.js (認証・ユーザー管理・配布サイト)
│   └── desktop/                # Tauri v2 アプリ
│       ├── src/                # React フロントエンド
│       └── src-tauri/          # Rust バックエンド
├── packages/
│   ├── shared-types/           # @my-app/shared-types (共有TS型定義)
│   └── i18n/                   # @my-app/i18n (翻訳リソース ja/ en/)
├── supabase/                   # Supabase設定・マイグレーション
├── scripts/                    # 初期化スクリプト
├── docs/                       # 設計書
└── .github/workflows/          # CI/CD
```

## セットアップ

```bash
# 1. テンプレートから新プロジェクトを作成
# GitHub の "Use this template" ボタンを使用

# 2. 初期化スクリプトを実行（アプリ名・Supabase設定を対話式で設定）
node scripts/init-new-project.mjs

# 3. 依存インストール
pnpm install

# 4. 更新用署名鍵を生成
cd apps/desktop && pnpm tauri signer generate -w ../../.tauri/updater.key

# 5. tauri.conf.json の pubkey を更新
# .tauri/updater.key.pub の内容を貼り付け

# 6. GitHub Secrets を設定
# VITE_SUPABASE_URL, VITE_SUPABASE_ANON_KEY,
# NEXT_PUBLIC_SUPABASE_URL, NEXT_PUBLIC_SUPABASE_ANON_KEY,
# TAURI_SIGNING_PRIVATE_KEY, TAURI_SIGNING_PRIVATE_KEY_PASSWORD
```

## 環境

| 環境 | Gitブランチ | 用途 |
|------|-----------|------|
| staging | develop | 開発・テスト |
| production | main | 本番リリース |

## コーディング規約

### 全般

- バージョニング: Semantic Versioning (SemVer)
- コミットメッセージ: Conventional Commits (`feat:`, `fix:`, `chore:` 等)

### TypeScript / React

- `strict: true`
- 関数コンポーネント + Hooks のみ
- 型定義は `@my-app/shared-types` に集約
- UI文字列のハードコード禁止。すべて `t()` 経由（react-i18next）

### Rust (src-tauri)

- `clippy` 警告ゼロ
- エラー型は `thiserror` で定義
- ユーザー向けメッセージを直接生成しない。エラーコード（翻訳キー）を返す:
  ```rust
  pub struct AppError {
      pub code: String,              // "auth.offlineExpired"
      pub params: Option<serde_json::Value>,
  }
  ```

### i18n ルール

- 翻訳ファイル: `packages/i18n/{ja,en}/` に機能別 JSON
- 翻訳キー: `機能名.コンポーネント.要素` の階層
- 新機能追加時は ja/ と en/ の両方に翻訳を追加
- 日本語がプライマリ言語

### 環境変数

- Web (Next.js): `NEXT_PUBLIC_SUPABASE_URL`, `NEXT_PUBLIC_SUPABASE_ANON_KEY`, `NEXT_PUBLIC_APP_ENV`
- Desktop (Vite): `VITE_SUPABASE_URL`, `VITE_SUPABASE_ANON_KEY`, `VITE_APP_ENV`
- `.env.*` ファイルはGitにコミットしない

## 含まれる機能

- ✅ Supabase Auth 認証（ログイン / 登録）
- ✅ Ed25519 署名 + AES-256-GCM 暗号化によるオフラインライセンス検証
- ✅ SQLite テレメトリ（ローカル蓄積 → Supabase REST API 送信）
- ✅ Tauri Updater による自動更新
- ✅ NSIS / MSI インストーラー生成
- ✅ GitHub Actions CI/CD（typecheck / build / Rust clippy+test）
- ✅ GitHub Releases による配布 + 自動更新
- ✅ i18n（日本語 / 英語）

## よく使うコマンド

```bash
pnpm install                              # 依存インストール
pnpm dev:web                              # Web開発サーバー
pnpm dev:desktop                          # Desktop開発（Tauri + Vite）
pnpm typecheck                            # 型チェック
pnpm build                                # 全ビルド
node scripts/init-new-project.mjs         # プロジェクト初期化
```
