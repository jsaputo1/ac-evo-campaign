use crate::db;
use crate::models::{Campaign, ImportResultSummary, LoadRaceResult, Round};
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

/// Writes a campaign Race Weekend session payload for direct SP launch handoff.
pub fn write_race_weekend_session(
    campaign: &Campaign,
    round: &Round,
) -> Result<PathBuf, String> {
    let base = ace_saved_games_dir()
        .ok_or_else(|| "Could not resolve Saved Games\\ACE directory".to_string())?;
    let out_dir = base.join("ACE Campaign").join("sessions");
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

    let track_token = round
        .track_name
        .as_deref()
        .unwrap_or(&round.track_id)
        .replace(' ', "_");
    let layout = round.track_layout.clone().unwrap_or_else(|| "GP".into());

    let session = json!({
        "formatVersion": 1,
        "source": "ace-campaign",
        "mode": "Race_Weekend",
        "campaignId": campaign.id,
        "roundId": round.id,
        "roundIndex": round.round_index,
        "track": {
            "id": round.track_id,
            "name": round.track_name,
            "layout": layout,
            "token": format!("{}|{}", track_token, layout)
        },
        "car": {
            "id": round.car_id,
            "name": round.car_name,
            "token": round.car_id
        },
        "ai": {
            "difficulty": campaign.ai_difficulty,
            "opponentCount": campaign.opponent_count,
            "oneMake": campaign.one_make
        },
        "sessions": {
            "practice": { "durationMinutes": campaign.practice_minutes },
            "qualifying": { "durationMinutes": campaign.qualifying_minutes },
            "race": { "laps": campaign.race_laps, "durationType": "Laps" }
        },
        "launch": {
            "preferred": "direct_single_player",
            "notes": "Unofficial handoff file. ACE has no public -car/-track flags; community tools write session templates then launch."
        }
    });

    let session_path = out_dir.join(format!("round_{}.json", round.round_index));
    fs::write(
        &session_path,
        serde_json::to_string_pretty(&session).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    let handoff = base.join("ACE Campaign").join("ace_launch_order.json");
    fs::write(
        &handoff,
        serde_json::to_string_pretty(&session).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    let launcher_fragment = json!({
        "Event": {
            "SelectedSessionTypeValue": "Race_Weekend",
            "SelectedTrackValue": format!("{}|{}|Race", track_token, layout),
        },
        "Sessions": {
            "PracticeSession": {
                "Name": "Practice",
                "Length": campaign.practice_minutes * 60
            },
            "QualifySession": {
                "Name": "Qualify",
                "Length": campaign.qualifying_minutes * 60
            },
            "RaceSession": {
                "Name": "Race",
                "Length": campaign.race_laps,
                "forceTimeDuration": false
            }
        },
        "Ai": {
            "Difficulty": campaign.ai_difficulty,
            "OpponentCount": campaign.opponent_count,
            "OneMake": campaign.one_make,
            "PlayerCar": round.car_id
        }
    });
    fs::write(
        out_dir.join(format!("round_{}_launcher_fragment.json", round.round_index)),
        serde_json::to_string_pretty(&launcher_fragment).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    Ok(session_path)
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
        if round.unlock_state == "locked" {
            return Ok(LoadRaceResult {
                ok: false,
                message: "This round is locked. Finish top 3 or use manual unlock.".into(),
                session_path: None,
            });
        }
        let campaign = db::get_campaign(conn, &round.campaign_id)?;
        let session_path = write_race_weekend_session(&campaign, &round)?;

        let Some(exe) = find_ace_exe() else {
            return Ok(LoadRaceResult {
                ok: true,
                message: format!(
                    "Session written to {}. ACE executable not found — launch Assetto Corsa Evo manually, or install via Steam.",
                    session_path.display()
                ),
                session_path: Some(session_path.display().to_string()),
            });
        };

        let steam_ok = Command::new("cmd")
            .args(["/C", "start", "", "steam://rungameid/3058630"])
            .spawn()
            .is_ok();

        if !steam_ok {
            Command::new(&exe)
                .spawn()
                .map_err(|e| format!("Failed to launch ACE: {e}"))?;
        }

        Ok(LoadRaceResult {
            ok: true,
            message: format!(
                "Race weekend session written and ACE launch requested. Session: {}",
                session_path.display()
            ),
            session_path: Some(session_path.display().to_string()),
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
    let practice_best = related_session_best(
        &results_dir,
        &race_path,
        "Practice",
        track_name,
        race_car,
        &player,
    );
    let quali_best = related_session_best(
        &results_dir,
        &race_path,
        "Qualifying",
        track_name,
        race_car,
        &player,
    );    db::save_imported_race_result(
        conn,
        round_id,
        race_position,
        practice_best,
        quali_best,
        Some(race_text),
    )?;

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
            "Imported P{race_position} at {track} ({layout}) in {car} from {}",
            race_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("result")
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

/// Finds Practice/Qualifying for the same weekend: same track + car, modified
/// at or before the race file, with a usable player best lap.
fn related_session_best(
    results_dir: &Path,
    race_path: &Path,
    session: &str,
    track_name: &str,
    race_car: &str,
    player: &Option<(String, String)>,
) -> Option<i64> {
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
        if let Some(ms) = player_best_lap_ms(driver) {
            return Some(ms);
        }
    }
    None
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
