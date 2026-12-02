import type {
  Campaign,
  CatalogCar,
  CatalogTrack,
  CreateCampaignInput,
  Round,
} from "./types";

const CARS: CatalogCar[] = [
  { id: "ferrari_296_gt3", name: "Ferrari 296 GT3", class_name: "GT3" },
  { id: "porsche_992_gt3_r", name: "Porsche 992 GT3 R", class_name: "GT3" },
  { id: "bmw_m4_gt3", name: "BMW M4 GT3", class_name: "GT3" },
  { id: "mercedes_amg_gt3_evo", name: "Mercedes-AMG GT3 Evo", class_name: "GT3" },
  { id: "lamborghini_huracan_gt3_evo2", name: "Lamborghini Huracán GT3 Evo2", class_name: "GT3" },
  { id: "mclaren_720s_gt3_evo", name: "McLaren 720S GT3 Evo", class_name: "GT3" },
  { id: "audi_r8_lms_evo_ii", name: "Audi R8 LMS Evo II", class_name: "GT3" },
  { id: "ford_mustang_gt3", name: "Ford Mustang GT3", class_name: "GT3" },
  { id: "porsche_992_cup", name: "Porsche 992 Cup", class_name: "Cup" },
  { id: "bmw_m2_cs_racing", name: "BMW M2 CS Racing", class_name: "TCR" },
  { id: "abarth_500_assetto", name: "Abarth 500 Assetto Corse", class_name: "Touring" },
  { id: "mazda_mx5_nd", name: "Mazda MX-5 ND", class_name: "Road" },
  { id: "honda_s2000", name: "Honda S2000", class_name: "Road" },
  { id: "ferrari_488_challenge_evo", name: "Ferrari 488 Challenge Evo", class_name: "Challenge" },
  { id: "lotus_emira", name: "Lotus Emira", class_name: "Road" },
];

const TRACKS: CatalogTrack[] = [
  { id: "brands_hatch_gp", name: "Brands Hatch", layout: "GP" },
  { id: "brands_hatch_indy", name: "Brands Hatch", layout: "Indy" },
  { id: "monza_gp", name: "Monza", layout: "GP" },
  { id: "imola_gp", name: "Imola", layout: "GP" },
  { id: "spa_gp", name: "Spa-Francorchamps", layout: "GP" },
  { id: "nurburgring_gp", name: "Nürburgring", layout: "GP" },
  { id: "nurburgring_nordschleife", name: "Nürburgring", layout: "Nordschleife" },
  { id: "silverstone_gp", name: "Silverstone", layout: "GP" },
  { id: "silverstone_national", name: "Silverstone", layout: "National" },
  { id: "paul_ricard_gp", name: "Paul Ricard", layout: "GP" },
  { id: "barcelona_gp", name: "Barcelona", layout: "GP" },
  { id: "suzuka_gp", name: "Suzuka", layout: "GP" },
  { id: "laguna_seca", name: "Laguna Seca", layout: "Full" },
  { id: "watkins_glen_gp", name: "Watkins Glen", layout: "GP" },
  { id: "donington_gp", name: "Donington Park", layout: "GP" },
  { id: "oulton_park_intl", name: "Oulton Park", layout: "International" },
  { id: "snetterton_300", name: "Snetterton", layout: "300" },
  { id: "mugello_gp", name: "Mugello", layout: "GP" },
];

type Store = {
  campaigns: Campaign[];
  rounds: Round[];
};

const KEY = "ace-campaign-web-store";

function load(): Store {
  const raw = localStorage.getItem(KEY);
  if (!raw) return { campaigns: [], rounds: [] };
  return JSON.parse(raw) as Store;
}

function save(store: Store) {
  localStorage.setItem(KEY, JSON.stringify(store));
}

function uid() {
  return crypto.randomUUID();
}

function now() {
  return new Date().toISOString();
}

function enrichRound(r: Round): Round {
  const track = TRACKS.find((t) => t.id === r.track_id);
  const car = CARS.find((c) => c.id === r.car_id);
  return {
    ...r,
    track_name: track?.name,
    track_layout: track?.layout,
    car_name: car?.name,
    car_class: car?.class_name,
  };
}

export const webStore = {
  async handle(
    cmd: string,
    args?: Record<string, unknown>,
  ): Promise<unknown> {
    const store = load();
    switch (cmd) {
      case "list_cars":
        return CARS;
      case "list_tracks":
        return TRACKS;
      case "list_campaigns":
        return [...store.campaigns].sort((a, b) =>
          b.updated_at.localeCompare(a.updated_at),
        );
      case "get_campaign": {
        const c = store.campaigns.find((x) => x.id === args?.id);
        if (!c) throw new Error("Campaign not found");
        return c;
      }
      case "create_campaign": {
        const input = args?.input as CreateCampaignInput;
        const id = uid();
        const ts = now();
        const campaign: Campaign = {
          id,
          name: input.name.trim(),
          practice_minutes: input.practice_minutes,
          qualifying_minutes: input.qualifying_minutes,
          race_laps: input.race_laps,
          ai_difficulty: input.ai_difficulty,
          opponent_count: input.opponent_count,
          one_make: input.one_make,
          created_at: ts,
          updated_at: ts,
        };
        store.campaigns.push(campaign);
        input.rounds.forEach((seed, index) => {
          store.rounds.push({
            id: uid(),
            campaign_id: id,
            round_index: index + 1,
            track_id: seed.track_id,
            car_id: seed.car_id,
            unlock_state: index === 0 ? "unlocked" : "locked",
          });
        });
        save(store);
        return campaign;
      }
      case "delete_campaign": {
        const id = String(args?.id);
        store.campaigns = store.campaigns.filter((c) => c.id !== id);
        store.rounds = store.rounds.filter((r) => r.campaign_id !== id);
        save(store);
        return;
      }
      case "list_rounds": {
        const campaignId = String(args?.campaignId);
        return store.rounds
          .filter((r) => r.campaign_id === campaignId)
          .sort((a, b) => a.round_index - b.round_index)
          .map(enrichRound);
      }
      default:
        throw new Error(`Unknown command: ${cmd}`);
    }
  },
};
