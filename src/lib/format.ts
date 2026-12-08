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
