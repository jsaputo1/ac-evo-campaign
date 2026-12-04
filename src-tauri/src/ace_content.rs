//! Official ACE track/layout tokens (from ACECM `events_practice.json`) and
//! car → `-load_single_car` model ids.

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AceTrackEvent {
    pub track: String,
    pub layout: String,
    pub event_name: String,
    pub track_length: i64,
    pub max_pit_slot: i64,
}

#[derive(Debug, Clone)]
pub struct AceTrackRef {
    pub event: AceTrackEvent,
    /// Race Weekend uses "{layout} Race" instead of Time Attack.
    pub race_event_name: String,
}

const EVENTS_JSON: &str = include_str!("../templates/events_practice.json");

pub fn all_track_events() -> Vec<AceTrackEvent> {
    #[derive(Deserialize)]
    struct Root {
        events: Vec<AceTrackEvent>,
    }
    serde_json::from_str::<Root>(EVENTS_JSON)
        .map(|r| r.events)
        .unwrap_or_default()
}

/// Resolve a catalog track id / name+layout to an ACE track event.
pub fn resolve_track(
    track_id: &str,
    track_name: Option<&str>,
    track_layout: Option<&str>,
) -> Result<AceTrackRef, String> {
    let events = all_track_events();
    let layout = track_layout.unwrap_or("");
    let name = track_name.unwrap_or("");

    // Prefer exact name+layout match against official ACE strings.
    if !name.is_empty() && !layout.is_empty() {
        if let Some(ev) = events
            .iter()
            .find(|e| e.track == name && e.layout == layout)
        {
            return Ok(wrap(ev.clone()));
        }
    }

    // Fall back: map our catalog ids to official events.
    if let Some(ev) = events.iter().find(|e| catalog_id_for(e) == track_id) {
        return Ok(wrap(ev.clone()));
    }

    // Helpful error with close matches.
    let hints: Vec<String> = events
        .iter()
        .filter(|e| {
            (!name.is_empty() && e.track.to_lowercase().contains(&name.to_lowercase()))
                || e.track.to_lowercase().contains(
                    &track_id
                        .split('_')
                        .next()
                        .unwrap_or(track_id)
                        .to_lowercase(),
                )
        })
        .take(6)
        .map(|e| format!("{}|{}", e.track, e.layout))
        .collect();

    let hint = if hints.is_empty() {
        String::new()
    } else {
        format!(" Close ACE tracks: {}.", hints.join(", "))
    };

    Err(format!(
        "Track is not a valid ACE layout: id={track_id}, name={name:?}, layout={layout:?}.{hint}"
    ))
}

fn wrap(event: AceTrackEvent) -> AceTrackRef {
    let race_event_name = if event.event_name.ends_with(" Time Attack") {
        event.event_name.replacen(" Time Attack", " Race", 1)
    } else {
        format!("{} Race", event.layout)
    };
    AceTrackRef {
        event,
        race_event_name,
    }
}

pub fn catalog_id_for(e: &AceTrackEvent) -> String {
    let mut t = e.track.to_lowercase();
    for (from, to) in [
        ("circuit of the americas", "cota"),
        ("circuit de spa francorchamps", "spa"),
        ("watkins glen international", "watkins_glen"),
        ("sebring international raceway", "sebring"),
        ("donington park", "donington"),
        ("fuji speedway", "fuji"),
        ("mount panorama", "mount_panorama"),
        ("red bull ring", "red_bull_ring"),
        ("road atlanta", "road_atlanta"),
        ("oulton park", "oulton_park"),
        ("paul ricard", "paul_ricard"),
        ("brands hatch", "brands_hatch"),
        ("laguna seca", "laguna_seca"),
    ] {
        if t == from {
            t = to.to_string();
            break;
        }
    }
    let t = t
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>();
    let t = t.trim_matches('_').to_string();
    let l = e
        .layout
        .to_lowercase()
        .replace("layout ", "")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>();
    let l = l.trim_matches('_').to_string();
    format!("{t}_{l}")
}

/// ACE content folder for `-load_single_car` (ks_...). Incomplete but growing.
pub fn resolve_car_model(car_id: &str, car_name: Option<&str>) -> Result<String, String> {
    if let Some(m) = known_car_model(car_id) {
        return Ok(m.to_string());
    }
    // Garage folders sometimes encode the model.
    if let Some(from_garage) = find_model_in_garage(car_id, car_name) {
        return Ok(from_garage);
    }
    Err(format!(
        "Car {:?} ({}) has no known ACE model id for -load_single_car. Track/session can still be written; pick the car in ACE garage, or we need to map this car.",
        car_name.unwrap_or(car_id),
        car_id
    ))
}

