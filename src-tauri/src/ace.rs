use crate::db;
use crate::gamemode;
use crate::models::{
    Campaign, ImportResultSummary, ImportedSessionInput, LoadRaceResult, Round, SessionEntryInput,
};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

pub fn ace_saved_games_dir() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join("Saved Games").join("ACE"))
}

pub fn find_ace_exe() -> Option<PathBuf> {
    let candidates = [
        r"C:\Program Files (x86)\Steam\steamapps\common\Assetto Corsa EVO\AssettoCorsaEVO.exe",
        r"C:\Program Files\Steam\steamapps\common\Assetto Corsa EVO\AssettoCorsaEVO.exe",
        r"D:\SteamLibrary\steamapps\common\Assetto Corsa EVO\AssettoCorsaEVO.exe",
        r"E:\SteamLibrary\steamapps\common\Assetto Corsa EVO\AssettoCorsaEVO.exe",
    ];
    for c in candidates {
        let p = PathBuf::from(c);
        if p.exists() {
            return Some(p);
        }
    }

    let vdf = PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps\libraryfolders.vdf");
    if let Ok(text) = fs::read_to_string(vdf) {
        for line in text.lines() {
            if let Some(path) = extract_vdf_path(line) {
                let exe = PathBuf::from(&path)
                    .join("steamapps")
                    .join("common")
                    .join("Assetto Corsa EVO")
                    .join("AssettoCorsaEVO.exe");
                if exe.exists() {
                    return Some(exe);
                }
            }
        }
    }
    None
}

fn extract_vdf_path(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if !trimmed.contains("\"path\"") {
        return None;
    }
    let parts: Vec<&str> = trimmed.split('"').collect();
    if parts.len() >= 4 {
        Some(parts[3].replace("\\\\", "\\"))
    } else {
        None
    }
}

