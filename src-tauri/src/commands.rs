use crate::ace;
use crate::db::{self, DbState};
use crate::models::*;
use tauri::State;

#[tauri::command]
pub fn list_cars(state: State<'_, DbState>) -> Result<Vec<CatalogCar>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::list_cars(&conn)
}

#[tauri::command]
pub fn list_tracks(state: State<'_, DbState>) -> Result<Vec<CatalogTrack>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::list_tracks(&conn)
}

#[tauri::command]
pub fn list_campaigns(state: State<'_, DbState>) -> Result<Vec<Campaign>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::list_campaigns(&conn)
}

#[tauri::command]
pub fn get_campaign(state: State<'_, DbState>, id: String) -> Result<Campaign, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::get_campaign(&conn, &id)
}

#[tauri::command]
pub fn create_campaign(
    state: State<'_, DbState>,
    input: CreateCampaignInput,
) -> Result<Campaign, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::create_campaign(&conn, input)
}

#[tauri::command]
pub fn update_campaign(
    state: State<'_, DbState>,
    input: UpdateCampaignInput,
) -> Result<Campaign, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::update_campaign(&conn, input)
}

#[tauri::command]
pub fn set_campaign_favourite(
    state: State<'_, DbState>,
    id: String,
    favourite: bool,
) -> Result<Campaign, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::set_campaign_favourite(&conn, &id, favourite)
}

#[tauri::command]
pub fn start_campaign(state: State<'_, DbState>, id: String) -> Result<Campaign, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::start_campaign(&conn, &id)
}

#[tauri::command]
pub fn end_campaign(state: State<'_, DbState>, id: String) -> Result<Campaign, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::end_campaign(&conn, &id)
}

#[tauri::command]
pub fn delete_campaign(state: State<'_, DbState>, id: String) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::delete_campaign(&conn, &id)
}

#[tauri::command]
pub fn list_rounds(state: State<'_, DbState>, campaign_id: String) -> Result<Vec<Round>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::list_rounds(&conn, &campaign_id)
}

#[tauri::command]
pub fn get_round_detail(
    state: State<'_, DbState>,
    round_id: String,
) -> Result<RoundDetail, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::get_round_detail(&conn, &round_id)
}

#[tauri::command]
pub fn randomize_rounds(
    state: State<'_, DbState>,
    count: usize,
) -> Result<Vec<RoundSeed>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::randomize_rounds(&conn, count)
}

#[tauri::command]
pub fn save_manual_result(
    state: State<'_, DbState>,
    input: ManualResultInput,
) -> Result<RoundDetail, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::save_manual_result(&conn, input)
}

#[tauri::command]
pub fn force_unlock_round(state: State<'_, DbState>, round_id: String) -> Result<Round, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::force_unlock_round(&conn, &round_id)
}

#[tauri::command]
pub fn set_round_unlock(
    state: State<'_, DbState>,
    round_id: String,
    unlock_state: String,
) -> Result<Round, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::set_round_unlock(&conn, &round_id, &unlock_state)
}

#[tauri::command]
pub fn load_race(state: State<'_, DbState>, round_id: String) -> Result<LoadRaceResult, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    ace::load_race(&conn, &round_id)
}

#[tauri::command]
pub fn launch_game() -> Result<LoadRaceResult, String> {
    ace::launch_game()
}

#[tauri::command]
pub fn import_ace_results(
    state: State<'_, DbState>,
    round_id: String,
) -> Result<ImportResultSummary, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    ace::import_latest_results(&conn, &round_id)
}
