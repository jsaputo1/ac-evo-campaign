//! ACE `GameModeType_RACE_WEEKEND.gamemodesave` writer (protobuf wire format).

use crate::ace_content::{self, AceTrackRef};
use crate::models::{Campaign, Round};
use std::fs;
use std::path::{Path, PathBuf};

const MODE_RACE_WEEKEND: u64 = 1;
const DURATION_TIME: u64 = 1;
const DURATION_LAPS: u64 = 2;

const AI_DRIVERS: &[&[u8]] = &[
    include_bytes!("../templates/ai_driver_0.bin"),
    include_bytes!("../templates/ai_driver_1.bin"),
    include_bytes!("../templates/ai_driver_2.bin"),
    include_bytes!("../templates/ai_driver_3.bin"),
    include_bytes!("../templates/ai_driver_4.bin"),
    include_bytes!("../templates/ai_driver_5.bin"),
    include_bytes!("../templates/ai_driver_6.bin"),
];

/// Shared weather / assist tail from a live Race session (after track + num_opponents).
const SESSION_TAIL: &[u8] = include_bytes!("../templates/session_weather_tail.bin");

pub struct WrittenGameMode {
    pub path: PathBuf,
    pub track_label: String,
}

pub fn write_race_weekend_gamemode(
    base: &Path,
    campaign: &Campaign,
    round: &Round,
) -> Result<WrittenGameMode, String> {
    let track = ace_content::resolve_track(
        &round.track_id,
        round.track_name.as_deref(),
        round.track_layout.as_deref(),
    )?;

    let settings = crate::models::SessionSettings::for_round(campaign, round);
    let practice_secs = (settings.practice_minutes.max(1) * 60) as u64;
    let quali_secs = (settings.qualifying_minutes.max(1) * 60) as u64;
    let race_laps = settings.race_laps.max(1) as u64;
    let opponents = settings.opponent_count.clamp(0, AI_DRIVERS.len() as i64) as usize;
    let mut skill_min = settings.ai_skill_min.clamp(0, 100) as u64;
    let mut skill_max = settings.ai_skill_max.clamp(0, 100) as u64;
    if skill_min == 0 && skill_max == 0 {
        let mid = settings.ai_difficulty.clamp(0, 100) as u64;
        skill_min = mid.saturating_sub(5);
        skill_max = (mid + 5).min(100);
    }
    if skill_min > skill_max {
        std::mem::swap(&mut skill_min, &mut skill_max);
    }

    let datetime = encode_datetime(2014, 8, 15, 14, 0, 1.0);
    let track_msg = encode_track(&track);
    let car_model =
        ace_content::resolve_car_model(&round.car_id, round.car_name.as_deref()).ok();
    let car_label = round
        .car_name
        .clone()
        .unwrap_or_else(|| car_model.clone().unwrap_or_default());
    let car = car_model
        .as_ref()
        .map(|m| (m.as_str(), car_label.as_str()));

    // ACE stores AI skill + selected car on session 0 (Practice). Launch flags
    // for -load_single_car are often stripped by Steam, so the save must carry
    // the car (models field) for Race Weekend to show it.
    let practice = encode_session(
        "Practice",
        Some(practice_secs),
        DURATION_TIME,
        &datetime,
        &track_msg,
        opponents as u64,
        true,
        Some((skill_min, skill_max)),
        car,
        settings.one_make,
    );
    let qualifying = encode_session(
        "Qualifying",
        Some(quali_secs),
        DURATION_TIME,
        &datetime,
        &track_msg,
        0,
        false,
        None,
        None,
        false,
    );
    let warmup = encode_session(
        "Warmup",
        None,
        DURATION_TIME,
        &datetime,
        &track_msg,
        0,
        false,
        None,
        None,
        false,
    );
    let race = encode_session(
        "Race",
        Some(race_laps),
        DURATION_LAPS,
        &datetime,
        &track_msg,
        0,
        false,
        None,
        None,
        false,
    );

    let mut body = Vec::with_capacity(2048);
    write_varint_field(&mut body, 2, MODE_RACE_WEEKEND);
    write_bytes_field(&mut body, 3, &practice);
    write_bytes_field(&mut body, 3, &qualifying);
    write_bytes_field(&mut body, 3, &warmup);
    write_bytes_field(&mut body, 3, &race);

    let modes_dir = base.join("GameModes");
    fs::create_dir_all(&modes_dir).map_err(|e| e.to_string())?;
    let path = modes_dir.join("GameModeType_RACE_WEEKEND.gamemodesave");

    if path.exists() {
        let bak = modes_dir.join("GameModeType_RACE_WEEKEND.gamemodesave.ace-campaign.bak");
        fs::copy(&path, &bak).map_err(|e| e.to_string())?;
    }

    fs::write(&path, &body).map_err(|e| e.to_string())?;

    let debug_dir = base.join("ACE Campaign").join("sessions");
    fs::create_dir_all(&debug_dir).map_err(|e| e.to_string())?;
    fs::write(
        debug_dir.join(format!(
            "round_{}_race_weekend.gamemodesave",
            round.round_index
        )),
        &body,
    )
    .map_err(|e| e.to_string())?;

    Ok(WrittenGameMode {
        path,
        track_label: format!("{} ({})", track.event.track, track.race_event_name),
    })
}