/// Writes ACE Race Weekend gamemode only (does not launch the game).
pub fn write_race_weekend_session(
    campaign: &Campaign,
    round: &Round,
) -> Result<(PathBuf, String, Option<String>), String> {
    let base = ace_saved_games_dir()
        .ok_or_else(|| "Could not resolve Saved Games\\ACE directory".to_string())?;

    // Validate track + car up front so we never report success for a bad token.
    crate::ace_content::resolve_track(
        &round.track_id,
        round.track_name.as_deref(),
        round.track_layout.as_deref(),
    )?;
    let car_model = crate::ace_content::resolve_car_model(
        &round.car_id,
        round.car_name.as_deref(),
    )?;

    let settings = crate::models::SessionSettings::for_round(campaign, round);
    let written = gamemode::write_race_weekend_gamemode(&base, campaign, round)?;

    let out_dir = base.join("ACE Campaign").join("sessions");
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

    let layout = round.track_layout.clone().unwrap_or_else(|| "GP".into());
    let session = json!({
        "formatVersion": 3,
        "source": "ace-campaign",
        "mode": "Race_Weekend",
        "campaignId": campaign.id,
        "roundId": round.id,
        "roundIndex": round.round_index,
        "aceGameModePath": written.path.display().to_string(),
        "startupGamemode": "GameModeType_RACE_WEEKEND",
        "loadSingleCar": car_model,
        "track": {
            "id": round.track_id,
            "name": round.track_name,
            "layout": layout,
            "aceLabel": written.track_label,
        },
        "car": {
            "id": round.car_id,
            "name": round.car_name,
            "aceModel": car_model,
        },
        "ai": {
            "difficulty": settings.ai_difficulty,
            "opponentCount": settings.opponent_count,
            "oneMake": settings.one_make
        },
        "sessions": {
            "practice": { "durationMinutes": settings.practice_minutes },
            "qualifying": { "durationMinutes": settings.qualifying_minutes },
            "race": { "laps": settings.race_laps, "durationType": "Laps" }
        }
    });

    let session_path = out_dir.join(format!("round_{}.json", round.round_index));
    fs::write(
        &session_path,
        serde_json::to_string_pretty(&session).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    fs::write(
        base.join("ACE Campaign").join("ace_launch_order.json"),
        serde_json::to_string_pretty(&session).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    let msg = format!(
        "Loaded Race Weekend: {} · car {} ({}) · practice {}m / quali {}m / race {} laps · {} AI · skill {}–{}%. Use Launch Game when ready.",
        written.track_label,
        round.car_name.as_deref().unwrap_or(&round.car_id),
        car_model,
        settings.practice_minutes,
        settings.qualifying_minutes,
        settings.race_laps,
        settings.opponent_count,
        settings.ai_skill_min,
        settings.ai_skill_max
    );

    Ok((written.path, msg, Some(car_model)))
}

pub fn load_race(conn: &Connection, round_id: &str) -> Result<LoadRaceResult, String> {
    #[cfg(not(windows))]
    {
        let _ = (conn, round_id);
        return Ok(LoadRaceResult {
            ok: false,
            message: "Load Race requires Windows with Assetto Corsa Evo installed.".into(),
            session_path: None,
        });
    }

    #[cfg(windows)]
    {
        let round = db::get_round(conn, round_id)?;
        let campaign = db::get_campaign(conn, &round.campaign_id)?;
        match write_race_weekend_session(&campaign, &round) {
            Ok((session_path, write_msg, car_model)) => {
                // Track/settings re-read from the save; the player car only
                // changes via the live menu (VEHICLES.setCurrent), same as
                // ACECM/Paddock when the game is already open.
                let message = match car_model.as_deref() {
                    Some(car) if crate::gameui::listening() => {
                        match crate::gameui::wait_and_select_car(car, 20) {
                            Ok(m) => format!("{write_msg} Live car updated ({m})."),
                            Err(e) => format!(
                                "{write_msg} Save updated, but live car failed ({e}). Stay on the main menu / Single Player and try Load Race again."
                            ),
                        }
                    }
                    Some(_) => format!(
                        "{write_msg} ACE menu inspector not reachable — car will apply on Launch Game (or reopen Single Player after launching once with this app)."
                    ),
                    None => write_msg,
                };
                Ok(LoadRaceResult {
                    ok: true,
                    message,
                    session_path: Some(session_path.display().to_string()),
                })
            }
            Err(e) => Ok(LoadRaceResult {
                ok: false,
                message: e,
                session_path: None,
            }),
        }
    }
}

/// Launch ACE with the last written Race Weekend (+ optional -load_single_car).
pub fn launch_game() -> Result<LoadRaceResult, String> {
    #[cfg(not(windows))]
    {
        return Ok(LoadRaceResult {
            ok: false,
            message: "Launch Game requires Windows with Assetto Corsa Evo installed.".into(),
            session_path: None,
        });
    }

    #[cfg(windows)]
    {
        let Some(base) = ace_saved_games_dir() else {
            return Ok(LoadRaceResult {
                ok: false,
                message: "Saved Games\\ACE not found.".into(),
                session_path: None,
            });
        };

        let handoff = base.join("ACE Campaign").join("ace_launch_order.json");
        let (mode, car_model) = if handoff.is_file() {
            let v: Value =
                serde_json::from_str(&fs::read_to_string(&handoff).map_err(|e| e.to_string())?)
                    .unwrap_or(json!({}));
            (
                v.get("startupGamemode")
                    .and_then(|x| x.as_str())
                    .unwrap_or("GameModeType_RACE_WEEKEND")
                    .to_string(),
                v.get("loadSingleCar")
                    .and_then(|x| x.as_str())
                    .map(|s| s.to_string()),
            )
        } else {
            ("GameModeType_RACE_WEEKEND".into(), None)
        };

        let Some(exe) = find_ace_exe() else {
            return Ok(LoadRaceResult {
                ok: false,
                message: "ACE executable not found. Install via Steam or set the game path.".into(),
                session_path: None,
            });
        };

        let cwd = exe.parent().unwrap_or(Path::new("."));
        // Ensure steam_appid.txt so steam_api sees ownership (avoids the
        // "User has not permission to run this product" toast).
        let appid_file = cwd.join("steam_appid.txt");
        if !appid_file.exists() {
            let _ = fs::write(&appid_file, "3058630\n");
        }

        // ACECM / Paddock set the car via the Gameface menu inspector
        // (VEHICLES.setCurrent). Race Weekend ignores save `models`, and Steam
        // strips -load_single_car. Enable inspector before launch.
        let inspector_msg = match crate::gameui::ensure_inspector(&exe) {
            Ok(m) => m,
            Err(e) => {
                return Ok(LoadRaceResult {
                    ok: false,
                    message: format!(
                        "Cannot set the car automatically: {e}. Close ACE completely and try Launch Game again (may need Run as administrator once)."
                    ),
                    session_path: Some(handoff.display().to_string()),
                });
            }
        };

        // ACECM-style gflags delivery (belt-and-braces; Steam often strips argv).
        let flag_dir = base.join("ACE Campaign");
        fs::create_dir_all(&flag_dir).map_err(|e| e.to_string())?;
        let flagfile = flag_dir.join("evo.flags");
        let mut flag_lines = vec![
            format!("--startup_gamemode={mode}"),
            "--no_intro".to_string(),
        ];
        if let Some(car) = car_model.as_ref() {
            flag_lines.push(format!("--load_single_car={car}"));
        }
        fs::write(&flagfile, flag_lines.join("\n") + "\n").map_err(|e| e.to_string())?;
        let flagfile_s = flagfile.display().to_string();
        let fromenv = if car_model.is_some() {
            "startup_gamemode,load_single_car,no_intro"
        } else {
            "startup_gamemode,no_intro"
        };

        let mut cmd = Command::new(&exe);
        cmd.current_dir(cwd)
            .env("SteamAppId", "3058630")
            .env("SteamGameId", "3058630")
            .env("FLAGS_startup_gamemode", &mode)
            .env("FLAGS_no_intro", "true")
            .arg("-no_intro")
            .arg(format!("-startup_gamemode={mode}"))
            .arg(format!("--startup_gamemode={mode}"))
            .arg(format!("-flagfile={flagfile_s}"))
            .arg(format!("--flagfile={flagfile_s}"))
            .arg(format!("--fromenv={fromenv}"))
            .arg(format!("--tryfromenv={fromenv}"));
        if let Some(car) = car_model.as_ref() {
            cmd.arg(format!("-load_single_car={car}"))
                .arg(format!("--load_single_car={car}"))
                .env("FLAGS_load_single_car", car);
        }

        cmd.spawn()
            .map_err(|e| format!("Failed to launch ACE: {e}"))?;

        let car_msg = if let Some(car) = car_model.as_ref() {
            match crate::gameui::wait_and_select_car(car, 90) {
                Ok(m) => format!(" Car set via menu inspector ({m})."),
                Err(e) => format!(" Car not set automatically ({e}). Pick it in the Race Weekend car panel."),
            }
        } else {
            String::new()
        };

        Ok(LoadRaceResult {
            ok: true,
            message: format!(
                "Launched ACE ({mode}). {inspector_msg}.{car_msg}"
            ),
            session_path: Some(handoff.display().to_string()),
        })
    }
}

pub fn import_latest_results(
    conn: &Connection,
    round_id: &str,
) -> Result<ImportResultSummary, String> {
    let Some(base) = ace_saved_games_dir() else {
        return Ok(ImportResultSummary {
            imported: false,
            message: "Saved Games\\ACE not found.".into(),
            race_position: None,
        });
    };

    let results_dir = resolve_results_dir(&base);
    let player = read_local_driver_name(&base);

    let Some(race_path) = newest_session_file(&results_dir, "Race") else {
        return Ok(ImportResultSummary {
            imported: false,
            message: format!(
                "No ACE Race result files found under {}.",
                results_dir.display()
            ),
            race_position: None,
        });
    };

    let race_text = fs::read_to_string(&race_path).map_err(|e| e.to_string())?;
    let race_json: Value =
        serde_json::from_str(&race_text).map_err(|e| format!("Invalid race JSON: {e}"))?;

    let Some(player_driver) = find_player_driver(&race_json, &player) else {
        return Ok(ImportResultSummary {
            imported: false,
            message: format!(
                "Found {}, but could not identify your driver entry (looked for {:?}).",
                race_path.display(),
                player
            ),
            race_position: None,
        });
    };

    // ACE stores finishing order as 0-based positions.
    let race_position = player_driver
        .get("position")
        .and_then(|v| v.as_i64())
        .map(|p| p + 1)
        .unwrap_or(99);

    let track_name = race_json
        .get("track")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let race_car = player_driver
        .get("car_name")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let race_session = parse_imported_session("race", &race_json, Some(race_text), &player);
    let practice_session = related_imported_session(
        &results_dir,
        &race_path,
        "Practice",
        "practice",
        track_name,
        race_car,
        &player,
    );
    let quali_session = related_imported_session(
        &results_dir,
        &race_path,
        "Qualifying",
        "qualifying",
        track_name,
        race_car,
        &player,
    );

    let mut sessions = Vec::new();
    if let Some(s) = practice_session {
        sessions.push(s);
    }
    if let Some(s) = quali_session {
        sessions.push(s);
    }
    sessions.push(race_session);

    db::save_imported_sessions(conn, round_id, &sessions)?;

    let track = race_json
        .get("track")
        .and_then(|v| v.as_str())
        .unwrap_or("?");
    let layout = race_json
        .get("layout")
        .and_then(|v| v.as_str())
        .unwrap_or("?");
    let car = player_driver
        .get("car_name")
        .and_then(|v| v.as_str())
        .unwrap_or("?");

    Ok(ImportResultSummary {
        imported: true,
        message: format!(
            "Imported P{race_position} at {track} ({layout}) in {car} — practice, qualifying, and race standings (ACE files include best/total time, not each race lap).",
        ),
        race_position: Some(race_position),
    })
}

fn resolve_results_dir(base: &Path) -> PathBuf {
    for name in ["Results", "results"] {
        let p = base.join(name);
        if p.is_dir() {
            return p;
        }
    }
    base.join("Results")
}

/// Reads first/last name from ProfileData/*/profile.printabledriverprofile.
fn read_local_driver_name(base: &Path) -> Option<(String, String)> {
    let profile_data = base.join("ProfileData");
    if !profile_data.is_dir() {
        return None;
    }
    for entry in fs::read_dir(profile_data).ok()?.flatten() {
        let profile = entry.path().join("profile.printabledriverprofile");
        if !profile.is_file() {
            continue;
        }
        let bytes = fs::read(&profile).ok()?;
        if let Some(pair) = parse_printable_driver_name(&bytes) {
            return Some(pair);
        }
    }
    None
}

fn parse_printable_driver_name(bytes: &[u8]) -> Option<(String, String)> {
    // Protobuf-ish: length-prefixed UTF-8 fields. Extract printable ASCII runs and
    // pick the first two short human-looking tokens after the binary header.
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if (32..=126).contains(&b) {
            let start = i;
            while i < bytes.len() && (32..=126).contains(&bytes[i]) {
                i += 1;
            }
            let s = String::from_utf8_lossy(&bytes[start..i]).to_string();
            if s.len() >= 2
                && s.len() <= 24
                && s.chars().all(|c| c.is_ascii_alphabetic() || c == '-' || c == '\'')
                && s.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            {
                tokens.push(s);
            }
        } else {
            i += 1;
        }
    }
    if tokens.len() >= 2 {
        Some((tokens[0].clone(), tokens[1].clone()))
    } else {
        None
    }
}

fn newest_session_file(dir: &Path, session: &str) -> Option<PathBuf> {
    if !dir.exists() {
        return None;
    }
    let needle = session.to_ascii_lowercase();
    let mut best: Option<(SystemTime, PathBuf)> = None;
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let path = entry.path();
        let name = path.file_name()?.to_string_lossy().to_lowercase();
        if !name.ends_with(".sessionresults.json") && !name.ends_with(".json") {
            continue;
        }
        // Prefer explicit session token (Race / Qualifying / Practice).
        let is_match = name.contains(&format!("_{needle}."))
            || name.contains(&format!("_{needle}_"))
            || name.contains(&format!("sp_{needle}"))
            || (needle == "race" && name.contains("_race") && !name.contains("practice"));
        if !is_match {
            continue;
        }
        let modified = entry.metadata().ok()?.modified().ok()?;
        if best.as_ref().map(|(t, _)| modified > *t).unwrap_or(true) {
            best = Some((modified, path));
        }
    }
    best.map(|(_, p)| p)
}

