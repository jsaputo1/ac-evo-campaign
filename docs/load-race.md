# Load Race / Launch Game

ACE has no official `-car` / `-track` launch flags. This app writes the native
Race Weekend save, then (separately) launches the game with ACECM-style flags.

## Buttons

| Button | What it does |
|---|---|
| **Load Race** | Validates track + car against ACE tokens, writes `GameModes\GameModeType_RACE_WEEKEND.gamemodesave`. Does **not** start Steam/ACE. Errors if track/car cannot be matched. |
| **Launch Game** | Starts `AssettoCorsaEVO.exe` with SteamAppId/`FLAGS_*` set, `-startup_gamemode=GameModeType_RACE_WEEKEND`, and `-load_single_car=<ks_model>` from the last Load Race handoff. |

## Files written

| File | Purpose |
|---|---|
| `%USERPROFILE%\Saved Games\ACE\GameModes\GameModeType_RACE_WEEKEND.gamemodesave` | Native Race Weekend setup |
| `…gamemodesave.ace-campaign.bak` | Previous save backup |
| `ACE Campaign\ace_launch_order.json` | Handoff for Launch Game (mode + car model) |

## Track / car validation

Track names and layouts must match ACE exactly (from the official practice-event list), e.g. `Watkins Glen International` + `GP`, not `Watkins Glen`. Load Race fails with an error instead of writing a bad save.

Car models use `ks_…` content ids. **Race Weekend ignores the save `models` field** for the player car (same as ACECM / AC-EVO-Paddock).

- **Launch Game** enables the Gameface menu inspector (one-time exe patch + `.ace-campaign.bak_preinspector` backup; may need admin once), starts ACE, then calls `VEHICLES.setCurrent`.
- **Load Race** while ACE is already open rewrites the Race Weekend save **and** calls `VEHICLES.setCurrent` again if the inspector is up — so you can swap rounds without restarting. Stay on the main menu / Single Player when loading.

Unmapped cars error on Load Race — expand the map in `ace_content.rs`.

## AI skill

ACE stores opponent skill as a **min–max** range on the Practice session (`min_strength` / `max_strength`). Campaigns use two values (e.g. 80–90%), written into the Race Weekend save on Load Race.
