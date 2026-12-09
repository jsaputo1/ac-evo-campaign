import type {
  Campaign,
  CatalogCar,
  CatalogTrack,
  CreateCampaignInput,
  ManualResultInput,
  UpdateCampaignInput,
  RaceLap,
  Round,
  RoundDetail,
  RoundSettingsDraft,
  SessionEntry,
  SessionResult,
} from "./types";
import carsJson from "../catalog/cars.json";
import tracksJson from "../catalog/tracks.json";

const CARS = carsJson as CatalogCar[];
const TRACKS = tracksJson as CatalogTrack[];

type Store = {
  campaigns: Campaign[];
  rounds: Round[];
  results: SessionResult[];
  entries: SessionEntry[];
  laps: RaceLap[];
};

const KEY = "ace-campaign-web-store-v3";

function load(): Store {
  const raw = localStorage.getItem(KEY);
  if (!raw) {
    return { campaigns: [], rounds: [], results: [], entries: [], laps: [] };
  }
  const parsed = JSON.parse(raw) as Partial<Store>;
  return {
    campaigns: parsed.campaigns ?? [],
    rounds: parsed.rounds ?? [],
    results: parsed.results ?? [],
    entries: parsed.entries ?? [],
    laps: parsed.laps ?? [],
  };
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

function withFlags(store: Store, campaign: Campaign): Campaign {
  const rounds = store.rounds.filter((r) => r.campaign_id === campaign.id);
  return {
    ...campaign,
    favourite: Boolean(campaign.favourite),
    ended: Boolean(campaign.ended),
    completed:
      Boolean(campaign.ended) ||
      (rounds.length > 0 &&
        rounds.every((r) => r.unlock_state === "completed")),
  };
}

function latestResult(
  store: Store,
  roundId: string,
  sessionType: SessionResult["session_type"],
): SessionResult | undefined {
  return [...store.results]
    .reverse()
    .find((r) => r.round_id === roundId && r.session_type === sessionType);
}

function applyRoundSettings(round: Round, draft: RoundSettingsDraft) {
  const customized = Boolean(draft.customized);
  round.customized = customized;
  if (!customized) {
    round.practice_minutes = null;
    round.qualifying_minutes = null;
    round.race_laps = null;
    round.ai_skill_min = null;
    round.ai_skill_max = null;
    round.opponent_count = null;
    round.one_make = null;
    return;
  }
  round.practice_minutes = draft.practice_minutes ?? null;
  round.qualifying_minutes = draft.qualifying_minutes ?? null;
  round.race_laps = draft.race_laps ?? null;
  round.ai_skill_min = draft.ai_skill_min ?? null;
  round.ai_skill_max = draft.ai_skill_max ?? null;
  round.opponent_count = draft.opponent_count ?? null;
  round.one_make = draft.one_make ?? null;
}

function enrichRound(store: Store, r: Round): Round {
  const track = TRACKS.find((t) => t.id === r.track_id);
  const car = CARS.find((c) => c.id === r.car_id);
  const race = latestResult(store, r.id, "race");
  const quali = latestResult(store, r.id, "qualifying");
  const practice = latestResult(store, r.id, "practice");
  return {
    ...r,
    track_name: track?.name,
    track_layout: track?.layout,
    car_name: car?.name,
    car_class: car?.class_name,
    race_position: race?.position ?? null,
    qualifying_position: quali?.position ?? null,
    practice_best_ms: practice?.best_time_ms ?? null,
  };
}

function buildRoundDetail(store: Store, roundId: string): RoundDetail {
  const round = store.rounds.find((r) => r.id === roundId);
  if (!round) throw new Error("Round not found");
  const results = store.results.filter((r) => r.round_id === roundId);
  const race = [...results].reverse().find((r) => r.session_type === "race");
  const race_laps = race
    ? store.laps
        .filter((l) => l.result_id === race.id)
        .sort((a, b) => a.lap_number - b.lap_number)
    : [];
  const entries = results.flatMap((r) =>
    store.entries.filter((e) => e.result_id === r.id),
  );
  return { round: enrichRound(store, round), results, entries, race_laps };
}

export const webStore = {
  async handle(
    cmd: string,
    args?: Record<string, unknown>,
  ): Promise<unknown> {
    const store = load();
    switch (cmd) {
      case "list_cars":
        return [...CARS].sort((a, b) => a.name.localeCompare(b.name));
      case "list_tracks":
        return [...TRACKS].sort(
          (a, b) =>
            a.name.localeCompare(b.name) || a.layout.localeCompare(b.layout),
        );
      case "list_campaigns":
        return [...store.campaigns]
          .sort((a, b) => b.updated_at.localeCompare(a.updated_at))
          .map((c) => withFlags(store, c));
      case "get_campaign": {
        const c = store.campaigns.find((x) => x.id === args?.id);
        if (!c) throw new Error("Campaign not found");
        return withFlags(store, c);
      }
      case "create_campaign": {
        const input = args?.input as CreateCampaignInput;
        const id = uid();
        const ts = now();
        let skillMin = Math.max(0, Math.min(100, input.ai_skill_min ?? 0));
        let skillMax = Math.max(0, Math.min(100, input.ai_skill_max ?? 0));
        if (skillMin === 0 && skillMax === 0 && input.ai_difficulty > 0) {
          skillMin = Math.max(0, input.ai_difficulty - 5);
          skillMax = Math.min(100, input.ai_difficulty + 5);
        }
        if (skillMin > skillMax) {
          const t = skillMin;
          skillMin = skillMax;
          skillMax = t;
        }
        const campaign: Campaign = {
          id,
          name: input.name.trim(),
          practice_minutes: input.practice_minutes,
          qualifying_minutes: input.qualifying_minutes,
          race_laps: input.race_laps,
          ai_difficulty: Math.round((skillMin + skillMax) / 2),
          ai_skill_min: skillMin,
          ai_skill_max: skillMax,
          opponent_count: input.opponent_count,
          one_make: input.one_make,
          favourite: false,
          ended: false,
          completed: false,
          created_at: ts,
          updated_at: ts,
        };
        store.campaigns.push(campaign);
        input.rounds.forEach((seed, index) => {
          const round: Round = {
            id: uid(),
            campaign_id: id,
            round_index: index + 1,
            track_id: seed.track_id,
            car_id: seed.car_id,
            unlock_state: "unlocked",
          };
          applyRoundSettings(round, seed);
          store.rounds.push(round);
        });
        save(store);
        return withFlags(store, campaign);
      }
      case "update_campaign": {
        const input = args?.input as UpdateCampaignInput;
        const campaign = store.campaigns.find((c) => c.id === input.id);
        if (!campaign) throw new Error("Campaign not found");
        if (!input.name.trim()) throw new Error("Campaign name is required");
        if (!input.rounds.length) throw new Error("Add at least one round");
        let skillMin = Math.max(0, Math.min(100, input.ai_skill_min ?? 0));
        let skillMax = Math.max(0, Math.min(100, input.ai_skill_max ?? 0));
        if (skillMin === 0 && skillMax === 0 && input.ai_difficulty > 0) {
          skillMin = Math.max(0, input.ai_difficulty - 5);
          skillMax = Math.min(100, input.ai_difficulty + 5);
        }
        if (skillMin > skillMax) {
          const t = skillMin;
          skillMin = skillMax;
          skillMax = t;
        }
        campaign.name = input.name.trim();
        campaign.practice_minutes = input.practice_minutes;
        campaign.qualifying_minutes = input.qualifying_minutes;
        campaign.race_laps = input.race_laps;
        campaign.ai_difficulty = Math.round((skillMin + skillMax) / 2);
        campaign.ai_skill_min = skillMin;
        campaign.ai_skill_max = skillMax;
        campaign.opponent_count = input.opponent_count;
        campaign.one_make = input.one_make;
        campaign.updated_at = now();

        const keepIds: string[] = [];
        input.rounds.forEach((draft, index) => {
          if (draft.id) {
            const round = store.rounds.find(
              (r) => r.id === draft.id && r.campaign_id === input.id,
            );
            if (!round) {
              throw new Error(`Round ${draft.id} does not belong to this campaign`);
            }
            round.round_index = index + 1;
            round.track_id = draft.track_id;
            round.car_id = draft.car_id;
            applyRoundSettings(round, draft);
            keepIds.push(round.id);
          } else {
            const id = uid();
            const round: Round = {
              id,
              campaign_id: input.id,
              round_index: index + 1,
              track_id: draft.track_id,
              car_id: draft.car_id,
              unlock_state: "unlocked",
            };
            applyRoundSettings(round, draft);
            store.rounds.push(round);
            keepIds.push(id);
          }
        });
        const removed = store.rounds.filter(
          (r) => r.campaign_id === input.id && !keepIds.includes(r.id),
        );
        const removedIds = new Set(removed.map((r) => r.id));
        store.rounds = store.rounds.filter((r) => !removedIds.has(r.id));
        store.results = store.results.filter((r) => !removedIds.has(r.round_id));
        store.entries = store.entries.filter((e) =>
          store.results.some((r) => r.id === e.result_id),
        );
        store.laps = store.laps.filter((l) =>
          store.results.some((r) => r.id === l.result_id),
        );
        save(store);
        return withFlags(store, campaign);
      }
      case "set_campaign_favourite": {
        const id = String(args?.id);
        const campaign = store.campaigns.find((c) => c.id === id);
        if (!campaign) throw new Error("Campaign not found");
        campaign.favourite = Boolean(args?.favourite);
        save(store);
        return withFlags(store, campaign);
      }
      case "end_campaign": {
        const id = String(args?.id);
        const campaign = store.campaigns.find((c) => c.id === id);
        if (!campaign) throw new Error("Campaign not found");
        campaign.ended = true;
        campaign.updated_at = now();
        save(store);
        return withFlags(store, campaign);
      }
      case "start_campaign": {
        const sourceId = String(args?.id);
        const source = store.campaigns.find((c) => c.id === sourceId);
        if (!source) throw new Error("Campaign not found");
        const flagged = withFlags(store, source);
        if (!flagged.completed) {
          return flagged;
        }
        const sourceRounds = store.rounds
          .filter((r) => r.campaign_id === sourceId)
          .sort((a, b) => a.round_index - b.round_index);
        if (!sourceRounds.length) {
          throw new Error("Add at least one round before starting this campaign");
        }
        const id = uid();
        const ts = now();
        const campaign: Campaign = {
          ...source,
          id,
          favourite: false,
          ended: false,
          completed: false,
          created_at: ts,
          updated_at: ts,
        };
        store.campaigns.push(campaign);
        sourceRounds.forEach((round) => {
          store.rounds.push({
            id: uid(),
            campaign_id: id,
            round_index: round.round_index,
            track_id: round.track_id,
            car_id: round.car_id,
            unlock_state: "unlocked",
            customized: round.customized,
            practice_minutes: round.practice_minutes,
            qualifying_minutes: round.qualifying_minutes,
            race_laps: round.race_laps,
            ai_skill_min: round.ai_skill_min,
            ai_skill_max: round.ai_skill_max,
            opponent_count: round.opponent_count,
            one_make: round.one_make,
          });
        });
        save(store);
        return withFlags(store, campaign);
      }
      case "delete_campaign": {
        const id = String(args?.id);
        const roundIds = store.rounds
          .filter((r) => r.campaign_id === id)
          .map((r) => r.id);
        store.campaigns = store.campaigns.filter((c) => c.id !== id);
        store.rounds = store.rounds.filter((r) => r.campaign_id !== id);
        store.results = store.results.filter((r) => !roundIds.includes(r.round_id));
        store.entries = store.entries.filter((e) =>
          store.results.some((r) => r.id === e.result_id),
        );
        store.laps = store.laps.filter((l) =>
          store.results.some((r) => r.id === l.result_id),
        );
        save(store);
        return;
      }
      case "list_rounds": {
        const campaignId = String(args?.campaignId);
        return store.rounds
          .filter((r) => r.campaign_id === campaignId)
          .sort((a, b) => a.round_index - b.round_index)
          .map((r) => enrichRound(store, r));
      }
      case "get_round_detail":
        return buildRoundDetail(store, String(args?.roundId));
      case "randomize_rounds": {
        const count = Number(args?.count ?? 0);
        const out = [];
        for (let i = 0; i < count; i++) {
          out.push({
            track_id: TRACKS[Math.floor(Math.random() * TRACKS.length)].id,
            car_id: CARS[Math.floor(Math.random() * CARS.length)].id,
          });
        }
        return out;
      }
      case "save_manual_result": {
        const input = args?.input as ManualResultInput;
        const round = store.rounds.find((r) => r.id === input.round_id);
        if (!round) throw new Error("Round not found");
        store.results = store.results.filter((r) => r.round_id !== input.round_id);
        store.entries = store.entries.filter((e) =>
          store.results.some((r) => r.id === e.result_id),
        );
        store.laps = store.laps.filter((l) =>
          store.results.some((r) => r.id === l.result_id),
        );
        const ts = now();
        const mk = (
          session_type: SessionResult["session_type"],
          best: number | null,
          position: number | null,
          total: number | null,
          lapCount: number | null,
        ): SessionResult => ({
          id: uid(),
          round_id: input.round_id,
          session_type,
          best_time_ms: best,
          total_time_ms: total,
          lap_count: lapCount,
          position,
          notes: null,
          raw_json: null,
          created_at: ts,
        });
        store.results.push(
          mk("practice", input.practice_best_ms, null, null, null),
        );
        store.results.push(
          mk("qualifying", input.qualifying_best_ms, null, null, null),
        );
        const raceBest =
          input.race_laps
            .filter((l) => l.valid)
            .map((l) => l.time_ms)
            .sort((a, b) => a - b)[0] ?? null;
        const race = mk(
          "race",
          raceBest,
          input.race_position,
          input.race_laps.length
            ? input.race_laps.reduce((s, l) => s + l.time_ms, 0)
            : null,
          input.race_laps.length || null,
        );
        store.results.push(race);
        input.race_laps.forEach((lap) => {
          store.laps.push({
            id: uid(),
            result_id: race.id,
            lap_number: lap.lap_number,
            time_ms: lap.time_ms,
            valid: lap.valid,
          });
        });
        round.unlock_state = "completed";
        const campaign = store.campaigns.find((c) => c.id === round.campaign_id);
        if (campaign) campaign.updated_at = ts;
        save(store);
        return buildRoundDetail(store, input.round_id);
      }
      case "force_unlock_round": {
        const roundId = String(args?.roundId);
        const round = store.rounds.find((r) => r.id === roundId);
        if (!round) throw new Error("Round not found");
        round.unlock_state = "unlocked";
        const next = store.rounds.find(
          (r) =>
            r.campaign_id === round.campaign_id &&
            r.round_index === round.round_index + 1 &&
            r.unlock_state === "locked",
        );
        if (next) next.unlock_state = "unlocked";
        save(store);
        return enrichRound(store, round);
      }
      case "set_round_unlock": {
        const roundId = String(args?.roundId);
        const unlockState = String(args?.unlockState);
        const round = store.rounds.find((r) => r.id === roundId);
        if (!round) throw new Error("Round not found");
        round.unlock_state = unlockState as Round["unlock_state"];
        save(store);
        return enrichRound(store, round);
      }
      case "load_race":
        return {
          ok: false,
          message:
            "Browser preview: Load Race needs the Tauri app on Windows with ACE installed.",
        };
      case "launch_game":
        return {
          ok: false,
          message:
            "Browser preview: Launch Game needs the Tauri app on Windows with ACE installed.",
        };
      case "import_ace_results":
        return {
          imported: false,
          message:
            "Browser preview: ACE result import requires Windows + ACE result files.",
          race_position: null,
        };
      default:
        throw new Error(`Unknown command: ${cmd}`);
    }
  },
};
