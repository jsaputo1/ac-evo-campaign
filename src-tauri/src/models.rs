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
    pub ai_difficulty: i64,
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
    pub opponent_count: i64,
    pub one_make: bool,
    pub rounds: Vec<RoundSeed>,
}
