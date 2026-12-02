use crate::models::{CatalogCar, CatalogTrack};

pub fn default_cars() -> Vec<CatalogCar> {
    vec![
        car("ferrari_296_gt3", "Ferrari 296 GT3", "GT3"),
        car("porsche_992_gt3_r", "Porsche 992 GT3 R", "GT3"),
        car("bmw_m4_gt3", "BMW M4 GT3", "GT3"),
        car("mercedes_amg_gt3_evo", "Mercedes-AMG GT3 Evo", "GT3"),
        car("lamborghini_huracan_gt3_evo2", "Lamborghini Huracán GT3 Evo2", "GT3"),
        car("mclaren_720s_gt3_evo", "McLaren 720S GT3 Evo", "GT3"),
        car("audi_r8_lms_evo_ii", "Audi R8 LMS Evo II", "GT3"),
        car("ford_mustang_gt3", "Ford Mustang GT3", "GT3"),
        car("porsche_992_cup", "Porsche 992 Cup", "Cup"),
        car("bmw_m2_cs_racing", "BMW M2 CS Racing", "TCR"),
        car("abarth_500_assetto", "Abarth 500 Assetto Corse", "Touring"),
        car("mazda_mx5_nd", "Mazda MX-5 ND", "Road"),
        car("honda_s2000", "Honda S2000", "Road"),
        car("ferrari_488_challenge_evo", "Ferrari 488 Challenge Evo", "Challenge"),
        car("lotus_emira", "Lotus Emira", "Road"),
    ]
}

pub fn default_tracks() -> Vec<CatalogTrack> {
    vec![
        track("brands_hatch_gp", "Brands Hatch", "GP"),
        track("brands_hatch_indy", "Brands Hatch", "Indy"),
        track("monza_gp", "Monza", "GP"),
        track("imola_gp", "Imola", "GP"),
        track("spa_gp", "Spa-Francorchamps", "GP"),
        track("nurburgring_gp", "Nürburgring", "GP"),
        track("nurburgring_nordschleife", "Nürburgring", "Nordschleife"),
        track("silverstone_gp", "Silverstone", "GP"),
        track("silverstone_national", "Silverstone", "National"),
        track("paul_ricard_gp", "Paul Ricard", "GP"),
        track("barcelona_gp", "Barcelona", "GP"),
        track("suzuka_gp", "Suzuka", "GP"),
        track("laguna_seca", "Laguna Seca", "Full"),
        track("watkins_glen_gp", "Watkins Glen", "GP"),
        track("donington_gp", "Donington Park", "GP"),
        track("oulton_park_intl", "Oulton Park", "International"),
        track("snetterton_300", "Snetterton", "300"),
        track("mugello_gp", "Mugello", "GP"),
    ]
}

fn car(id: &str, name: &str, class_name: &str) -> CatalogCar {
    CatalogCar {
        id: id.to_string(),
        name: name.to_string(),
        class_name: class_name.to_string(),
    }
}

fn track(id: &str, name: &str, layout: &str) -> CatalogTrack {
    CatalogTrack {
        id: id.to_string(),
        name: name.to_string(),
        layout: layout.to_string(),
    }
}
