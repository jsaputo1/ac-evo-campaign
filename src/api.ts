import { invoke } from "@tauri-apps/api/core";
import type {
  Campaign,
  CatalogCar,
  CatalogTrack,
  CreateCampaignInput,
  Round,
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
  deleteCampaign: (id: string) => call<void>("delete_campaign", { id }),
  listRounds: (campaignId: string) =>
    call<Round[]>("list_rounds", { campaignId }),
};
