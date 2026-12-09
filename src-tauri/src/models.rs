use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogCar {
    pub id: String,
    pub name: String,
    pub class_name: String,
    pub country: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogTrack {
    pub id: String,
    pub name: String,
    pub layout: String,
    pub country: String,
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
    pub favourite: bool,
    /// True when the player ended this run (or it is otherwise finished).
    pub ended: bool,
    /// True when ended, or every round has a recorded result.
    pub completed: bool,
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
    #[serde(default)]
    pub race_position: Option<i64>,
    #[serde(default)]
    pub qualifying_position: Option<i64>,
    #[serde(default)]
    pub practice_best_ms: Option<i64>,
    #[serde(default)]
    pub customized: bool,
    #[serde(default)]
    pub practice_minutes: Option<i64>,
    #[serde(default)]
    pub qualifying_minutes: Option<i64>,
    #[serde(default)]
    pub race_laps: Option<i64>,
    #[serde(default)]
    pub ai_skill_min: Option<i64>,
    #[serde(default)]
    pub ai_skill_max: Option<i64>,
    #[serde(default)]
    pub opponent_count: Option<i64>,
    #[serde(default)]
    pub one_make: Option<bool>,
}

#[derive(Debug, Clone, Copy)]
pub struct SessionSettings {
    pub practice_minutes: i64,
    pub qualifying_minutes: i64,
    pub race_laps: i64,
    pub ai_difficulty: i64,
    pub ai_skill_min: i64,
    pub ai_skill_max: i64,
    pub opponent_count: i64,
    pub one_make: bool,
}

impl SessionSettings {
    pub fn from_campaign(campaign: &Campaign) -> Self {
        Self {
            practice_minutes: campaign.practice_minutes.max(1),
            qualifying_minutes: campaign.qualifying_minutes.max(1),
            race_laps: campaign.race_laps.max(1),
            ai_difficulty: campaign.ai_difficulty,
            ai_skill_min: campaign.ai_skill_min,
            ai_skill_max: campaign.ai_skill_max,
            opponent_count: campaign.opponent_count.max(0),
            one_make: campaign.one_make,
        }
    }

    pub fn for_round(campaign: &Campaign, round: &Round) -> Self {
        if !round.customized {
            return Self::from_campaign(campaign);
        }
        let mut skill_min = round.ai_skill_min.unwrap_or(campaign.ai_skill_min);
        let mut skill_max = round.ai_skill_max.unwrap_or(campaign.ai_skill_max);
        if skill_min > skill_max {
            std::mem::swap(&mut skill_min, &mut skill_max);
        }
        Self {
            practice_minutes: round
                .practice_minutes
                .unwrap_or(campaign.practice_minutes)
                .max(1),
            qualifying_minutes: round
                .qualifying_minutes
                .unwrap_or(campaign.qualifying_minutes)
                .max(1),
            race_laps: round.race_laps.unwrap_or(campaign.race_laps).max(1),
            ai_difficulty: ((skill_min + skill_max) / 2).clamp(0, 100),
            ai_skill_min: skill_min.clamp(0, 100),
            ai_skill_max: skill_max.clamp(0, 100),
            opponent_count: round
                .opponent_count
                .unwrap_or(campaign.opponent_count)
                .max(0),
            one_make: round.one_make.unwrap_or(campaign.one_make),
        }
    }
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
    pub rounds: Vec<RoundDraft>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoundDraft {
    pub id: Option<String>,
    pub track_id: String,
    pub car_id: String,
    #[serde(default)]
    pub customized: bool,
    #[serde(default)]
    pub practice_minutes: Option<i64>,
    #[serde(default)]
    pub qualifying_minutes: Option<i64>,
    #[serde(default)]
    pub race_laps: Option<i64>,
    #[serde(default)]
    pub ai_skill_min: Option<i64>,
    #[serde(default)]
    pub ai_skill_max: Option<i64>,
    #[serde(default)]
    pub opponent_count: Option<i64>,
    #[serde(default)]
    pub one_make: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCampaignInput {
    pub id: String,
    pub name: String,
    pub practice_minutes: i64,
    pub qualifying_minutes: i64,
    pub race_laps: i64,
    pub ai_difficulty: i64,
    pub ai_skill_min: i64,
    pub ai_skill_max: i64,
    pub opponent_count: i64,
    pub one_make: bool,
    pub rounds: Vec<RoundDraft>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionResult {
    pub id: String,
    pub round_id: String,
    pub session_type: String,
    pub best_time_ms: Option<i64>,
    pub total_time_ms: Option<i64>,
    pub lap_count: Option<i64>,
    pub position: Option<i64>,
    pub notes: Option<String>,
    pub raw_json: Option<String>,
    pub created_at: String,
}

/// One driver row from an ACE Practice / Qualifying / Race result file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionEntry {
    pub id: String,
    pub result_id: String,
    pub position: i64,
    pub driver_name: String,
    pub driver_surname: String,
    pub car_name: Option<String>,
    pub is_player: bool,
    pub best_time_ms: Option<i64>,
    pub total_time_ms: Option<i64>,
    pub lap_count: Option<i64>,
    pub diff_first_ms: Option<i64>,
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
    pub entries: Vec<SessionEntry>,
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
    /// Kept for API compatibility; unlock progression is no longer gated.
    pub force_unlock_next: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionEntryInput {
    pub position: i64,
    pub driver_name: String,
    pub driver_surname: String,
    pub car_name: Option<String>,
    pub is_player: bool,
    pub best_time_ms: Option<i64>,
    pub total_time_ms: Option<i64>,
    pub lap_count: Option<i64>,
    pub diff_first_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportedSessionInput {
    pub session_type: String,
    pub best_time_ms: Option<i64>,
    pub total_time_ms: Option<i64>,
    pub lap_count: Option<i64>,
    pub position: Option<i64>,
    pub raw_json: Option<String>,
    pub entries: Vec<SessionEntryInput>,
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