fn known_car_model(car_id: &str) -> Option<&'static str> {
    // Official ACE content folder ids (from game stock car list).
    Some(match car_id {
        "abarth_695_biposto" => "ks_abarth_695_biposto",
        "alfa_romeo_75_turbo_evoluzione" => "ks_alfa_romeo_75_turbo_evo",
        "alfa_romeo_giulia_gtam" => "ks_alfa_romeo_giulia_gtam",
        "alfa_romeo_giulia_sprint_gta" => "ks_alfa_romeo_giulia_gta_sprint",
        "alfa_romeo_junior_elettrica_veloce" => "ks_alfa_romeo_junior",
        "alpine_a110_s" => "ks_alpine_a110_s",
        "alpine_a290_beta" => "ks_alpine_a290_b",
        "audi_r8_lms_gt2" => "ks_audi_r8_lms_gt2",
        "audi_r8_lms_gt3_evo_ii" => "ks_audi_r8_lms_gt3_evo_2",
        "audi_r8_lms_gt4_evo" => "ks_audi_r8_lms_gt4_evo",
        "audi_r8_v10_performance_quattro" => "ks_audi_r8_v10_performance",
        "audi_rs3_sportback" => "ks_audi_rs_3_sportback",
        "audi_rs6_avant" => "ks_audi_rs_6_avant",
        "audi_sport_quattro" => "ks_audi_sport_quattro",
        "bmw_m2_coupe_g87" => "ks_bmw_m2_coupe",
        "bmw_m2_cs_racing" => "ks_bmw_m2_cs_racing",
        "bmw_m3_e46_csl" => "ks_bmw_m3_e46_csl",
        "bmw_m3_sport_evo_e30" => "ks_bmw_m3_e30_evo_iii",
        "bmw_m4_csl_g82" => "ks_bmw_m4_csl",
        "bmw_m4_gt3_evo" => "ks_bmw_m4_gt3",
        "bmw_m8_competition" => "ks_bmw_m8_competition",
        "caterham_485_csr" => "ks_caterham_485_csr",
        "caterham_academy" => "ks_caterham_academy",
        "chevrolet_camaro_zl1" => "ks_chevrolet_camaro_zl1",
        "dallara_exp" => "ks_dallara_exp",
        "dallara_stradale" => "ks_dallara_stradale_coupe",
        "ferrari_288_gto" => "ks_ferrari_288_gto",
        "ferrari_296_gt3" => "ks_ferrari_296_gt3",
        "ferrari_296_gtb" => "ks_ferrari_296_gtb",
        "ferrari_488_challenge_evo" => "ks_ferrari_488_challenge_evo",
        "ferrari_daytona_sp3" => "ks_ferrari_daytona_sp3",
        "ferrari_f2004" => "ks_ferrari_f2004",
        "ferrari_f40_lm" => "ks_ferrari_f40_lm",
        "ferrari_sf25" => "ks_ferrari_sf_25",
        "ford_escort_rs_cosworth" => "ks_ford_escort_rs_cosworth",
        "ford_mustang_gt3" => "ks_ford_mustang_gt3",
        "honda_nsx_r" => "ks_honda_nsx_r",
        "honda_s2000" => "ks_honda_s2000_ap1",
        "hyundai_i30_n" => "ks_hyundai_i30_n_hb",
        "ktm_xbow_gt2" => "ks_ktm_x_bow_gt2",
        "ktm_xbow_gt4" => "ks_ktm_x_bow_gt4",
        "lamborghini_countach" => "ks_lamborghini_countach",
        "lamborghini_huracan_sto" => "ks_lamborghini_huracan_sto",
        "lamborghini_huracan_super_trofeo_evo2" => "ks_lamborghini_huracan_st_evo2",
        "lancia_delta_hf_integrale_evo2" => "ks_lancia_delta_hf_integrale_evo_ii",
        "lotus_emira" => "ks_lotus_emira",
        "lotus_exige_v6_cup" => "ks_lotus_exige_v6_cup",
        "maserati_gt2" => "ks_maserati_mc20_gt2",
        "mazda_mx5_na" => "ks_mazda_mx5_na",
        "mazda_mx5_nd_cup" => "ks_mazda_mx5_nd_cup",
        "mazda_rx7_fd_spirit_r" => "ks_mazda_rx7_fd",
        "mercedes_190e_amg_evo_ii" => "ks_mercedes_190e_evo_ii",
        "mercedes_amg_gt2" => "ks_mercedes_amg_gt2",
        "mini_john_cooper_s_mk_vi" => "ks_mini_jcs_1990",
        "nissan_datsun_240z" => "ks_datsun_240z_fairlady",
        "nissan_datsun_240z_tuned" => "ks_datsun_240z_fairlady",
        "peugeot_205_t16" => "ks_peugeot_205_t16",
        "porsche_718_cayman_gt4_clubsport" => "ks_porsche_718_cayman_gt4_cs_mr",
        "porsche_718_cayman_gt4_rs" => "ks_porsche_718_cayman_gt4_rs",
        "porsche_911_992_gt3_rs" => "ks_porsche_992_gt3_rs",
        "porsche_911_gt3_cup_992" => "ks_porsche_992_gt3_cup",
        "porsche_911_turbo_964" => "ks_porsche_964_turbo_3_6",
        "porsche_935" => "ks_porsche_935",
        "porsche_991_gt2_rs_clubsport_evo" => "ks_porsche_991ii_gt2_rs_clubsport_evo",
        "porsche_992_gt3_r_rennsport" => "ks_porsche_992_gt3_r_rennsport",
        "renault_5_gt_turbo" => "ks_renault_5_gt_turbo",
        "toyota_ae86" => "ks_toyota_ae86_sprinter_trueno",
        "toyota_ae86_tuned" => "ks_toyota_ae86_sprinter_trueno",
        "toyota_gr86" => "ks_toyota_gr86",
        "toyota_supra_turbo_rz" => "ks_toyota_supra_mkiv",
        "toyota_supra_turbo_rz_drift" => "ks_toyota_supra_mkiv",
        "volkswagen_golf_8_gti_clubsport" => "ks_volkswagen_golf_gti_mk8",
        "volkswagen_golf_8_r" => "ks_volkswagen_golf_r_mk8",
        "volkswagen_golf_gti_mk1" => "ks_volkswagen_golf_gti_mk1",
        _ => return None,
    })
}

