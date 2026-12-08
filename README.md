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
3. All rounds open from the start; randomizer; recorded stats
4. Load Race
5. ACE result import + Windows packaging (current)

## Data

SQLite DB under the OS app data dir: `ACE Campaign/campaigns.sqlite`.

Seed catalogs: `catalog/cars.json`, `catalog/tracks.json` (also embedded in Rust).

## Load Race / import

- **Load Race** writes ACE’s native Race Weekend save (errors on invalid track/car). **Launch Game** starts ACE with `-startup_gamemode` / `-load_single_car` — see [docs/load-race.md](docs/load-race.md)
- Import reads `Saved Games\ACE\Results\*.sessionresults.json` (practice, qualifying, and race standings including opponents). ACE files include best lap, total time, and lap count — not each individual race lap. Manual entry can still log per-lap times.
