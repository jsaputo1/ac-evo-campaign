use crate::ace_content::{self, catalog_id_for};
use crate::models::{CatalogCar, CatalogTrack};

/// ACE Early Access 0.9 roster (display names aligned with session results / SOLOX).
pub fn default_cars() -> Vec<CatalogCar> {
    let mut cars = Vec::with_capacity(75);
    cars.extend([
        car("alfa_romeo_giulia_sprint_gta", "Alfa Romeo Giulia Sprint GTA", "Historic"),
        car("audi_r8_lms_gt2", "Audi R8 LMS GT2", "GT2"),
        car("audi_r8_lms_gt3_evo_ii", "Audi R8 LMS GT3 Evo II", "GT3"),
        car("audi_r8_lms_gt4_evo", "Audi R8 LMS GT4 Evo", "GT4"),
        car("bmw_m2_cs_racing", "BMW M2 CS Racing", "Cup"),
        car("bmw_m4_gt3_evo", "BMW M4 GT3 EVO", "GT3"),
        car("caterham_academy", "Caterham Academy", "Cup"),
        car("ferrari_296_gt3", "Ferrari 296 GT3", "GT3"),
        car("ferrari_488_challenge_evo", "Ferrari 488 Challenge Evo", "Challenge"),
        car("ferrari_f2004", "Ferrari F2004", "Formula"),
        car("ferrari_f40_lm", "Ferrari F40 LM", "Historic"),
        car("ferrari_sf25", "Ferrari SF-25", "Formula"),
        car("ford_mustang_gt3", "Ford Mustang GT3", "GT3"),
        car("ktm_xbow_gt2", "KTM X-Bow GT2", "GT2"),
        car("ktm_xbow_gt4", "KTM X-Bow GT4", "GT4"),
        car(
            "lamborghini_huracan_super_trofeo_evo2",
            "Lamborghini Huracán Super Trofeo EVO2",
            "Challenge",
        ),
        car("maserati_gt2", "Maserati GT2", "GT2"),
        car("mazda_mx5_nd_cup", "Mazda MX-5 ND Cup", "Cup"),
        car("mercedes_amg_gt2", "Mercedes-AMG GT2", "GT2"),
        car(
            "porsche_718_cayman_gt4_clubsport",
            "Porsche 718 Cayman GT4 Clubsport",
            "GT4",
        ),
        car("porsche_911_gt3_cup_992", "Porsche 911 GT3 Cup (992)", "Cup"),
        car("porsche_935", "Porsche 935", "GT2"),
        car(
            "porsche_991_gt2_rs_clubsport_evo",
            "Porsche 991II GT2 RS Clubsport Evo",
            "GT2",
        ),
        car(
            "porsche_992_gt3_r_rennsport",
            "Porsche 911 GT3 R Rennsport (992)",
            "GT3",
        ),
    ]);
    cars.extend([
        car("abarth_695_biposto", "Abarth 695 Biposto", "Road"),
        car(
            "alfa_romeo_75_turbo_evoluzione",
            "Alfa Romeo 75 1.8 Turbo Evoluzione",
            "Road",
        ),
        car("alfa_romeo_giulia_gtam", "Alfa Romeo Giulia GTAm", "Road"),
        car(
            "alfa_romeo_junior_elettrica_veloce",
            "Alfa Romeo Junior Elettrica Veloce",
            "Road",
        ),
        car("alpine_a110_s", "Alpine A110 S", "Road"),
        car("alpine_a290_beta", "Alpine A290_β", "Road"),
        car(
            "audi_r8_v10_performance_quattro",
            "Audi R8 V10 performance quattro",
            "Road",
        ),
        car("audi_rs3_sportback", "Audi RS 3 Sportback", "Road"),
        car("audi_rs6_avant", "Audi RS 6 Avant", "Road"),
        car("audi_sport_quattro", "Audi Sport quattro", "Road"),
        car("bmw_m2_coupe_g87", "BMW M2 Coupe (G87)", "Road"),
        car("bmw_m3_e46_csl", "BMW M3 E46 CSL", "Road"),
        car("bmw_m3_sport_evo_e30", "BMW M3 Sport Evo (E30)", "Road"),
        car("bmw_m4_csl_g82", "BMW M4 CSL G82", "Road"),
        car("bmw_m8_competition", "BMW M8 Competition", "Road"),
        car("caterham_485_csr", "Caterham 485 CSR", "Road"),
        car("chevrolet_camaro_zl1", "Chevrolet Camaro ZL1", "Road"),
        car("dallara_exp", "Dallara EXP", "Road"),
        car("dallara_stradale", "Dallara Stradale", "Road"),
        car("ferrari_288_gto", "Ferrari 288 GTO", "Road"),
        car("ferrari_296_gtb", "Ferrari 296 GTB", "Road"),
        car("ferrari_daytona_sp3", "Ferrari Daytona SP3", "Road"),
        car("ford_escort_rs_cosworth", "Ford Escort RS Cosworth", "Road"),
        car("honda_nsx_r", "Honda NSX-R", "Road"),
        car("honda_s2000", "Honda S-2000", "Road"),
        car("hyundai_i30_n", "Hyundai i30 N Hatchback", "Road"),
        car("lamborghini_countach", "Lamborghini Countach", "Road"),
        car("lamborghini_huracan_sto", "Lamborghini Huracán STO", "Road"),
        car(
            "lancia_delta_hf_integrale_evo2",
            "Lancia Delta HF Integrale Evoluzione II",
            "Road",
        ),
        car("lotus_emira", "Lotus Emira", "Road"),
        car("lotus_exige_v6_cup", "Lotus Exige V6 Cup", "Road"),
        car("mazda_mx5_na", "Mazda MX-5 NA", "Road"),
        car(
            "mazda_rx7_fd_spirit_r",
            "Mazda RX-7 FD Spirit R (Type A)",
            "Road",
        ),
        car(
            "mercedes_190e_amg_evo_ii",
            "Mercedes-Benz 190E AMG 2.5-16 Evo II",
            "Road",
        ),
        car("mini_john_cooper_s_mk_vi", "Mini John Cooper S Mk VI", "Road"),
        car("nissan_datsun_240z", "Nissan Datsun 240Z (S30)", "Road"),
        car(
            "nissan_datsun_240z_tuned",
            "Nissan Datsun 240Z (S30) Tuned",
            "Road",
        ),
        car("peugeot_205_t16", "Peugeot 205 T16", "Road"),
        car("porsche_718_cayman_gt4_rs", "Porsche 718 Cayman GT4 RS", "Road"),
        car("porsche_911_992_gt3_rs", "Porsche 911 (992) GT3 RS", "Road"),
        car("porsche_911_turbo_964", "Porsche 911 Turbo 3.6 (964)", "Road"),
        car("renault_5_gt_turbo", "Renault 5 GT Turbo", "Road"),
        car("toyota_ae86", "Toyota AE86", "Road"),
        car("toyota_ae86_tuned", "Toyota AE86 Tuned", "Road"),
        car("toyota_gr86", "Toyota GR86", "Road"),
        car("toyota_supra_turbo_rz", "Toyota Supra Turbo RZ", "Road"),
        car(
            "toyota_supra_turbo_rz_drift",
            "Toyota Supra Turbo RZ V2 DRIFT",
            "Road",
        ),
        car(
            "volkswagen_golf_8_gti_clubsport",
            "Volkswagen Golf 8 GTI Clubsport",
            "Road",
        ),
        car("volkswagen_golf_8_r", "Volkswagen Golf 8 R", "Road"),
        car("volkswagen_golf_gti_mk1", "Volkswagen Golf GTI MK1", "Road"),
    ]);
    cars
}

