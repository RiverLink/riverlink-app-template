#!/usr/bin/env node

/**
 * テンプレートから新しいプロジェクトを初期化するスクリプト
 *
 * 使い方:
 *   node scripts/init-new-project.mjs
 *
 * 対話式で以下を設定:
 *   - アプリ名
 *   - Tauri identifier
 *   - Supabase URL / Anon Key
 *   - 説明文
 */

import { readFileSync, writeFileSync, existsSync } from "fs";
import { join } from "path";
import { createInterface } from "readline";

const rl = createInterface({
  input: process.stdin,
  output: process.stdout,
});

function ask(question, defaultValue = "") {
  const suffix = defaultValue ? ` (default: ${defaultValue})` : "";
  return new Promise((resolve) => {
    rl.question(`${question}${suffix}: `, (answer) => {
      resolve(answer.trim() || defaultValue);
    });
  });
}

function replaceInFile(filePath, replacements) {
  if (!existsSync(filePath)) {
    console.warn(`  ⚠ File not found: ${filePath}`);
    return;
  }
  let content = readFileSync(filePath, "utf-8");
  for (const [search, replace] of replacements) {
    content = content.replaceAll(search, replace);
  }
  writeFileSync(filePath, content, "utf-8");
  console.log(`  ✓ Updated: ${filePath}`);
}

async function main() {
  console.log("\n🚀 New Project Initializer\n");
  console.log("This script will configure the template for your new application.\n");

  // --- 基本情報 ---
  const appName = await ask("App name (display name)", "My App");
  const appSlug = await ask(
    "App slug (lowercase, no spaces)",
    appName.toLowerCase().replace(/\s+/g, "-"),
  );
  const orgName = await ask("Organization name", "my-org");
  const identifier = await ask(
    "Tauri identifier (reverse domain)",
    `com.${orgName}.${appSlug}`,
  );
  const description = await ask("Short description", "A desktop application");

  // --- Supabase ---
  console.log("\n📦 Supabase Configuration (leave blank to set later)\n");
  const supabaseUrl = await ask("Supabase URL");
  const supabaseAnonKey = await ask("Supabase Anon Key");

  // --- GitHub ---
  console.log("\n🔗 GitHub Configuration\n");
  const githubOrg = await ask("GitHub org/user", orgName);
  const githubRepo = await ask("GitHub repo name", appSlug);

  console.log("\n📝 Applying changes...\n");

  const root = join(import.meta.dirname, "..");

  // 1. tauri.conf.json
  replaceInFile(join(root, "apps/desktop/src-tauri/tauri.conf.json"), [
    ["My App", appName],
    ["com.example.my-app", identifier],
    [
      "https://github.com/YOUR_ORG/YOUR_REPO/releases/latest/download/latest.json",
      `https://github.com/${githubOrg}/${githubRepo}/releases/latest/download/latest.json`,
    ],
    [
      "Your application description",
      description,
    ],
  ]);

  // 2. package.json (root)
  replaceInFile(join(root, "package.json"), [
    ["@my-app/", `@${appSlug}/`],
  ]);

  // 3. package.json (desktop)
  replaceInFile(join(root, "apps/desktop/package.json"), [
    ["@my-app/desktop", `@${appSlug}/desktop`],
    ["@my-app/i18n", `@${appSlug}/i18n`],
    ["@my-app/shared-types", `@${appSlug}/shared-types`],
  ]);

  // 4. package.json (web)
  replaceInFile(join(root, "apps/web/package.json"), [
    ["@my-app/web", `@${appSlug}/web`],
    ["@my-app/i18n", `@${appSlug}/i18n`],
    ["@my-app/shared-types", `@${appSlug}/shared-types`],
  ]);

  // 5. Cargo.toml
  replaceInFile(join(root, "apps/desktop/src-tauri/Cargo.toml"), [
    ["my-app-desktop", `${appSlug}-desktop`],
    ["my_app_desktop_lib", `${appSlug.replace(/-/g, "_")}_desktop_lib`],
  ]);

  // 6. .env.local (desktop)
  const desktopEnvPath = join(root, "apps/desktop/.env.local");
  if (supabaseUrl && supabaseAnonKey) {
    writeFileSync(
      desktopEnvPath,
      `VITE_APP_ENV=staging\nVITE_SUPABASE_URL=${supabaseUrl}\nVITE_SUPABASE_ANON_KEY=${supabaseAnonKey}\n`,
      "utf-8",
    );
    console.log(`  ✓ Created: ${desktopEnvPath}`);
  }

  // 7. .env.local (web)
  const webEnvPath = join(root, "apps/web/.env.local");
  if (supabaseUrl && supabaseAnonKey) {
    writeFileSync(
      webEnvPath,
      `NEXT_PUBLIC_APP_ENV=staging\nNEXT_PUBLIC_SUPABASE_URL=${supabaseUrl}\nNEXT_PUBLIC_SUPABASE_ANON_KEY=${supabaseAnonKey}\n`,
      "utf-8",
    );
    console.log(`  ✓ Created: ${webEnvPath}`);
  }

  // 8. release.yml
  replaceInFile(join(root, ".github/workflows/release.yml"), [
    ["YOUR_ORG/YOUR_REPO", `${githubOrg}/${githubRepo}`],
    ["My App", appName],
  ]);

  // 9. i18n
  replaceInFile(join(root, "packages/i18n/ja/common.json"), [
    ["My App", appName],
  ]);
  replaceInFile(join(root, "packages/i18n/en/common.json"), [
    ["My App", appName],
  ]);

  console.log("\n✅ Project initialized successfully!\n");
  console.log("Next steps:");
  console.log("  1. Run: pnpm install");
  console.log("  2. Generate new updater keys: cd apps/desktop && pnpm tauri signer generate -w ../../.tauri/updater.key");
  console.log("  3. Update tauri.conf.json pubkey with the new public key");
  console.log("  4. Set up GitHub Secrets (TAURI_SIGNING_PRIVATE_KEY, VITE_SUPABASE_URL, etc.)");
  console.log("  5. Run: pnpm dev:desktop\n");

  rl.close();
}

main().catch((err) => {
  console.error("Error:", err);
  rl.close();
  process.exit(1);
});
