use crate::catalog::{default_cars, default_tracks};
use crate::models::*;
use chrono::Utc;
use rusqlite::{params, Connection};
use std::path::PathBuf;
use std::sync::Mutex;
use uuid::Uuid;

pub struct DbState {
    pub conn: Mutex<Connection>,
}

pub fn db_path() -> Result<PathBuf, String> {
    let base = dirs::data_dir().ok_or_else(|| "Could not resolve app data directory".to_string())?;
    let dir = base.join("ACE Campaign");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("campaigns.sqlite"))
}

pub fn open_db() -> Result<Connection, String> {
    let path = db_path()?;
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;
        CREATE TABLE IF NOT EXISTS catalog_cars (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            class_name TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS catalog_tracks (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            layout TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS campaigns (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            practice_minutes INTEGER NOT NULL,
            qualifying_minutes INTEGER NOT NULL,
            race_laps INTEGER NOT NULL,
            ai_difficulty INTEGER NOT NULL,
            opponent_count INTEGER NOT NULL,
            one_make INTEGER NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS rounds (
            id TEXT PRIMARY KEY,
            campaign_id TEXT NOT NULL REFERENCES campaigns(id) ON DELETE CASCADE,
            round_index INTEGER NOT NULL,
            track_id TEXT NOT NULL REFERENCES catalog_tracks(id),
            car_id TEXT NOT NULL REFERENCES catalog_cars(id),
            unlock_state TEXT NOT NULL,
            UNIQUE(campaign_id, round_index)
        );
        ",
    )
    .map_err(|e| e.to_string())?;
    seed_catalogs(&conn)?;
    Ok(conn)
}

fn seed_catalogs(conn: &Connection) -> Result<(), String> {
    let car_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM catalog_cars", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if car_count == 0 {
        let mut stmt = conn
            .prepare("INSERT INTO catalog_cars (id, name, class_name) VALUES (?1, ?2, ?3)")
            .map_err(|e| e.to_string())?;
        for car in default_cars() {
            stmt.execute(params![car.id, car.name, car.class_name])
                .map_err(|e| e.to_string())?;
        }
    }

    let track_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM catalog_tracks", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if track_count == 0 {
        let mut stmt = conn
            .prepare("INSERT INTO catalog_tracks (id, name, layout) VALUES (?1, ?2, ?3)")
            .map_err(|e| e.to_string())?;
        for track in default_tracks() {
            stmt.execute(params![track.id, track.name, track.layout])
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn list_cars(conn: &Connection) -> Result<Vec<CatalogCar>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name, class_name FROM catalog_cars ORDER BY class_name, name")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(CatalogCar {
                id: r.get(0)?,
                name: r.get(1)?,
                class_name: r.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

pub fn list_tracks(conn: &Connection) -> Result<Vec<CatalogTrack>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name, layout FROM catalog_tracks ORDER BY name, layout")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(CatalogTrack {
                id: r.get(0)?,
                name: r.get(1)?,
                layout: r.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

fn map_campaign(r: &rusqlite::Row<'_>) -> rusqlite::Result<Campaign> {
    Ok(Campaign {
        id: r.get(0)?,
        name: r.get(1)?,
        practice_minutes: r.get(2)?,
        qualifying_minutes: r.get(3)?,
        race_laps: r.get(4)?,
        ai_difficulty: r.get(5)?,
        opponent_count: r.get(6)?,
        one_make: r.get::<_, i64>(7)? != 0,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
    })
}

pub fn list_campaigns(conn: &Connection) -> Result<Vec<Campaign>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, practice_minutes, qualifying_minutes, race_laps, ai_difficulty,
                    opponent_count, one_make, created_at, updated_at
             FROM campaigns ORDER BY updated_at DESC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], map_campaign)
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

pub fn get_campaign(conn: &Connection, id: &str) -> Result<Campaign, String> {
    conn.query_row(
        "SELECT id, name, practice_minutes, qualifying_minutes, race_laps, ai_difficulty,
                opponent_count, one_make, created_at, updated_at
         FROM campaigns WHERE id = ?1",
        params![id],
        map_campaign,
    )
    .map_err(|e| e.to_string())
}

pub fn create_campaign(conn: &Connection, input: CreateCampaignInput) -> Result<Campaign, String> {
    if input.name.trim().is_empty() {
        return Err("Campaign name is required".into());
    }
    if input.rounds.is_empty() {
        return Err("Add at least one round".into());
    }

    let now = Utc::now().to_rfc3339();
    let id = Uuid::new_v4().to_string();
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;

    tx.execute(
        "INSERT INTO campaigns
         (id, name, practice_minutes, qualifying_minutes, race_laps, ai_difficulty,
          opponent_count, one_make, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            id,
            input.name.trim(),
            input.practice_minutes,
            input.qualifying_minutes,
            input.race_laps,
            input.ai_difficulty.clamp(0, 100),
            input.opponent_count.max(0),
            if input.one_make { 1 } else { 0 },
            now,
            now
        ],
    )
    .map_err(|e| e.to_string())?;

    for (index, seed) in input.rounds.iter().enumerate() {
        let unlock = if index == 0 { "unlocked" } else { "locked" };
        tx.execute(
            "INSERT INTO rounds (id, campaign_id, round_index, track_id, car_id, unlock_state)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                Uuid::new_v4().to_string(),
                id,
                index as i64 + 1,
                seed.track_id,
                seed.car_id,
                unlock
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.commit().map_err(|e| e.to_string())?;
    get_campaign(conn, &id)
}

pub fn delete_campaign(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM campaigns WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_rounds(conn: &Connection, campaign_id: &str) -> Result<Vec<Round>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT r.id, r.campaign_id, r.round_index, r.track_id, r.car_id, r.unlock_state,
                    t.name, t.layout, c.name, c.class_name
             FROM rounds r
             JOIN catalog_tracks t ON t.id = r.track_id
             JOIN catalog_cars c ON c.id = r.car_id
             WHERE r.campaign_id = ?1
             ORDER BY r.round_index ASC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![campaign_id], |r| {
            Ok(Round {
                id: r.get(0)?,
                campaign_id: r.get(1)?,
                round_index: r.get(2)?,
                track_id: r.get(3)?,
                car_id: r.get(4)?,
                unlock_state: r.get(5)?,
                track_name: r.get(6)?,
                track_layout: r.get(7)?,
                car_name: r.get(8)?,
                car_class: r.get(9)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}
