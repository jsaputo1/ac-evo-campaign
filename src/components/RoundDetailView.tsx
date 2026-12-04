import { useEffect, useState } from "react";
import { api } from "../api";
import {
  formatMs,
  parseLapTime,
  unlockBadgeClass,
  unlockLabel,
} from "../lib/format";
import type { Campaign, RoundDetail } from "../types";

export function RoundDetailView({
  campaign,
  roundId,
  onBack,
  onChanged,
}: {
  campaign: Campaign;
  roundId: string;
  onBack: () => void;
  onChanged: () => void;
}) {
  const [detail, setDetail] = useState<RoundDetail | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [practice, setPractice] = useState("");
  const [quali, setQuali] = useState("");
  const [position, setPosition] = useState(3);
  const [lapTimes, setLapTimes] = useState("1:32.100\n1:31.850\n1:32.400");
  const [forceUnlock, setForceUnlock] = useState(false);
  const [busy, setBusy] = useState(false);

  async function refresh() {
    const d = await api.getRoundDetail(roundId);
    setDetail(d);
    const practiceResult = d.results.find((r) => r.session_type === "practice");
    const qualiResult = d.results.find((r) => r.session_type === "qualifying");
    const raceResult = [...d.results]
      .reverse()
      .find((r) => r.session_type === "race");
    if (practiceResult?.best_time_ms != null) {
      setPractice(formatMs(practiceResult.best_time_ms));
    }
    if (qualiResult?.best_time_ms != null) {
      setQuali(formatMs(qualiResult.best_time_ms));
    }
    if (raceResult?.position != null) setPosition(raceResult.position);
    if (d.race_laps.length) {
      setLapTimes(d.race_laps.map((l) => formatMs(l.time_ms)).join("\n"));
    }
  }

  useEffect(() => {
    refresh().catch((e) => setError(String(e)));
  }, [roundId]);

  async function saveManual() {
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const laps = lapTimes
        .split("\n")
        .map((line) => line.trim())
        .filter(Boolean)
        .map((line, index) => {
          const time_ms = parseLapTime(line);
          if (time_ms == null) throw new Error(`Invalid lap time: ${line}`);
          return { lap_number: index + 1, time_ms, valid: true };
        });

      await api.saveManualResult({
        round_id: roundId,
        practice_best_ms: parseLapTime(practice),
        qualifying_best_ms: parseLapTime(quali),
        race_position: position,
        race_laps: laps,
        force_unlock_next: forceUnlock,
      });
      setMessage(
        position <= 3 || forceUnlock
          ? "Result saved. Next round unlocked."
          : "Result saved. Finish top 3 (or force unlock) to progress.",
      );
      await refresh();
      onChanged();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function unlock() {
    setBusy(true);
    setError(null);
    try {
      await api.forceUnlockRound(roundId);
      setMessage("Round unlocked (manual override).");
      await refresh();
      onChanged();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function loadRace() {
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const result = await api.loadRace(roundId);
      if (!result.ok) {
        setError(result.message);
        setMessage(null);
      } else {
        setMessage(result.message);
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function launchGame() {
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const result = await api.launchGame();
      if (!result.ok) {
        setError(result.message);
        setMessage(null);
      } else {
        setMessage(result.message);
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function importResults() {
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const result = await api.importAceResults(roundId);
      setMessage(result.message);
      if (!result.imported) setError(result.message);
      await refresh();
      onChanged();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  if (!detail) {
    return (
      <section className="panel">
        <p className="muted">Loading round…</p>
      </section>
    );
  }

  const { round, results, race_laps } = detail;
  const race = [...results].reverse().find((r) => r.session_type === "race");

  return (
    <div className="fade-in stack">
      <section className="panel">
        <div className="section-head">
          <div>
            <h2 className="panel-title">
              Round {round.round_index}: {round.track_name} ({round.track_layout})
            </h2>
            <p className="panel-copy">
              {round.car_name} · {campaign.practice_minutes}m practice ·{" "}
              {campaign.qualifying_minutes}m quali · {campaign.race_laps} laps ·
              AI {campaign.ai_skill_min}–{campaign.ai_skill_max}%
            </p>
            <span className={unlockBadgeClass(round.unlock_state)}>
              {unlockLabel(round.unlock_state)}
            </span>
          </div>
          <button className="btn btn-secondary" type="button" onClick={onBack}>
            Back
          </button>
        </div>

        {error && <div className="error">{error}</div>}
        {message && <div className="success">{message}</div>}

        <div className="row-actions" style={{ justifyContent: "flex-start" }}>
          <button
            className="btn btn-primary"
            type="button"
            disabled={busy || round.unlock_state === "locked"}
            onClick={loadRace}
          >
            Load Race
          </button>
          <button
            className="btn btn-secondary"
            type="button"
            disabled={busy}
            onClick={launchGame}
          >
            Launch Game
          </button>
          <button
            className="btn btn-secondary"
            type="button"
            disabled={busy}
            onClick={importResults}
          >
            Import ACE results
          </button>
          <button
            className="btn btn-secondary"
            type="button"
            disabled={busy || round.unlock_state !== "locked"}
            onClick={unlock}
          >
            Manual unlock
          </button>
        </div>
      </section>

      <section className="panel">
        <h3 className="panel-title">Recorded stats</h3>
        <div className="stats-grid" style={{ marginTop: "0.8rem" }}>
          <div className="stat-card">
            <span>Practice best</span>
            <strong>
              {formatMs(
                results.find((r) => r.session_type === "practice")?.best_time_ms,
              )}
            </strong>
          </div>
          <div className="stat-card">
            <span>Qualifying best</span>
            <strong>
              {formatMs(
                results.find((r) => r.session_type === "qualifying")
                  ?.best_time_ms,
              )}
            </strong>
          </div>
          <div className="stat-card">
            <span>Race position</span>
            <strong>{race?.position ?? "—"}</strong>
          </div>
          <div className="stat-card">
            <span>Race laps logged</span>
            <strong>{race_laps.length || "—"}</strong>
          </div>
        </div>

        {race_laps.length > 0 && (
          <table className="laps-table" style={{ marginTop: "1rem" }}>
            <thead>
              <tr>
                <th>Lap</th>
                <th>Time</th>
                <th>Valid</th>
              </tr>
            </thead>
            <tbody>
              {race_laps.map((lap) => (
                <tr key={lap.id}>
                  <td>{lap.lap_number}</td>
                  <td>{formatMs(lap.time_ms)}</td>
                  <td>{lap.valid ? "Yes" : "No"}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>

      <section className="panel">
        <h3 className="panel-title">Manual result entry</h3>
        <p className="panel-copy">
          Top 3 unlocks the next round. Use force unlock to skip the podium
          rule.
        </p>
        <div className="inline-form">
          <div className="grid-3">
            <div className="field">
              <label htmlFor="practiceBest">Practice best</label>
              <input
                id="practiceBest"
                value={practice}
                onChange={(e) => setPractice(e.target.value)}
                placeholder="1:33.200"
              />
            </div>
            <div className="field">
              <label htmlFor="qualiBest">Qualifying best</label>
              <input
                id="qualiBest"
                value={quali}
                onChange={(e) => setQuali(e.target.value)}
                placeholder="1:31.500"
              />
            </div>
            <div className="field">
              <label htmlFor="pos">Race position</label>
              <input
                id="pos"
                type="number"
                min={1}
                value={position}
                onChange={(e) => setPosition(Number(e.target.value))}
              />
            </div>
          </div>
          <div className="field">
            <label htmlFor="laps">Race lap times (one per line)</label>
            <textarea
              id="laps"
              rows={5}
              value={lapTimes}
              onChange={(e) => setLapTimes(e.target.value)}
            />
          </div>
          <label className="muted" style={{ display: "flex", gap: "0.5rem" }}>
            <input
              type="checkbox"
              checked={forceUnlock}
              onChange={(e) => setForceUnlock(e.target.checked)}
            />
            Force unlock next round (manual skip)
          </label>
          <div>
            <button
              className="btn btn-primary"
              type="button"
              disabled={busy}
              onClick={saveManual}
            >
              Save result
            </button>
          </div>
        </div>
      </section>
    </div>
  );
}
