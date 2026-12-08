import { invoke } from "@tauri-apps/api/core";
import type {
  Campaign,
  CatalogCar,
  CatalogTrack,
  CreateCampaignInput,
  ImportResultSummary,
  UpdateCampaignInput,
  LoadRaceResult,
  ManualResultInput,
  Round,
  RoundDetail,
} from "./types";
import { webStore } from "./webStore";

function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri()) {
    return webStore.handle(cmd, args) as Promise<T>;
  }
  return invoke<T>(cmd, args);
}

export const api = {
  listCars: () => call<CatalogCar[]>("list_cars"),
  listTracks: () => call<CatalogTrack[]>("list_tracks"),
  listCampaigns: () => call<Campaign[]>("list_campaigns"),
  getCampaign: (id: string) => call<Campaign>("get_campaign", { id }),
  createCampaign: (input: CreateCampaignInput) =>
    call<Campaign>("create_campaign", { input }),
  updateCampaign: (input: UpdateCampaignInput) =>
    call<Campaign>("update_campaign", { input }),
  setCampaignFavourite: (id: string, favourite: boolean) =>
    call<Campaign>("set_campaign_favourite", { id, favourite }),
  startCampaign: (id: string) => call<Campaign>("start_campaign", { id }),
  endCampaign: (id: string) => call<Campaign>("end_campaign", { id }),
  deleteCampaign: (id: string) => call<void>("delete_campaign", { id }),
  listRounds: (campaignId: string) =>
    call<Round[]>("list_rounds", { campaignId }),
  getRoundDetail: (roundId: string) =>
    call<RoundDetail>("get_round_detail", { roundId }),
  randomizeRounds: (count: number) =>
    call<Array<{ track_id: string; car_id: string }>>("randomize_rounds", {
      count,
    }),
  saveManualResult: (input: ManualResultInput) =>
    call<RoundDetail>("save_manual_result", { input }),
  forceUnlockRound: (roundId: string) =>
    call<Round>("force_unlock_round", { roundId }),
  setRoundUnlock: (roundId: string, unlockState: string) =>
    call<Round>("set_round_unlock", { roundId, unlockState }),
  loadRace: (roundId: string) => call<LoadRaceResult>("load_race", { roundId }),
  launchGame: () => call<LoadRaceResult>("launch_game"),
  importAceResults: (roundId: string) =>
    call<ImportResultSummary>("import_ace_results", { roundId }),
};
