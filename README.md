# ACE Campaign

Windows desktop campaign manager for **Assetto Corsa Evo**.

## Stack

- Tauri 2 + Rust
- React + TypeScript + Vite
- SQLite (from Phase 2)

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

Frontend-only:

```bash
npm run dev
```

## Phases

1. App shell
2. Campaign / round persistence
3. Unlocks, randomizer, manual stats
4. Load Race (current)
5. ACE result import + Windows packaging

See [docs/load-race.md](docs/load-race.md) for the session handoff format.

## Data (Phase 2)

SQLite DB under the OS app data dir: `ACE Campaign/campaigns.sqlite`.

Seed catalogs: `catalog/cars.json`, `catalog/tracks.json` (also embedded in Rust).