fn encode_session(
    name: &str,
    length: Option<u64>,
    duration_type: u64,
    datetime: &[u8],
    track: &[u8],
    opponents: u64,
    with_ai: bool,
    skill_range: Option<(u64, u64)>,
    car: Option<(&str, &str)>,
    one_make: bool,
) -> Vec<u8> {
    let mut out = Vec::new();
    write_string_field(&mut out, 1, name);
    if let Some(len) = length {
        write_varint_field(&mut out, 2, len);
    }
    write_varint_field(&mut out, 3, duration_type);
    write_bytes_field(&mut out, 4, datetime);
    write_bytes_field(&mut out, 5, track);
    if let Some((model, display)) = car {
        write_bytes_field(&mut out, 6, &encode_car_model(model, display));
    }
    write_varint_field(&mut out, 7, opponents);
    if with_ai {
        let count = opponents.min(AI_DRIVERS.len() as u64) as usize;
        for driver in AI_DRIVERS.iter().take(count) {
            write_bytes_field(&mut out, 11, driver);
        }
        // Instant Race saves set single_make here (field 12).
        write_varint_field(&mut out, 12, u64::from(one_make));
    }
    append_session_footer(&mut out, skill_range);
    out
}

fn encode_car_model(model: &str, display: &str) -> Vec<u8> {
    let mut out = Vec::new();
    write_string_field(&mut out, 1, model);
    write_string_field(&mut out, 2, display);
    write_varint_field(&mut out, 3, 1); // is_enabled
    out
}

fn append_session_footer(out: &mut Vec<u8>, skill_range: Option<(u64, u64)>) {
    // SESSION_TAIL is weather floats + f23 + f32. Insert min/max strength (f30/f31)
    // before the trailing f32=1, matching Instant Race / ACECM field layout.
    if SESSION_TAIL.len() >= 3 {
        out.extend_from_slice(&SESSION_TAIL[..SESSION_TAIL.len() - 3]);
    } else {
        out.extend_from_slice(SESSION_TAIL);
    }
    if let Some((lo, hi)) = skill_range {
        write_varint_field(out, 30, lo); // min_strength
        write_varint_field(out, 31, hi); // max_strength
    }
    write_varint_field(out, 32, 1);
}

fn encode_datetime(year: u64, month: u64, day: u64, hour: u64, minute: u64, mult: f32) -> Vec<u8> {
    let mut out = Vec::new();
    write_varint_field(&mut out, 1, year);
    write_varint_field(&mut out, 2, month);
    write_varint_field(&mut out, 3, day);
    write_varint_field(&mut out, 4, hour);
    write_varint_field(&mut out, 5, minute);
    write_f32_field(&mut out, 7, mult);
    out
}

fn encode_track(track: &AceTrackRef) -> Vec<u8> {
    let mut out = Vec::new();
    // ACECM clears nation/continent; wrong values break some layouts (e.g. Watkins Glen).
    write_string_field(&mut out, 1, "");
    write_string_field(&mut out, 2, &track.event.track);
    write_string_field(&mut out, 3, &track.event.layout);
    write_varint_field(&mut out, 5, track.event.max_pit_slot as u64);
    write_string_field(&mut out, 6, &track.race_event_name);
    write_varint_field(&mut out, 7, 1); // is_enabled
    write_string_field(&mut out, 8, "");
    write_varint_field(&mut out, 9, track.event.track_length as u64);
    out
}

fn write_varint(out: &mut Vec<u8>, mut value: u64) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

fn write_key(out: &mut Vec<u8>, field: u32, wire_type: u32) {
    write_varint(out, u64::from((field << 3) | wire_type));
}

fn write_varint_field(out: &mut Vec<u8>, field: u32, value: u64) {
    write_key(out, field, 0);
    write_varint(out, value);
}

fn write_bytes_field(out: &mut Vec<u8>, field: u32, bytes: &[u8]) {
    write_key(out, field, 2);
    write_varint(out, bytes.len() as u64);
    out.extend_from_slice(bytes);
}

fn write_string_field(out: &mut Vec<u8>, field: u32, value: &str) {
    write_bytes_field(out, field, value.as_bytes());
}

fn write_f32_field(out: &mut Vec<u8>, field: u32, value: f32) {
    write_key(out, field, 5);
    out.extend_from_slice(&value.to_le_bytes());
}
