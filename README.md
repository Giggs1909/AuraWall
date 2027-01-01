# AuraWall

Local-first Windows live wallpaper app. Tauri 2 + Svelte 5 + TypeScript + Rust + SQLite. No cloud.

## Layout

- `src/` — Svelte 5 frontend (`lib/tokens.ts`, `lib/physics.ts`, `lib/store.ts`, `lib/types.ts`, `lib/utils.ts`)
- `src-tauri/` — Rust backend (`main.rs`, `config.rs`, `db.rs`, `commands.rs`)
- `scripts/make-icons.ps1` — regenerates icons

## Data

`%APPDATA%\AuraWall\` → `config.json`, `aurawall.db`, `Cache\`

## Dev

```powershell
npm install
npm run tauri dev
```

## Build the Windows MSI

```powershell
npm run tauri build
# → src-tauri/target/release/bundle/msi/AuraWall_<version>_x64_en-US.msi
```

## Release via GitHub (no local toolchain needed)

Push a tag (`v0.1.0`) or run the **Build Windows MSI** workflow manually (Actions → Run workflow).
It builds on `windows-latest`, creates a **draft release** with the `.msi`, and uploads the MSI as an artifact.

```powershell
git tag v0.1.0
git push origin v0.1.0
```