fn find_model_in_garage(car_id: &str, _car_name: Option<&str>) -> Option<String> {
    let base = dirs::home_dir()?.join("Saved Games").join("ACE").join("ProfileData");
    if !base.is_dir() {
        return None;
    }
    let tokens: Vec<&str> = car_id.split('_').filter(|t| t.len() > 2).collect();
    for entry in std::fs::read_dir(base).ok()?.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        for file in std::fs::read_dir(path).ok()?.flatten() {
            let fname = file.file_name().to_string_lossy().to_string();
            let Some(model) = capture_garage_model(&fname) else {
                continue;
            };
            if tokens.len() >= 2 && tokens.iter().all(|t| model.contains(t)) {
                return Some(model);
            }
        }
    }
    None
}

fn capture_garage_model(filename: &str) -> Option<String> {
    // ks_porsche_718_cayman_gt4_cs_mr_401df49a-....carfinalstatewithconsumable
    if !filename.starts_with("ks_") {
        return None;
    }
    let rest = filename.strip_prefix("ks_")?;
    // split on _{8hex}-
    let bytes = rest.as_bytes();
    for i in 0..bytes.len().saturating_sub(9) {
        if bytes[i] == b'_'
            && bytes[i + 1..i + 9].iter().all(|b| b.is_ascii_hexdigit())
            && bytes.get(i + 9) == Some(&b'-')
        {
            return Some(format!("ks_{}", &rest[..i]));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watkins_glen_resolves() {
        let t = resolve_track(
            "watkins_glen_gp",
            Some("Watkins Glen International"),
            Some("GP"),
        )
        .unwrap();
        assert_eq!(t.event.track, "Watkins Glen International");
        assert_eq!(t.event.layout, "GP");
        assert_eq!(t.event.track_length, 5435);
        assert_eq!(t.race_event_name, "GP Race");
    }

    #[test]
    fn brands_hatch_resolves() {
        let t = resolve_track("brands_hatch_gp", Some("Brands Hatch"), Some("GP")).unwrap();
        assert_eq!(t.event.track_length, 3916);
        assert_eq!(t.race_event_name, "GP Race");
    }

    #[test]
    fn bad_track_errors() {
        let err = resolve_track("silverstone_gp", Some("Silverstone"), Some("GP")).unwrap_err();
        assert!(err.contains("not a valid ACE layout"));
    }

    #[test]
    fn bmw_m2_coupe_maps() {
        let m = resolve_car_model("bmw_m2_coupe_g87", Some("BMW M2 Coupe (G87)")).unwrap();
        assert_eq!(m, "ks_bmw_m2_coupe");
    }

    #[test]
    fn every_official_event_has_stable_catalog_id() {
        let events = all_track_events();
        assert_eq!(events.len(), 36);
        let mut ids = std::collections::BTreeSet::new();
        for e in &events {
            let id = catalog_id_for(e);
            assert!(ids.insert(id.clone()), "duplicate catalog id {id}");
            let resolved = resolve_track(&id, Some(&e.track), Some(&e.layout)).unwrap();
            assert_eq!(resolved.event.track, e.track);
            assert_eq!(resolved.event.layout, e.layout);
        }
    }
}
