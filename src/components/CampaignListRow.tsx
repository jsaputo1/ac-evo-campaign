import { useState } from "react";
import { api } from "../api";
import { formatMs, podiumClass, roundSettings, settingsSummary } from "../lib/format";
import type { Campaign, Round } from "../types";
import { HeartButton } from "./HeartButton";

type ListTab = "in-progress" | "completed" | "favourites";

function ResultMark({
  label,
  position,
}: {
  label: string;
  position: number | null | undefined;
}) {
  if (position == null || position < 1) {
    return <span className="result-mark result-none">{label} —</span>;
  }
  return (
    <span className="result-mark result-none">
      {label} P{position}
    </span>
  );
}

export function CampaignListRow({
  campaign,
  tab,
  onFavourite,
  onView,
  onStart,
  onEnd,
  onDelete,
}: {
  campaign: Campaign;
  tab: ListTab;
  onFavourite: () => void;
  onView: () => void;
  onStart?: () => void;
  onEnd?: () => void;
  onDelete: () => void;
}) {
  const showResults = tab !== "favourites";
  const showLaunch = tab === "in-progress";
  const [open, setOpen] = useState(false);
  const [rounds, setRounds] = useState<Round[] | null>(null);
  const [loading, setLoading] = useState(false);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function loadRounds() {
    setLoading(true);
    try {
      setRounds(await api.listRounds(campaign.id));
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }

  async function toggle() {
    const next = !open;
    setOpen(next);
    setError(null);
    setMessage(null);
    if (next) await loadRounds();
  }

  async function launch(roundId: string) {
    setBusyId(roundId);
    setError(null);
    setMessage(null);
    try {
      const result = await api.loadRace(roundId);
      if (!result.ok) setError(result.message);
      else setMessage(result.message);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusyId(null);
    }
  }

  return (
    <div className={`campaign-card${open ? " is-open" : ""}`}>
      <div className="campaign-row">
        <button
          className="campaign-expand"
          type="button"
          aria-expanded={open}
          onClick={toggle}
        >
          <span className="chevron" aria-hidden>
            {open ? "▾" : "▸"}
          </span>
          <span className="campaign-meta">
            <strong>{campaign.name}</strong>
            <span className="muted">
              {campaign.practice_minutes}m / {campaign.qualifying_minutes}m /{" "}
              {campaign.race_laps} laps · AI {campaign.ai_skill_min}–
              {campaign.ai_skill_max}% · {campaign.opponent_count} opponents
            </span>
          </span>
        </button>
        <div className="row-actions">
          <HeartButton on={campaign.favourite} onClick={onFavourite} />
          {tab === "favourites" && onStart && (
            <button className="btn btn-primary" type="button" onClick={onStart}>
              Start campaign
            </button>
          )}
          <button
            className={
              tab === "favourites" ? "btn btn-secondary" : "btn btn-primary"
            }
            type="button"
            onClick={onView}
          >
            {tab === "completed" ? "View" : "View/Edit"}
          </button>
          {tab === "in-progress" && onEnd && (
            <button className="btn btn-secondary" type="button" onClick={onEnd}>
              End campaign
            </button>
          )}
          <button className="btn btn-secondary" type="button" onClick={onDelete}>
            Delete
          </button>
        </div>
      </div>

      {open && (
        <div className="round-preview-list">
          {error && <div className="error">{error}</div>}
          {message && <div className="success">{message}</div>}
          {loading && !rounds ? (
            <div className="muted">Loading rounds…</div>
          ) : rounds?.length ? (
            rounds.map((round) => {
              const raced =
                round.unlock_state === "completed" ||
                (round.race_position != null && round.race_position >= 1);
              const session = roundSettings(campaign, round);
              return (
                <div
                  className={`round-preview${round.customized ? " is-custom" : ""}`}
                  key={round.id}
                >
                  <div className="round-preview-meta">
                    <div className="round-head">
                      <strong>
                        Round {round.round_index}: {round.track_name} (
                        {round.track_layout})
                      </strong>
                      {round.customized ? (
                        <span className="badge badge-custom">Custom</span>
                      ) : null}
                    </div>
                    <span className="muted">
                      {round.car_name} · {round.car_class}
                      {round.customized
                        ? ` · ${settingsSummary(session)}`
                        : ""}
                      {showResults && round.practice_best_ms != null
                        ? ` · Practice ${formatMs(round.practice_best_ms)}`
                        : ""}
                    </span>
                    {showResults && (
                      <div className="result-marks">
                        <ResultMark
                          label="Quali"
                          position={round.qualifying_position}
                        />
                        {raced ? (
                          <span className={podiumClass(round.race_position)}>
                            Race{" "}
                            {round.race_position != null
                              ? `P${round.race_position}`
                              : "done"}
                          </span>
                        ) : (
                          <span className="result-mark result-none">
                            Race —
                          </span>
                        )}
                      </div>
                    )}
                  </div>
                  {showLaunch && (
                    <button
                      className="btn btn-primary"
                      type="button"
                      disabled={busyId === round.id}
                      onClick={() => launch(round.id)}
                    >
                      {busyId === round.id ? "Launching…" : "Launch"}
                    </button>
                  )}
                </div>
              );
            })
          ) : (
            <div className="muted">No rounds in this campaign.</div>
          )}
        </div>
      )}
    </div>
  );
}
