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

    let results_dir = base.join("results");
    let logs_dir = base.join("Logs");

    let race_file = newest_matching(&results_dir, "race")
        .or_else(|| newest_matching(&results_dir, "Race"))
        .or_else(|| newest_json(&results_dir))
        .or_else(|| newest_matching(&logs_dir, "race"));

    let Some(path) = race_file else {
        return Ok(ImportResultSummary {
            imported: false,
            message: format!(
                "No ACE result files found under {} or {}.",
                results_dir.display(),
                logs_dir.display()
            ),
            race_position: None,
        });
    };

    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let parsed: Value = serde_json::from_str(&text).unwrap_or(json!({ "raw": text }));

    let race_position = extract_player_position(&parsed).unwrap_or(99);
    let practice_best = extract_best_time(&parsed, "practice");
    let quali_best = extract_best_time(&parsed, "qualif");

    db::save_imported_race_result(
        conn,
        round_id,
        race_position,
        practice_best,
        quali_best,
        Some(text),
    )?;

    Ok(ImportResultSummary {
        imported: true,
        message: format!("Imported results from {}", path.display()),
        race_position: Some(race_position),
    })
}

fn newest_matching(dir: &Path, needle: &str) -> Option<PathBuf> {
    if !dir.exists() {
        return None;
    }
    let mut best: Option<(SystemTime, PathBuf)> = None;
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let name = path.file_name()?.to_string_lossy().to_lowercase();
        if !name.contains(&needle.to_lowercase()) {
            continue;
        }
        let modified = entry.metadata().ok()?.modified().ok()?;
        if best.as_ref().map(|(t, _)| modified > *t).unwrap_or(true) {
            best = Some((modified, path));
        }
    }
    best.map(|(_, p)| p)
}

fn newest_json(dir: &Path) -> Option<PathBuf> {
    if !dir.exists() {
        return None;
    }
    let mut best: Option<(SystemTime, PathBuf)> = None;
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let modified = entry.metadata().ok()?.modified().ok()?;
        if best.as_ref().map(|(t, _)| modified > *t).unwrap_or(true) {
            best = Some((modified, path));
        }
    }
    best.map(|(_, p)| p)
}

fn extract_player_position(value: &Value) -> Option<i64> {
    if let Some(pos) = value
        .pointer("/players/0/racePosition")
        .and_then(|v| v.as_i64())
    {
        return Some(pos);
    }
    if let Some(pos) = value
        .pointer("/Players/0/RacePosition")
        .and_then(|v| v.as_i64())
    {
        return Some(pos);
    }
    if let Some(arr) = value.get("Result").and_then(|v| v.as_array()) {
        for (idx, row) in arr.iter().enumerate() {
            let is_player = row
                .get("IsPlayer")
                .and_then(|v| v.as_bool())
                .or_else(|| row.get("isPlayer").and_then(|v| v.as_bool()))
                .unwrap_or(false);
            if is_player {
                return row
                    .get("Position")
                    .or_else(|| row.get("position"))
                    .and_then(|v| v.as_i64())
                    .or(Some(idx as i64 + 1));
            }
        }
    }
    if let Some(arr) = value.get("drivers").and_then(|v| v.as_array()) {
        for (idx, row) in arr.iter().enumerate() {
            let is_player = row
                .get("isPlayer")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if is_player {
                return row
                    .get("position")
                    .and_then(|v| v.as_i64())
                    .or(Some(idx as i64 + 1));
            }
        }
    }
    value
        .get("position")
        .and_then(|v| v.as_i64())
        .or_else(|| value.get("RacePosition").and_then(|v| v.as_i64()))
}

fn extract_best_time(value: &Value, session_hint: &str) -> Option<i64> {
    if let Some(obj) = value.as_object() {
        for (k, v) in obj {
            if k.to_lowercase().contains(session_hint) {
                if let Some(ms) = v
                    .get("bestLapMs")
                    .or_else(|| v.get("BestLapMs"))
                    .or_else(|| v.get("best_time_ms"))
                    .and_then(|x| x.as_i64())
                {
                    return Some(ms);
                }
            }
        }
    }
    value
        .pointer("/timing/bestLapMs")
        .and_then(|v| v.as_i64())
        .or_else(|| value.get("bestLapMs").and_then(|v| v.as_i64()))
}
