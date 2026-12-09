export type UnlockState = "locked" | "unlocked" | "completed";

export type SessionType = "practice" | "qualifying" | "race";

export interface CatalogCar {
  id: string;
  name: string;
  class_name: string;
  country: string;
}

export interface CatalogTrack {
  id: string;
  name: string;
  layout: string;
  country: string;
}

export interface Campaign {
  id: string;
  name: string;
  practice_minutes: number;
  qualifying_minutes: number;
  race_laps: number;
  ai_difficulty: number;
  ai_skill_min: number;
  ai_skill_max: number;
  opponent_count: number;
  one_make: boolean;
  favourite: boolean;
  ended: boolean;
  completed: boolean;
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
  race_position?: number | null;
  qualifying_position?: number | null;
  practice_best_ms?: number | null;
  customized?: boolean;
  practice_minutes?: number | null;
  qualifying_minutes?: number | null;
  race_laps?: number | null;
  ai_skill_min?: number | null;
  ai_skill_max?: number | null;
  opponent_count?: number | null;
  one_make?: boolean | null;
}

export interface SessionResult {
  id: string;
  round_id: string;
  session_type: SessionType;
  best_time_ms: number | null;
  total_time_ms: number | null;
  lap_count: number | null;
  position: number | null;
  notes: string | null;
  raw_json: string | null;
  created_at: string;
}

export interface SessionEntry {
  id: string;
  result_id: string;
  position: number;
  driver_name: string;
  driver_surname: string;
  car_name: string | null;
  is_player: boolean;
  best_time_ms: number | null;
  total_time_ms: number | null;
  lap_count: number | null;
  diff_first_ms: number | null;
}

export interface RaceLap {
  id: string;
  result_id: string;
  lap_number: number;
  time_ms: number;
  valid: boolean;
}

export interface RoundDetail {
  round: Round;
  results: SessionResult[];
  entries: SessionEntry[];
  race_laps: RaceLap[];
}

export interface CreateCampaignInput {
  name: string;
  practice_minutes: number;
  qualifying_minutes: number;
  race_laps: number;
  ai_difficulty: number;
  ai_skill_min: number;
  ai_skill_max: number;
  opponent_count: number;
  one_make: boolean;
  rounds: Array<RoundSettingsDraft>;
}

export interface RoundSettingsDraft {
  id?: string;
  track_id: string;
  car_id: string;
  customized?: boolean;
  practice_minutes?: number | null;
  qualifying_minutes?: number | null;
  race_laps?: number | null;
  ai_skill_min?: number | null;
  ai_skill_max?: number | null;
  opponent_count?: number | null;
  one_make?: boolean | null;
}

export interface UpdateCampaignInput {
  id: string;
  name: string;
  practice_minutes: number;
  qualifying_minutes: number;
  race_laps: number;
  ai_difficulty: number;
  ai_skill_min: number;
  ai_skill_max: number;
  opponent_count: number;
  one_make: boolean;
  rounds: RoundSettingsDraft[];
}

export interface ManualResultInput {
  round_id: string;
  practice_best_ms: number | null;
  qualifying_best_ms: number | null;
  race_position: number;
  race_laps: Array<{ lap_number: number; time_ms: number; valid: boolean }>;
  force_unlock_next: boolean;
}

export interface LoadRaceResult {
  ok: boolean;
  message: string;
  session_path?: string;
}

export interface ImportResultSummary {
  imported: boolean;
  message: string;
  race_position?: number | null;
}
