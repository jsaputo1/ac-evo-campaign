# ACE Campaign

Windows desktop campaign manager for **Assetto Corsa Evo**.

## Stack

- Tauri 2 + Rust
- React + TypeScript + Vite
- SQLite

Same stack on **Linux** or **Windows**. Campaign UI works on both. Load Race / ACE import need Windows with ACE installed.

## Prerequisites

- Node.js 20+
- Rust (rustup) stable
- On Windows: Visual Studio Build Tools with C++ workload
- WebView2 (included on Windows 11)

## Develop

```bash
npm install
npm run tauri dev
```

Frontend-only (localStorage mock):

```bash
npm run dev
```

## Build Windows installer

```powershell
.\scripts\build-windows.ps1
```

Or:

```bash
npm run tauri build
```

Artifacts: `src-tauri/target/release/bundle/` (MSI + NSIS).

## Features

1. App shell
2. Campaign / round persistence
3. Unlocks, randomizer, manual stats
4. Load Race
5. ACE result import + Windows packaging (current)

## Data

SQLite DB under the OS app data dir: `ACE Campaign/campaigns.sqlite`.

Seed catalogs: `catalog/cars.json`, `catalog/tracks.json` (also embedded in Rust).

## Load Race / import

- Load Race writes session handoff under `%USERPROFILE%\Saved Games\ACE\ACE Campaign\` — see [docs/load-race.md](docs/load-race.md)
- Import looks for the newest JSON under `Saved Games\ACE\results` (and `Logs`), applies unlock rules, and keeps manual override
