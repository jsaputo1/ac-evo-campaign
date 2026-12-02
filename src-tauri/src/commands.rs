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
pub fn delete_campaign(state: State<'_, DbState>, id: String) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::delete_campaign(&conn, &id)
}

#[tauri::command]
pub fn list_rounds(state: State<'_, DbState>, campaign_id: String) -> Result<Vec<Round>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::list_rounds(&conn, &campaign_id)
}
