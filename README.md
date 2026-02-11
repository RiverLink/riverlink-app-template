# Tauri App Template

A production-ready monorepo template for building **desktop + web applications** with Tauri v2, React, Next.js, and Supabase.

## ✨ Included Features

- 🔐 **Authentication** — Supabase Auth (email/password login & registration)
- 📜 **License Management** — Ed25519 signed + AES-256-GCM encrypted offline license tickets
- 📊 **Telemetry** — Local SQLite accumulation → Supabase REST API batch upload
- 🔄 **Auto-Update** — Tauri Updater with signed installers via GitHub Releases
- 📦 **Installers** — NSIS (.exe) and MSI (.msi) for Windows
- ⚡ **CI/CD** — GitHub Actions (TypeScript typecheck, web build, desktop build, Rust clippy + test)
- 🌐 **i18n** — Japanese / English with react-i18next
- 🏗️ **Monorepo** — pnpm workspaces + Turborepo

## 🛠️ Tech Stack

| Layer | Technology |
|-------|-----------|
| Desktop | Tauri v2 |
| Frontend | React + TypeScript + Vite |
| Backend (app) | Rust |
| Web | Next.js |
| Auth | Supabase Auth (JWT) |
| Server DB | PostgreSQL (Supabase) |
| Local DB | SQLite (rusqlite) |
| i18n | react-i18next |
| Package Manager | pnpm workspaces + Turborepo |
| CI/CD | GitHub Actions |

## 🚀 Quick Start

### 1. Create from template

Click **"Use this template"** → **"Create a new repository"** on GitHub.

### 2. Clone and initialize

```bash
git clone https://github.com/YOUR_ORG/YOUR_REPO.git
cd YOUR_REPO
node scripts/init-new-project.mjs
```

The interactive script will configure app name, Supabase keys, and identifiers.

### 3. Install dependencies

```bash
pnpm install
```

### 4. Generate updater signing keys

```bash
cd apps/desktop
pnpm tauri signer generate -w ../../.tauri/updater.key
```

Update `apps/desktop/src-tauri/tauri.conf.json` → `plugins.updater.pubkey` with the generated public key.

### 5. Set up environment variables

```bash
cp apps/desktop/.env.example apps/desktop/.env.local
cp apps/web/.env.example apps/web/.env.local
# Edit both files with your Supabase project credentials
```

### 6. Run

```bash
pnpm dev:desktop    # Desktop app (Tauri + Vite)
pnpm dev:web        # Web app (Next.js)
```

## 📁 Project Structure

```
my-app/
├── apps/
│   ├── web/                    # Next.js (auth, user management, distribution)
│   └── desktop/                # Tauri v2 app
│       ├── src/                # React frontend
│       └── src-tauri/          # Rust backend
├── packages/
│   ├── shared-types/           # Shared TypeScript type definitions
│   └── i18n/                   # Translation resources (ja/ en/)
├── supabase/                   # Migrations & Edge Functions
├── scripts/                    # Project initialization script
└── .github/workflows/          # CI/CD pipelines
```

## 🔑 GitHub Secrets (Required)

| Secret | Description |
|--------|------------|
| `VITE_SUPABASE_URL` | Supabase project URL (desktop) |
| `VITE_SUPABASE_ANON_KEY` | Supabase anon key (desktop) |
| `NEXT_PUBLIC_SUPABASE_URL` | Supabase project URL (web) |
| `NEXT_PUBLIC_SUPABASE_ANON_KEY` | Supabase anon key (web) |
| `TAURI_SIGNING_PRIVATE_KEY` | Updater signing private key |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Private key password (space if empty) |

## 📋 Git Branching

| Branch | Environment |
|--------|------------|
| `main` | Production |
| `develop` | Staging |
| `feature/*` | Feature branches → merge to `develop` |

## 📄 License

MIT