fn related_imported_session(
    results_dir: &Path,
    race_path: &Path,
    session: &str,
    session_type: &str,
    track_name: &str,
    race_car: &str,
    player: &Option<(String, String)>,
) -> Option<ImportedSessionInput> {
    let race_modified = race_path.metadata().ok()?.modified().ok()?;
    let needle = session.to_ascii_lowercase();
    let mut candidates: Vec<(SystemTime, PathBuf)> = Vec::new();

    for entry in fs::read_dir(results_dir).ok()?.flatten() {
        let path = entry.path();
        let name = path.file_name()?.to_string_lossy().to_lowercase();
        if !name.contains(&format!("_{needle}")) {
            continue;
        }
        let modified = entry.metadata().ok()?.modified().ok()?;
        if modified > race_modified {
            continue;
        }
        candidates.push((modified, path));
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0));

    for (_, path) in candidates {
        let text = fs::read_to_string(&path).ok()?;
        let json: Value = serde_json::from_str(&text).ok()?;
        if !track_name.is_empty() {
            let file_track = json.get("track").and_then(|v| v.as_str()).unwrap_or("");
            if !file_track.eq_ignore_ascii_case(track_name) {
                continue;
            }
        }
        let Some(driver) = find_player_driver(&json, player) else {
            continue;
        };
        if !race_car.is_empty() {
            let file_car = driver.get("car_name").and_then(|v| v.as_str()).unwrap_or("");
            if !file_car.eq_ignore_ascii_case(race_car) {
                continue;
            }
        }
        return Some(parse_imported_session(session_type, &json, Some(text), player));
    }
    None
}

