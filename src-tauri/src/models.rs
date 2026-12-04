use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogCar {
    pub id: String,
    pub name: String,
    pub class_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogTrack {
    pub id: String,
    pub name: String,
    pub layout: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Campaign {
    pub id: String,
    pub name: String,
    pub practice_minutes: i64,
    pub qualifying_minutes: i64,
    pub race_laps: i64,
    /// Legacy single value; kept for older rows. Prefer skill min/max.
    pub ai_difficulty: i64,
    pub ai_skill_min: i64,
    pub ai_skill_max: i64,
    pub opponent_count: i64,
    pub one_make: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Round {
    pub id: String,
    pub campaign_id: String,
    pub round_index: i64,
    pub track_id: String,
    pub car_id: String,
    pub unlock_state: String,
    pub track_name: Option<String>,
    pub track_layout: Option<String>,
    pub car_name: Option<String>,
    pub car_class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoundSeed {
    pub track_id: String,
    pub car_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCampaignInput {
    pub name: String,
    pub practice_minutes: i64,
    pub qualifying_minutes: i64,
    pub race_laps: i64,
    pub ai_difficulty: i64,
    pub ai_skill_min: i64,
    pub ai_skill_max: i64,
    pub opponent_count: i64,
    pub one_make: bool,
    pub rounds: Vec<RoundSeed>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionResult {
    pub id: String,
    pub round_id: String,
    pub session_type: String,
    pub best_time_ms: Option<i64>,
    pub position: Option<i64>,
    pub notes: Option<String>,
    pub raw_json: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RaceLap {
    pub id: String,
    pub result_id: String,
    pub lap_number: i64,
    pub time_ms: i64,
    pub valid: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoundDetail {
    pub round: Round,
    pub results: Vec<SessionResult>,
    pub race_laps: Vec<RaceLap>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManualLapInput {
    pub lap_number: i64,
    pub time_ms: i64,
    pub valid: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManualResultInput {
    pub round_id: String,
    pub practice_best_ms: Option<i64>,
    pub qualifying_best_ms: Option<i64>,
    pub race_position: i64,
    pub race_laps: Vec<ManualLapInput>,
    pub force_unlock_next: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadRaceResult {
    pub ok: bool,
    pub message: String,
    pub session_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResultSummary {
    pub imported: bool,
    pub message: String,
    pub race_position: Option<i64>,
}
