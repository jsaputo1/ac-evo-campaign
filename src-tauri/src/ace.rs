use crate::db;
use crate::models::{Campaign, LoadRaceResult, Round};
use rusqlite::Connection;
use serde_json::json;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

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
