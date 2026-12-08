export function formatMs(ms: number | null | undefined): string {
  if (ms == null || Number.isNaN(ms)) return "—";
  const total = Math.max(0, Math.floor(ms));
  const minutes = Math.floor(total / 60000);
  const seconds = Math.floor((total % 60000) / 1000);
  const millis = total % 1000;
  if (minutes > 0) {
    return `${minutes}:${seconds.toString().padStart(2, "0")}.${millis
      .toString()
      .padStart(3, "0")}`;
  }
  return `${seconds}.${millis.toString().padStart(3, "0")}`;
}

export function parseLapTime(input: string): number | null {
  const raw = input.trim();
  if (!raw) return null;
  if (/^\d+$/.test(raw)) return Number(raw);
  const m = raw.match(/^(?:(\d+):)?(\d+)(?:[.:](\d{1,3}))?$/);
  if (!m) return null;
  const minutes = Number(m[1] ?? 0);
  const seconds = Number(m[2] ?? 0);
  const millis = Number((m[3] ?? "0").padEnd(3, "0"));
  return minutes * 60000 + seconds * 1000 + millis;
}

export function unlockLabel(state: string): string {
  if (state === "completed") return "Recorded";
  if (state === "unlocked") return "Open";
  return "Locked";
}

export function driverLabel(name: string, surname: string): string {
  return `${name} ${surname}`.trim() || "—";
}

export function unlockBadgeClass(state: string): string {
  if (state === "completed") return "badge badge-done";
  if (state === "unlocked") return "badge badge-open";
  return "badge badge-locked";
}

export function podiumClass(position: number | null | undefined): string {
  if (position === 1) return "result-mark result-p1";
  if (position === 2) return "result-mark result-p2";
  if (position === 3) return "result-mark result-p3";
  return "result-mark result-px";
}

export type SessionSettings = {
  practice_minutes: number;
  qualifying_minutes: number;
  race_laps: number;
  ai_skill_min: number;
  ai_skill_max: number;
  opponent_count: number;
  one_make: boolean;
};

export function settingsSummary(s: SessionSettings): string {
  return `${s.practice_minutes}m / ${s.qualifying_minutes}m / ${s.race_laps} laps · AI ${s.ai_skill_min}–${s.ai_skill_max}% · ${s.opponent_count} opponents${s.one_make ? " · one-make" : ""}`;
}

export function roundSettings(
  campaign: {
    practice_minutes: number;
    qualifying_minutes: number;
    race_laps: number;
    ai_skill_min: number;
    ai_skill_max: number;
    opponent_count: number;
    one_make: boolean;
  },
  round?: {
    customized?: boolean;
    practice_minutes?: number | null;
    qualifying_minutes?: number | null;
    race_laps?: number | null;
    ai_skill_min?: number | null;
    ai_skill_max?: number | null;
    opponent_count?: number | null;
    one_make?: boolean | null;
  } | null,
): SessionSettings {
  if (!round?.customized) {
    return {
      practice_minutes: campaign.practice_minutes,
      qualifying_minutes: campaign.qualifying_minutes,
      race_laps: campaign.race_laps,
      ai_skill_min: campaign.ai_skill_min,
      ai_skill_max: campaign.ai_skill_max,
      opponent_count: campaign.opponent_count,
      one_make: campaign.one_make,
    };
  }
  return {
    practice_minutes: round.practice_minutes ?? campaign.practice_minutes,
    qualifying_minutes: round.qualifying_minutes ?? campaign.qualifying_minutes,
    race_laps: round.race_laps ?? campaign.race_laps,
    ai_skill_min: round.ai_skill_min ?? campaign.ai_skill_min,
    ai_skill_max: round.ai_skill_max ?? campaign.ai_skill_max,
    opponent_count: round.opponent_count ?? campaign.opponent_count,
    one_make: round.one_make ?? campaign.one_make,
  };
}
