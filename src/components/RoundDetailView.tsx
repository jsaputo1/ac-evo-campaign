import { useEffect, useState } from "react";
import { api } from "../api";
import {
  driverLabel,
  formatMs,
  parseLapTime,
  roundSettings,
  unlockBadgeClass,
  unlockLabel,
} from "../lib/format";
import type { Campaign, RoundDetail, SessionEntry, SessionType } from "../types";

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
  const [lapTimes, setLapTimes] = useState("");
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
        force_unlock_next: false,
      });
      setMessage("Result saved.");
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

  const { round, results, race_laps, entries } = detail;
  const session = roundSettings(campaign, round);
  const practiceResult = results.find((r) => r.session_type === "practice");
  const qualiResult = results.find((r) => r.session_type === "qualifying");
  const race = [...results].reverse().find((r) => r.session_type === "race");

  return (
    <div className="fade-in stack">
      <section className="panel">
        <div className="section-head">
          <div>
            <div className="round-head">
              <h2 className="panel-title">
                Round {round.round_index}: {round.track_name} ({round.track_layout})
              </h2>
              {round.customized ? (
                <span className="badge badge-custom">Custom</span>
              ) : null}
            </div>
            <p className="panel-copy">
              {round.car_name} · {session.practice_minutes}m practice ·{" "}
              {session.qualifying_minutes}m quali · {session.race_laps} laps ·
              AI {session.ai_skill_min}–{session.ai_skill_max}%
              {session.one_make ? " · one-make" : ""}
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
            disabled={busy}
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
        </div>
      </section>

      <section className="panel">
        <h3 className="panel-title">Your result</h3>
        <div className="stats-grid" style={{ marginTop: "0.8rem" }}>
          <div className="stat-card">
            <span>Practice best</span>
            <strong>{formatMs(practiceResult?.best_time_ms)}</strong>
          </div>
          <div className="stat-card">
            <span>Qualifying</span>
            <strong>
              {qualiResult?.position != null ? `P${qualiResult.position}` : "—"}
            </strong>
            <span className="muted">{formatMs(qualiResult?.best_time_ms)}</span>
          </div>
          <div className="stat-card">
            <span>Race finish</span>
            <strong>{race?.position != null ? `P${race.position}` : "—"}</strong>
            <span className="muted">{formatMs(race?.total_time_ms)}</span>
          </div>
          <div className="stat-card">
            <span>Race best / laps</span>
            <strong>{formatMs(race?.best_time_ms)}</strong>
            <span className="muted">
              {race?.lap_count != null ? `${race.lap_count} laps` : "—"}
            </span>
          </div>
        </div>
        <p className="muted" style={{ marginTop: "0.75rem" }}>
          ACE result files include best lap, total time, and lap count — not each
          individual race lap. Import after the weekend to capture the full field.
        </p>
      </section>

      <StandingsTable
        title="Practice"
        sessionType="practice"
        results={results}
        entries={entries}
      />
      <StandingsTable
        title="Qualifying"
        sessionType="qualifying"
        results={results}
        entries={entries}
        showTotal={false}
      />
      <StandingsTable
        title="Race"
        sessionType="race"
        results={results}
        entries={entries}
      />

      {race_laps.length > 0 && (
        <section className="panel">
          <h3 className="panel-title">Race laps (manual)</h3>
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
        </section>
      )}

      <section className="panel">
        <h3 className="panel-title">Manual result entry</h3>
        <p className="panel-copy">
          Optional fallback if ACE files are missing. Import is preferred for the
          full field.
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
            <label htmlFor="laps">Race lap times (one per line, optional)</label>
            <textarea
              id="laps"
              rows={5}
              value={lapTimes}
              onChange={(e) => setLapTimes(e.target.value)}
            />
          </div>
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

function StandingsTable({
  title,
  sessionType,
  results,
  entries,
  showTotal = true,
}: {
  title: string;
  sessionType: SessionType;
  results: RoundDetail["results"];
  entries: SessionEntry[];
  showTotal?: boolean;
}) {
  const result = [...results]
    .reverse()
    .find((r) => r.session_type === sessionType);
  const rows = result
    ? entries
        .filter((e) => e.result_id === result.id)
        .sort((a, b) => a.position - b.position)
    : [];
  if (!rows.length) return null;

  return (
    <section className="panel">
      <h3 className="panel-title">{title} standings</h3>
      <table className="laps-table" style={{ marginTop: "1rem" }}>
        <thead>
          <tr>
            <th>P</th>
            <th>Driver</th>
            <th>Car</th>
            <th>Best</th>
            {showTotal && <th>Total</th>}
            <th>Laps</th>
            <th>Gap</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => (
            <tr key={row.id} className={row.is_player ? "row-player" : undefined}>
              <td>{row.position}</td>
              <td>
                {driverLabel(row.driver_name, row.driver_surname)}
                {row.is_player ? " (you)" : ""}
              </td>
              <td>{row.car_name ?? "—"}</td>
              <td>{formatMs(row.best_time_ms)}</td>
              {showTotal && <td>{formatMs(row.total_time_ms)}</td>}
              <td>{row.lap_count ?? "—"}</td>
              <td>
                {row.position === 1 ? "—" : formatMs(row.diff_first_ms)}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}