fn parse_imported_session(
    session_type: &str,
    json: &Value,
    raw: Option<String>,
    player: &Option<(String, String)>,
) -> ImportedSessionInput {
    let player_row = find_player_driver(json, player);
    let entries = parse_session_entries(json, player);
    let player_entry = entries.iter().find(|e| e.is_player);
    ImportedSessionInput {
        session_type: session_type.to_string(),
        best_time_ms: player_entry
            .and_then(|e| e.best_time_ms)
            .or_else(|| player_row.and_then(player_best_lap_ms)),
        total_time_ms: player_entry.and_then(|e| e.total_time_ms),
        lap_count: player_entry.and_then(|e| e.lap_count),
        position: player_entry.map(|e| e.position).or_else(|| {
            player_row
                .and_then(|d| d.get("position"))
                .and_then(|v| v.as_i64())
                .map(|p| p + 1)
        }),
        raw_json: raw,
        entries,
    }
}

fn parse_session_entries(json: &Value, player: &Option<(String, String)>) -> Vec<SessionEntryInput> {
    let Some(drivers) = json.get("drivers").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let player_id = player_row_index(drivers, player);
    drivers
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let name = d
                .get("driver_name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim_start_matches('•')
                .to_string();
            SessionEntryInput {
                position: d
                    .get("position")
                    .and_then(|v| v.as_i64())
                    .map(|p| p + 1)
                    .unwrap_or((i as i64) + 1),
                driver_name: name,
                driver_surname: d
                    .get("driver_surname")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                car_name: d
                    .get("car_name")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
                is_player: Some(i) == player_id,
                best_time_ms: d
                    .get("best_lap")
                    .and_then(|v| v.as_str())
                    .and_then(parse_ace_time_ms),
                total_time_ms: d
                    .get("total_time")
                    .and_then(|v| v.as_str())
                    .and_then(parse_ace_time_ms),
                lap_count: d.get("laps").and_then(|v| v.as_i64()),
                diff_first_ms: d
                    .get("diff_first")
                    .and_then(|v| v.as_str())
                    .and_then(parse_ace_time_ms),
            }
        })
        .collect()
}

