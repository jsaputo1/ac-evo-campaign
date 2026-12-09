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
            class_name TEXT NOT NULL,
            country TEXT NOT NULL DEFAULT 'UN'
        );
        CREATE TABLE IF NOT EXISTS catalog_tracks (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            layout TEXT NOT NULL,
            country TEXT NOT NULL DEFAULT 'UN'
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
            updated_at TEXT NOT NULL,
            favourite INTEGER NOT NULL DEFAULT 0,
            ended INTEGER NOT NULL DEFAULT 0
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
        CREATE TABLE IF NOT EXISTS session_results (
            id TEXT PRIMARY KEY,
            round_id TEXT NOT NULL REFERENCES rounds(id) ON DELETE CASCADE,
            session_type TEXT NOT NULL,
            best_time_ms INTEGER,
            position INTEGER,
            notes TEXT,
            raw_json TEXT,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS race_laps (
            id TEXT PRIMARY KEY,
            result_id TEXT NOT NULL REFERENCES session_results(id) ON DELETE CASCADE,
            lap_number INTEGER NOT NULL,
            time_ms INTEGER NOT NULL,
            valid INTEGER NOT NULL
        );
        ",
    )
    .map_err(|e| e.to_string())?;
    migrate_campaign_skill_columns(&conn)?;
    migrate_result_schema(&conn)?;
    migrate_campaign_favourite_column(&conn)?;
    migrate_campaign_ended_column(&conn)?;
    migrate_round_settings_columns(&conn)?;
    migrate_catalog_country_columns(&conn)?;
    seed_catalogs(&conn)?;
    Ok(conn)
}

fn migrate_campaign_favourite_column(conn: &Connection) -> Result<(), String> {
    add_column_if_missing(conn, "campaigns", "favourite", "INTEGER NOT NULL DEFAULT 0")
}

fn migrate_campaign_ended_column(conn: &Connection) -> Result<(), String> {
    add_column_if_missing(conn, "campaigns", "ended", "INTEGER NOT NULL DEFAULT 0")
}

fn migrate_catalog_country_columns(conn: &Connection) -> Result<(), String> {
    add_column_if_missing(
        conn,
        "catalog_cars",
        "country",
        "TEXT NOT NULL DEFAULT 'UN'",
    )?;
    add_column_if_missing(
        conn,
        "catalog_tracks",
        "country",
        "TEXT NOT NULL DEFAULT 'UN'",
    )?;
    Ok(())
}

fn migrate_round_settings_columns(conn: &Connection) -> Result<(), String> {
    add_column_if_missing(conn, "rounds", "customized", "INTEGER NOT NULL DEFAULT 0")?;
    add_column_if_missing(conn, "rounds", "practice_minutes", "INTEGER")?;
    add_column_if_missing(conn, "rounds", "qualifying_minutes", "INTEGER")?;
    add_column_if_missing(conn, "rounds", "race_laps", "INTEGER")?;
    add_column_if_missing(conn, "rounds", "ai_skill_min", "INTEGER")?;
    add_column_if_missing(conn, "rounds", "ai_skill_max", "INTEGER")?;
    add_column_if_missing(conn, "rounds", "opponent_count", "INTEGER")?;
    add_column_if_missing(conn, "rounds", "one_make", "INTEGER")?;
    Ok(())
}

fn table_columns(conn: &Connection, table: &str) -> Result<Vec<String>, String> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({table})"))
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| r.get::<_, String>(1))
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