/// Official ACE track/layout list (exact in-game names).
pub fn default_tracks() -> Vec<CatalogTrack> {
    ace_content::all_track_events()
        .into_iter()
        .map(|e| CatalogTrack {
            id: catalog_id_for(&e),
            name: e.track.clone(),
            layout: e.layout,
            country: track_country(&e.track).to_string(),
        })
        .collect()
}

fn car(id: &str, name: &str, class_name: &str) -> CatalogCar {
    CatalogCar {
        id: id.to_string(),
        name: name.to_string(),
        class_name: class_name.to_string(),
        country: car_country(id).to_string(),
    }
}

fn car_country(id: &str) -> &'static str {
    const RULES: &[(&str, &str)] = &[
        ("abarth", "IT"),
        ("alfa_romeo", "IT"),
        ("alpine", "FR"),
        ("audi", "DE"),
        ("bmw", "DE"),
        ("caterham", "GB"),
        ("chevrolet", "US"),
        ("dallara", "IT"),
        ("ferrari", "IT"),
        ("ford", "US"),
        ("honda", "JP"),
        ("hyundai", "KR"),
        ("ktm", "AT"),
        ("lamborghini", "IT"),
        ("lancia", "IT"),
        ("lotus", "GB"),
        ("maserati", "IT"),
        ("mazda", "JP"),
        ("mercedes", "DE"),
        ("mini", "GB"),
        ("nissan", "JP"),
        ("peugeot", "FR"),
        ("porsche", "DE"),
        ("renault", "FR"),
        ("toyota", "JP"),
        ("volkswagen", "DE"),
    ];
    for (prefix, code) in RULES {
        if id.starts_with(prefix) {
            return code;
        }
    }
    "UN"
}

fn track_country(name: &str) -> &'static str {
    match name {
        "Brands Hatch" | "Donington Park" | "Oulton Park" => "GB",
        "Circuit Of The Americas"
        | "Laguna Seca"
        | "Road Atlanta"
        | "Sebring International Raceway"
        | "Watkins Glen International" => "US",
        "Circuit de Spa Francorchamps" => "BE",
        "Fuji Speedway" | "Suzuka" => "JP",
        "Imola" | "Monza" => "IT",
        "Kyalami" => "ZA",
        "Mount Panorama" => "AU",
        "Nurburgring" => "DE",
        "Paul Ricard" => "FR",
        "Red Bull Ring" => "AT",
        _ => "UN",
    }
}