fn player_row_index(drivers: &[Value], player: &Option<(String, String)>) -> Option<usize> {
    if let Some((first, last)) = player {
        let first_l = first.to_ascii_lowercase();
        let last_l = last.to_ascii_lowercase();
        if let Some(i) = drivers.iter().position(|d| {
            let name = d
                .get("driver_name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim_start_matches('•')
                .to_ascii_lowercase();
            let surname = d
                .get("driver_surname")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            name == first_l && surname == last_l
        }) {
            return Some(i);
        }
    }
    let humans: Vec<usize> = drivers
        .iter()
        .enumerate()
        .filter(|(_, d)| {
            d.get("driver_name")
                .and_then(|v| v.as_str())
                .map(|n| !n.starts_with('•'))
                .unwrap_or(false)
        })
        .map(|(i, _)| i)
        .collect();
    if humans.len() == 1 {
        return Some(humans[0]);
    }
    let flagged: Vec<usize> = drivers
        .iter()
        .enumerate()
        .filter(|(_, d)| {
            d.get("is_current_driver")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
        })
        .map(|(i, _)| i)
        .collect();
    if flagged.len() == 1 {
        Some(flagged[0])
    } else {
        None
    }
}

fn find_player_driver<'a>(
    value: &'a Value,
    player: &Option<(String, String)>,
) -> Option<&'a Value> {
    let drivers = value.get("drivers")?.as_array()?;

    if let Some((first, last)) = player {
        let first_l = first.to_ascii_lowercase();
        let last_l = last.to_ascii_lowercase();
        if let Some(row) = drivers.iter().find(|d| {
            let name = d
                .get("driver_name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim_start_matches('•')
                .to_ascii_lowercase();
            let surname = d
                .get("driver_surname")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            name == first_l && surname == last_l
        }) {
            return Some(row);
        }
    }

    // AI names are prefixed with "•" in many race files; the human usually is not.
    let humans: Vec<&Value> = drivers
        .iter()
        .filter(|d| {
            d.get("driver_name")
                .and_then(|v| v.as_str())
                .map(|n| !n.starts_with('•'))
                .unwrap_or(false)
        })
        .collect();
    if humans.len() == 1 {
        return Some(humans[0]);
    }

    // Last resort: unique is_current_driver == true
    let flagged: Vec<&Value> = drivers
        .iter()
        .filter(|d| {
            d.get("is_current_driver")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
        })
        .collect();
    if flagged.len() == 1 {
        return Some(flagged[0]);
    }

    None
}

fn player_best_lap_ms(driver: &Value) -> Option<i64> {
    let raw = driver.get("best_lap")?.as_str()?;
    parse_ace_time_ms(raw)
}

/// Parses ACE timing strings like "01:33.069" or "07:56.443" into milliseconds.
fn parse_ace_time_ms(raw: &str) -> Option<i64> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let (min_part, rest) = s.split_once(':')?;
    let (sec_part, ms_part) = rest.split_once('.')?;
    let minutes: i64 = min_part.parse().ok()?;
    let seconds: i64 = sec_part.parse().ok()?;
    let millis: i64 = format!("{:0<3}", ms_part).parse().ok()?;
    Some(minutes * 60_000 + seconds * 1_000 + millis)
}