fn add_column_if_missing(
    conn: &Connection,
    table: &str,
    column: &str,
    decl: &str,
) -> Result<(), String> {
    let cols = table_columns(conn, table)?;
    if cols.iter().any(|c| c == column) {
        return Ok(());
    }
    conn.execute(
        &format!("ALTER TABLE {table} ADD COLUMN {column} {decl}"),
        [],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn migrate_result_schema(conn: &Connection) -> Result<(), String> {
    add_column_if_missing(conn, "session_results", "total_time_ms", "INTEGER")?;
    add_column_if_missing(conn, "session_results", "lap_count", "INTEGER")?;
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS session_entries (
            id TEXT PRIMARY KEY,
            result_id TEXT NOT NULL REFERENCES session_results(id) ON DELETE CASCADE,
            position INTEGER NOT NULL,
            driver_name TEXT NOT NULL,
            driver_surname TEXT NOT NULL,
            car_name TEXT,
            is_player INTEGER NOT NULL,
            best_time_ms INTEGER,
            total_time_ms INTEGER,
            lap_count INTEGER,
            diff_first_ms INTEGER
        );
        UPDATE rounds SET unlock_state = 'unlocked' WHERE unlock_state = 'locked';
        ",
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn migrate_campaign_skill_columns(conn: &Connection) -> Result<(), String> {
    let mut has_min = false;
    let mut has_max = false;
    let mut stmt = conn
        .prepare("PRAGMA table_info(campaigns)")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| r.get::<_, String>(1))
        .map_err(|e| e.to_string())?;
    for name in rows.flatten() {
        if name == "ai_skill_min" {
            has_min = true;
        }
        if name == "ai_skill_max" {
            has_max = true;
        }
    }
    let added = !has_min || !has_max;
    if !has_min {
        conn.execute(
            "ALTER TABLE campaigns ADD COLUMN ai_skill_min INTEGER NOT NULL DEFAULT 80",
            [],
        )
        .map_err(|e| e.to_string())?;
    }
    if !has_max {
        conn.execute(
            "ALTER TABLE campaigns ADD COLUMN ai_skill_max INTEGER NOT NULL DEFAULT 95",
            [],
        )
        .map_err(|e| e.to_string())?;
    }
    if added {
        conn.execute(
            "UPDATE campaigns
             SET ai_skill_min = MAX(0, MIN(100, ai_difficulty - 5)),
                 ai_skill_max = MAX(0, MIN(100, ai_difficulty + 5))",
            [],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn seed_catalogs(conn: &Connection) -> Result<(), String> {
    // Always upsert so existing installs pick up ACE roster updates.
    let cars = default_cars();
    for car in &cars {
        conn.execute(
            "INSERT INTO catalog_cars (id, name, class_name, country) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               class_name = excluded.class_name,
               country = excluded.country",
            params![car.id, car.name, car.class_name, car.country],
        )
        .map_err(|e| e.to_string())?;
    }

    let tracks = default_tracks();
    for track in &tracks {
        conn.execute(
            "INSERT INTO catalog_tracks (id, name, layout, country) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               layout = excluded.layout,
               country = excluded.country",
            params![track.id, track.name, track.layout, track.country],
        )
        .map_err(|e| e.to_string())?;
    }

    // Drop obsolete unreferenced catalog rows (placeholders like silverstone_*).
    let car_ids: Vec<String> = cars.iter().map(|c| c.id.clone()).collect();
    let car_placeholders = car_ids
        .iter()
        .map(|_| "?")
        .collect::<Vec<_>>()
        .join(", ");
    conn.execute(
        &format!(
            "DELETE FROM catalog_cars
             WHERE id NOT IN ({car_placeholders})
               AND id NOT IN (SELECT DISTINCT car_id FROM rounds)"
        ),
        rusqlite::params_from_iter(car_ids.iter()),
    )
    .map_err(|e| e.to_string())?;

    let track_ids: Vec<String> = tracks.iter().map(|t| t.id.clone()).collect();
    let track_placeholders = track_ids
        .iter()
        .map(|_| "?")
        .collect::<Vec<_>>()
        .join(", ");
    conn.execute(
        &format!(
            "DELETE FROM catalog_tracks
             WHERE id NOT IN ({track_placeholders})
               AND id NOT IN (SELECT DISTINCT track_id FROM rounds)"
        ),
        rusqlite::params_from_iter(track_ids.iter()),
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

pub fn list_cars(conn: &Connection) -> Result<Vec<CatalogCar>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name, class_name, country FROM catalog_cars ORDER BY name COLLATE NOCASE")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(CatalogCar {
                id: r.get(0)?,
                name: r.get(1)?,
                class_name: r.get(2)?,
                country: r.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

pub fn list_tracks(conn: &Connection) -> Result<Vec<CatalogTrack>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name, layout, country FROM catalog_tracks ORDER BY name COLLATE NOCASE, layout COLLATE NOCASE")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(CatalogTrack {
                id: r.get(0)?,
                name: r.get(1)?,
                layout: r.get(2)?,
                country: r.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

const CAMPAIGN_SELECT: &str = "
    SELECT id, name, practice_minutes, qualifying_minutes, race_laps, ai_difficulty,
           opponent_count, one_make, created_at, updated_at, ai_skill_min, ai_skill_max,
           COALESCE(favourite, 0),
           COALESCE(ended, 0),
           CASE
             WHEN COALESCE(ended, 0) != 0 THEN 1
             WHEN EXISTS (SELECT 1 FROM rounds r WHERE r.campaign_id = campaigns.id)
              AND NOT EXISTS (
                SELECT 1 FROM rounds r
                WHERE r.campaign_id = campaigns.id AND r.unlock_state != 'completed'
              )
             THEN 1 ELSE 0
           END
    FROM campaigns
";

fn map_campaign(r: &rusqlite::Row<'_>) -> rusqlite::Result<Campaign> {
    let ai_difficulty: i64 = r.get(5)?;
    let ai_skill_min: i64 = r.get(10).unwrap_or_else(|_| (ai_difficulty - 5).clamp(0, 100));
    let ai_skill_max: i64 = r.get(11).unwrap_or_else(|_| (ai_difficulty + 5).clamp(0, 100));
    Ok(Campaign {
        id: r.get(0)?,
        name: r.get(1)?,
        practice_minutes: r.get(2)?,
        qualifying_minutes: r.get(3)?,
        race_laps: r.get(4)?,
        ai_difficulty,
        ai_skill_min: ai_skill_min.min(ai_skill_max),
        ai_skill_max: ai_skill_max.max(ai_skill_min),
        opponent_count: r.get(6)?,
        one_make: r.get::<_, i64>(7)? != 0,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
        favourite: r.get::<_, i64>(12).unwrap_or(0) != 0,
        ended: r.get::<_, i64>(13).unwrap_or(0) != 0,
        completed: r.get::<_, i64>(14).unwrap_or(0) != 0,
    })
}

pub fn list_campaigns(conn: &Connection) -> Result<Vec<Campaign>, String> {
    let mut stmt = conn
        .prepare(&format!("{CAMPAIGN_SELECT} ORDER BY updated_at DESC"))
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], map_campaign)
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

pub fn get_campaign(conn: &Connection, id: &str) -> Result<Campaign, String> {
    conn.query_row(
        &format!("{CAMPAIGN_SELECT} WHERE id = ?1"),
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

    let mut skill_min = input.ai_skill_min.clamp(0, 100);
    let mut skill_max = input.ai_skill_max.clamp(0, 100);
    if skill_min == 0 && skill_max == 0 && input.ai_difficulty > 0 {
        skill_min = (input.ai_difficulty - 5).clamp(0, 100);
        skill_max = (input.ai_difficulty + 5).clamp(0, 100);
    }
    if skill_min > skill_max {
        std::mem::swap(&mut skill_min, &mut skill_max);
    }
    let ai_difficulty = ((skill_min + skill_max) / 2).clamp(0, 100);

    tx.execute(
        "INSERT INTO campaigns
         (id, name, practice_minutes, qualifying_minutes, race_laps, ai_difficulty,
          opponent_count, one_make, created_at, updated_at, ai_skill_min, ai_skill_max, favourite, ended)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, 0, 0)",
        params![
            id,
            input.name.trim(),
            input.practice_minutes,
            input.qualifying_minutes,
            input.race_laps,
            ai_difficulty,
            input.opponent_count.max(0),
            if input.one_make { 1 } else { 0 },
            now,
            now,
            skill_min,
            skill_max
        ],
    )
    .map_err(|e| e.to_string())?;

    for (index, seed) in input.rounds.iter().enumerate() {
        insert_round(
            &tx,
            &Uuid::new_v4().to_string(),
            &id,
            index as i64 + 1,
            seed,
            "unlocked",
        )?;
    }

    tx.commit().map_err(|e| e.to_string())?;
    get_campaign(conn, &id)
}

fn override_sql_values(
    draft: &RoundDraft,
) -> (
    i64,
    Option<i64>,
    Option<i64>,
    Option<i64>,
    Option<i64>,
    Option<i64>,
    Option<i64>,
    Option<i64>,
) {
    if !draft.customized {
        return (0, None, None, None, None, None, None, None);
    }
    let mut lo = draft.ai_skill_min.unwrap_or(80).clamp(0, 100);
    let mut hi = draft.ai_skill_max.unwrap_or(90).clamp(0, 100);
    if lo > hi {
        std::mem::swap(&mut lo, &mut hi);
    }
    (
        1,
        Some(draft.practice_minutes.unwrap_or(15).max(1)),
        Some(draft.qualifying_minutes.unwrap_or(10).max(1)),
        Some(draft.race_laps.unwrap_or(12).max(1)),
        Some(lo),
        Some(hi),
        Some(draft.opponent_count.unwrap_or(0).max(0)),
        Some(if draft.one_make.unwrap_or(true) { 1 } else { 0 }),
    )
}

fn insert_round(
    tx: &rusqlite::Transaction<'_>,
    id: &str,
    campaign_id: &str,
    round_index: i64,
    draft: &RoundDraft,
    unlock_state: &str,
) -> Result<(), String> {
    let (customized, practice, quali, laps, skill_min, skill_max, opponents, one_make) =
        override_sql_values(draft);
    tx.execute(
        "INSERT INTO rounds
         (id, campaign_id, round_index, track_id, car_id, unlock_state,
          customized, practice_minutes, qualifying_minutes, race_laps,
          ai_skill_min, ai_skill_max, opponent_count, one_make)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            id,
            campaign_id,
            round_index,
            draft.track_id,
            draft.car_id,
            unlock_state,
            customized,
            practice,
            quali,
            laps,
            skill_min,
            skill_max,
            opponents,
            one_make
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn update_round_fields(
    tx: &rusqlite::Transaction<'_>,
    round_id: &str,
    campaign_id: &str,
    round_index: i64,
    draft: &RoundDraft,
) -> Result<usize, String> {
    let (customized, practice, quali, laps, skill_min, skill_max, opponents, one_make) =
        override_sql_values(draft);
    tx.execute(
        "UPDATE rounds SET
            round_index = ?1,
            track_id = ?2,
            car_id = ?3,
            customized = ?4,
            practice_minutes = ?5,
            qualifying_minutes = ?6,
            race_laps = ?7,
            ai_skill_min = ?8,
            ai_skill_max = ?9,
            opponent_count = ?10,
            one_make = ?11
         WHERE id = ?12 AND campaign_id = ?13",
        params![
            round_index,
            draft.track_id,
            draft.car_id,
            customized,
            practice,
            quali,
            laps,
            skill_min,
            skill_max,
            opponents,
            one_make,
            round_id,
            campaign_id
        ],
    )
    .map_err(|e| e.to_string())
}

fn normalize_skill(min: i64, max: i64, difficulty: i64) -> (i64, i64, i64) {
    let mut skill_min = min.clamp(0, 100);
    let mut skill_max = max.clamp(0, 100);
    if skill_min == 0 && skill_max == 0 && difficulty > 0 {
        skill_min = (difficulty - 5).clamp(0, 100);
        skill_max = (difficulty + 5).clamp(0, 100);
    }
    if skill_min > skill_max {
        std::mem::swap(&mut skill_min, &mut skill_max);
    }
    let ai_difficulty = ((skill_min + skill_max) / 2).clamp(0, 100);
    (skill_min, skill_max, ai_difficulty)
}

pub fn update_campaign(conn: &Connection, input: UpdateCampaignInput) -> Result<Campaign, String> {
    if input.name.trim().is_empty() {
        return Err("Campaign name is required".into());
    }
    if input.rounds.is_empty() {
        return Err("Add at least one round".into());
    }
    let existing = list_rounds(conn, &input.id)?;
    get_campaign(conn, &input.id)?;

    let now = Utc::now().to_rfc3339();
    let (skill_min, skill_max, ai_difficulty) =
        normalize_skill(input.ai_skill_min, input.ai_skill_max, input.ai_difficulty);
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;

    tx.execute(
        "UPDATE campaigns SET
            name = ?1,
            practice_minutes = ?2,
            qualifying_minutes = ?3,
            race_laps = ?4,
            ai_difficulty = ?5,
            opponent_count = ?6,
            one_make = ?7,
            updated_at = ?8,
            ai_skill_min = ?9,
            ai_skill_max = ?10
         WHERE id = ?11",
        params![
            input.name.trim(),
            input.practice_minutes,
            input.qualifying_minutes,
            input.race_laps,
            ai_difficulty,
            input.opponent_count.max(0),
            if input.one_make { 1 } else { 0 },
            now,
            skill_min,
            skill_max,
            input.id
        ],
    )
    .map_err(|e| e.to_string())?;

    // Avoid UNIQUE(campaign_id, round_index) collisions while reordering.
    tx.execute(
        "UPDATE rounds SET round_index = round_index + 10000 WHERE campaign_id = ?1",
        params![input.id],
    )
    .map_err(|e| e.to_string())?;

    let mut keep_ids: Vec<String> = Vec::new();
    for (index, draft) in input.rounds.iter().enumerate() {
        let round_index = index as i64 + 1;
        if let Some(rid) = draft.id.as_ref().filter(|id| !id.is_empty()) {
            let n = update_round_fields(&tx, rid, &input.id, round_index, draft)?;
            if n == 0 {
                return Err(format!("Round {rid} does not belong to this campaign"));
            }
            keep_ids.push(rid.clone());
        } else {
            let id = Uuid::new_v4().to_string();
            insert_round(&tx, &id, &input.id, round_index, draft, "unlocked")?;
            keep_ids.push(id);
        }
    }

    let existing_ids: Vec<String> = existing.into_iter().map(|r| r.id).collect();
    for old_id in existing_ids {
        if !keep_ids.iter().any(|k| k == &old_id) {
            tx.execute("DELETE FROM rounds WHERE id = ?1", params![old_id])
                .map_err(|e| e.to_string())?;
        }
    }

    tx.commit().map_err(|e| e.to_string())?;
    get_campaign(conn, &input.id)
}

pub fn set_campaign_favourite(
    conn: &Connection,
    id: &str,
    favourite: bool,
) -> Result<Campaign, String> {
    conn.execute(
        "UPDATE campaigns SET favourite = ?1 WHERE id = ?2",
        params![if favourite { 1 } else { 0 }, id],
    )
    .map_err(|e| e.to_string())?;
    get_campaign(conn, id)
}

pub fn end_campaign(conn: &Connection, id: &str) -> Result<Campaign, String> {
    let now = Utc::now().to_rfc3339();
    let n = conn
        .execute(
            "UPDATE campaigns SET ended = 1, updated_at = ?1 WHERE id = ?2",
            params![now, id],
        )
        .map_err(|e| e.to_string())?;
    if n == 0 {
        return Err("Campaign not found".into());
    }
    get_campaign(conn, id)
}

pub fn start_campaign(conn: &Connection, source_id: &str) -> Result<Campaign, String> {
    let source = get_campaign(conn, source_id)?;
    if !source.completed {
        return Ok(source);
    }
    let rounds = list_rounds(conn, source_id)?;
    if rounds.is_empty() {
        return Err("Add at least one round before starting this campaign".into());
    }
    let now = Utc::now().to_rfc3339();
    let id = Uuid::new_v4().to_string();
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO campaigns
         (id, name, practice_minutes, qualifying_minutes, race_laps, ai_difficulty,
          opponent_count, one_make, created_at, updated_at, ai_skill_min, ai_skill_max,
          favourite, ended)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, 0, 0)",
        params![
            id,
            source.name,
            source.practice_minutes,
            source.qualifying_minutes,
            source.race_laps,
            source.ai_difficulty,
            source.opponent_count,
            if source.one_make { 1 } else { 0 },
            now,
            now,
            source.ai_skill_min,
            source.ai_skill_max
        ],
    )
    .map_err(|e| e.to_string())?;
    for round in rounds {
        let draft = RoundDraft {
            id: None,
            track_id: round.track_id,
            car_id: round.car_id,
            customized: round.customized,
            practice_minutes: round.practice_minutes,
            qualifying_minutes: round.qualifying_minutes,
            race_laps: round.race_laps,
            ai_skill_min: round.ai_skill_min,
            ai_skill_max: round.ai_skill_max,
            opponent_count: round.opponent_count,
            one_make: round.one_make,
        };
        insert_round(
            &tx,
            &Uuid::new_v4().to_string(),
            &id,
            round.round_index,
            &draft,
            "unlocked",
        )?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    get_campaign(conn, &id)
}

pub fn delete_campaign(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM campaigns WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

const ROUND_SELECT: &str = "
    SELECT r.id, r.campaign_id, r.round_index, r.track_id, r.car_id, r.unlock_state,
           t.name, t.layout, c.name, c.class_name,
           COALESCE(r.customized, 0),
           r.practice_minutes, r.qualifying_minutes, r.race_laps,
           r.ai_skill_min, r.ai_skill_max, r.opponent_count, r.one_make,
           (SELECT sr.position FROM session_results sr
             WHERE sr.round_id = r.id AND sr.session_type = 'race'
             ORDER BY sr.created_at DESC LIMIT 1),
           (SELECT sr.position FROM session_results sr
             WHERE sr.round_id = r.id AND sr.session_type = 'qualifying'
             ORDER BY sr.created_at DESC LIMIT 1),
           (SELECT sr.best_time_ms FROM session_results sr
             WHERE sr.round_id = r.id AND sr.session_type = 'practice'
             ORDER BY sr.created_at DESC LIMIT 1)
    FROM rounds r
    JOIN catalog_tracks t ON t.id = r.track_id
    JOIN catalog_cars c ON c.id = r.car_id
";

fn map_round(r: &rusqlite::Row<'_>) -> rusqlite::Result<Round> {
    let one_make: Option<i64> = r.get(17)?;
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
        customized: r.get::<_, i64>(10).unwrap_or(0) != 0,
        practice_minutes: r.get(11)?,
        qualifying_minutes: r.get(12)?,
        race_laps: r.get(13)?,
        ai_skill_min: r.get(14)?,
        ai_skill_max: r.get(15)?,
        opponent_count: r.get(16)?,
        one_make: one_make.map(|v| v != 0),
        race_position: r.get(18)?,
        qualifying_position: r.get(19)?,
        practice_best_ms: r.get(20)?,
    })
}

pub fn list_rounds(conn: &Connection, campaign_id: &str) -> Result<Vec<Round>, String> {
    let mut stmt = conn
        .prepare(&format!("{ROUND_SELECT} WHERE r.campaign_id = ?1 ORDER BY r.round_index ASC"))
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![campaign_id], map_round)
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

pub fn get_round(conn: &Connection, round_id: &str) -> Result<Round, String> {
    conn.query_row(
        &format!("{ROUND_SELECT} WHERE r.id = ?1"),
        params![round_id],
        map_round,
    )
    .map_err(|e| e.to_string())
}

pub fn get_round_detail(conn: &Connection, round_id: &str) -> Result<RoundDetail, String> {
    let round = get_round(conn, round_id)?;
    let mut stmt = conn
        .prepare(
            "SELECT id, round_id, session_type, best_time_ms, position, notes, raw_json, created_at,
                    total_time_ms, lap_count
             FROM session_results WHERE round_id = ?1 ORDER BY created_at ASC",
        )
        .map_err(|e| e.to_string())?;
    let results = stmt
        .query_map(params![round_id], |r| {
            Ok(SessionResult {
                id: r.get(0)?,
                round_id: r.get(1)?,
                session_type: r.get(2)?,
                best_time_ms: r.get(3)?,
                position: r.get(4)?,
                notes: r.get(5)?,
                raw_json: r.get(6)?,
                created_at: r.get(7)?,
                total_time_ms: r.get(8).ok(),
                lap_count: r.get(9).ok(),
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    let race_result_id = results
        .iter()
        .rev()
        .find(|r| r.session_type == "race")
        .map(|r| r.id.clone());

    let mut race_laps = Vec::new();
    if let Some(result_id) = race_result_id {
        let mut lap_stmt = conn
            .prepare(
                "SELECT id, result_id, lap_number, time_ms, valid
                 FROM race_laps WHERE result_id = ?1 ORDER BY lap_number ASC",
            )
            .map_err(|e| e.to_string())?;
        race_laps = lap_stmt
            .query_map(params![result_id], |r| {
                Ok(RaceLap {
                    id: r.get(0)?,
                    result_id: r.get(1)?,
                    lap_number: r.get(2)?,
                    time_ms: r.get(3)?,
                    valid: r.get::<_, i64>(4)? != 0,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
    }

    let mut entries = Vec::new();
    if !results.is_empty() {
        let ids = results
            .iter()
            .map(|r| format!("'{}'", r.id.replace('\'', "''")))
            .collect::<Vec<_>>()
            .join(",");
        let sql = format!(
            "SELECT id, result_id, position, driver_name, driver_surname, car_name, is_player,
                    best_time_ms, total_time_ms, lap_count, diff_first_ms
             FROM session_entries
             WHERE result_id IN ({ids})
             ORDER BY result_id, position ASC"
        );
        let mut entry_stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        entries = entry_stmt
            .query_map([], |r| {
                Ok(SessionEntry {
                    id: r.get(0)?,
                    result_id: r.get(1)?,
                    position: r.get(2)?,
                    driver_name: r.get(3)?,
                    driver_surname: r.get(4)?,
                    car_name: r.get(5)?,
                    is_player: r.get::<_, i64>(6)? != 0,
                    best_time_ms: r.get(7)?,
                    total_time_ms: r.get(8)?,
                    lap_count: r.get(9)?,
                    diff_first_ms: r.get(10)?,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
    }

    Ok(RoundDetail {
        round,
        results,
        entries,
        race_laps,
    })
}

pub fn set_round_unlock(
    conn: &Connection,
    round_id: &str,
    unlock_state: &str,
) -> Result<Round, String> {
    if !matches!(unlock_state, "locked" | "unlocked" | "completed") {
        return Err("Invalid unlock state".into());
    }
    conn.execute(
        "UPDATE rounds SET unlock_state = ?1 WHERE id = ?2",
        params![unlock_state, round_id],
    )
    .map_err(|e| e.to_string())?;
    get_round(conn, round_id)
}

pub fn force_unlock_round(conn: &Connection, round_id: &str) -> Result<Round, String> {
    let round = set_round_unlock(conn, round_id, "unlocked")?;
    conn.execute(
        "UPDATE rounds SET unlock_state = 'unlocked'
         WHERE campaign_id = ?1 AND round_index = ?2 AND unlock_state = 'locked'",
        params![round.campaign_id, round.round_index + 1],
    )
    .map_err(|e| e.to_string())?;
    Ok(round)
}

pub fn randomize_rounds(conn: &Connection, count: usize) -> Result<Vec<RoundSeed>, String> {
    if count == 0 {
        return Err("Choose at least one round".into());
    }
    let cars = list_cars(conn)?;
    let tracks = list_tracks(conn)?;
    if cars.is_empty() || tracks.is_empty() {
        return Err("Catalog is empty".into());
    }

    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    Utc::now().timestamp_nanos_opt().unwrap_or(0).hash(&mut hasher);
    let mut seed = hasher.finish();

    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let track = &tracks[(seed as usize) % tracks.len()];
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let car = &cars[(seed as usize) % cars.len()];
        out.push(RoundSeed {
            track_id: track.id.clone(),
            car_id: car.id.clone(),
        });
    }
    Ok(out)
}

pub fn save_manual_result(
    conn: &Connection,
    input: ManualResultInput,
) -> Result<RoundDetail, String> {
    if input.race_position < 1 {
        return Err("Race position must be at least 1".into());
    }

    let round = get_round(conn, &input.round_id)?;
    let now = Utc::now().to_rfc3339();
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;

    tx.execute(
        "DELETE FROM session_entries WHERE result_id IN
         (SELECT id FROM session_results WHERE round_id = ?1)",
        params![input.round_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "DELETE FROM race_laps WHERE result_id IN
         (SELECT id FROM session_results WHERE round_id = ?1)",
        params![input.round_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "DELETE FROM session_results WHERE round_id = ?1",
        params![input.round_id],
    )
    .map_err(|e| e.to_string())?;

    let race_best = input
        .race_laps
        .iter()
        .filter(|l| l.valid)
        .map(|l| l.time_ms)
        .min();
    let race_total: Option<i64> = if input.race_laps.is_empty() {
        None
    } else {
        Some(input.race_laps.iter().map(|l| l.time_ms).sum())
    };
    let race_lap_count = if input.race_laps.is_empty() {
        None
    } else {
        Some(input.race_laps.len() as i64)
    };

    insert_session(
        &tx,
        &input.round_id,
        "practice",
        input.practice_best_ms,
        None,
        None,
        None,
        None,
        &now,
    )?;
    insert_session(
        &tx,
        &input.round_id,
        "qualifying",
        input.qualifying_best_ms,
        None,
        None,
        None,
        None,
        &now,
    )?;
    let race_id = insert_session(
        &tx,
        &input.round_id,
        "race",
        race_best,
        race_total,
        race_lap_count,
        Some(input.race_position),
        None,
        &now,
    )?;

    for lap in &input.race_laps {
        tx.execute(
            "INSERT INTO race_laps (id, result_id, lap_number, time_ms, valid)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                Uuid::new_v4().to_string(),
                race_id,
                lap.lap_number,
                lap.time_ms,
                if lap.valid { 1 } else { 0 }
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.execute(
        "UPDATE rounds SET unlock_state = 'completed' WHERE id = ?1",
        params![input.round_id],
    )
    .map_err(|e| e.to_string())?;

    tx.execute(
        "UPDATE campaigns SET updated_at = ?1 WHERE id = ?2",
        params![now, round.campaign_id],
    )
    .map_err(|e| e.to_string())?;

    tx.commit().map_err(|e| e.to_string())?;
    get_round_detail(conn, &input.round_id)
}

fn insert_session(
    tx: &rusqlite::Transaction<'_>,
    round_id: &str,
    session_type: &str,
    best_time_ms: Option<i64>,
    total_time_ms: Option<i64>,
    lap_count: Option<i64>,
    position: Option<i64>,
    raw_json: Option<&str>,
    now: &str,
) -> Result<String, String> {
    let id = Uuid::new_v4().to_string();
    tx.execute(
        "INSERT INTO session_results
         (id, round_id, session_type, best_time_ms, total_time_ms, lap_count, position, notes, raw_json, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, ?8, ?9)",
        params![
            id,
            round_id,
            session_type,
            best_time_ms,
            total_time_ms,
            lap_count,
            position,
            raw_json,
            now
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(id)
}

fn insert_entries(
    tx: &rusqlite::Transaction<'_>,
    result_id: &str,
    entries: &[SessionEntryInput],
) -> Result<(), String> {
    for entry in entries {
        tx.execute(
            "INSERT INTO session_entries
             (id, result_id, position, driver_name, driver_surname, car_name, is_player,
              best_time_ms, total_time_ms, lap_count, diff_first_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                Uuid::new_v4().to_string(),
                result_id,
                entry.position,
                entry.driver_name,
                entry.driver_surname,
                entry.car_name,
                if entry.is_player { 1 } else { 0 },
                entry.best_time_ms,
                entry.total_time_ms,
                entry.lap_count,
                entry.diff_first_ms
            ],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn save_imported_sessions(
    conn: &Connection,
    round_id: &str,
    sessions: &[ImportedSessionInput],
) -> Result<RoundDetail, String> {
    let round = get_round(conn, round_id)?;
    let now = Utc::now().to_rfc3339();
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;

    tx.execute(
        "DELETE FROM session_entries WHERE result_id IN
         (SELECT id FROM session_results WHERE round_id = ?1)",
        params![round_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "DELETE FROM race_laps WHERE result_id IN
         (SELECT id FROM session_results WHERE round_id = ?1)",
        params![round_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "DELETE FROM session_results WHERE round_id = ?1",
        params![round_id],
    )
    .map_err(|e| e.to_string())?;

    for session in sessions {
        let result_id = insert_session(
            &tx,
            round_id,
            &session.session_type,
            session.best_time_ms,
            session.total_time_ms,
            session.lap_count,
            session.position,
            session.raw_json.as_deref(),
            &now,
        )?;
        insert_entries(&tx, &result_id, &session.entries)?;
    }

    tx.execute(
        "UPDATE rounds SET unlock_state = 'completed' WHERE id = ?1",
        params![round_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE campaigns SET updated_at = ?1 WHERE id = ?2",
        params![now, round.campaign_id],
    )
    .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    get_round_detail(conn, round_id)
}
