export type UnlockState = "locked" | "unlocked" | "completed";

export interface CatalogCar {
  id: string;
  name: string;
  class_name: string;
}

export interface CatalogTrack {
  id: string;
  name: string;
  layout: string;
}

export interface Campaign {
  id: string;
  name: string;
  practice_minutes: number;
  qualifying_minutes: number;
  race_laps: number;
  ai_difficulty: number;
  opponent_count: number;
  one_make: boolean;
  created_at: string;
  updated_at: string;
}

export interface Round {
  id: string;
  campaign_id: string;
  round_index: number;
  track_id: string;
  car_id: string;
  unlock_state: UnlockState;
  track_name?: string;
  track_layout?: string;
  car_name?: string;
  car_class?: string;
}

export interface CreateCampaignInput {
  name: string;
  practice_minutes: number;
  qualifying_minutes: number;
  race_laps: number;
  ai_difficulty: number;
  opponent_count: number;
  one_make: boolean;
  rounds: Array<{ track_id: string; car_id: string }>;
}
