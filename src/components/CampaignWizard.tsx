import { useEffect, useState } from "react";
import { api } from "../api";
import { moveItem } from "../lib/reorder";
import { useSortable } from "../lib/useSortable";
import type {
  CatalogCar,
  CatalogTrack,
  CreateCampaignInput,
  RoundSettingsDraft,
  UpdateCampaignInput,
} from "../types";
import { CarPicker } from "./CarPicker";
import { DragHandle } from "./DragHandle";
import { TrackPicker } from "./TrackPicker";

function clientKey() {
  return crypto.randomUUID();
}

type RoundDraft = {
  id?: string;
  key: string;
  track_id: string;
  car_id: string;
  customized?: boolean;
  practice_minutes?: number;
  qualifying_minutes?: number;
  race_laps?: number;
  ai_skill_min?: number;
  ai_skill_max?: number;
  opponent_count?: number;
  one_make?: boolean;
};

const defaultSettings = {
  name: "",
  practice_minutes: 15,
  qualifying_minutes: 10,
  race_laps: 12,
  ai_difficulty: 85,
  ai_skill_min: 80,
  ai_skill_max: 90,
  opponent_count: 15,
  one_make: true,
};

export function CampaignWizard({
  campaignId,
  onCancel,
  onSaved,
}: {
  campaignId?: string;
  onCancel: () => void;
  onSaved: (campaignId: string) => void;
}) {
  const editing = Boolean(campaignId);
  const [cars, setCars] = useState<CatalogCar[]>([]);
  const [tracks, setTracks] = useState<CatalogTrack[]>([]);
  const [settings, setSettings] = useState(defaultSettings);
  const [rounds, setRounds] = useState<RoundDraft[]>([
    { key: clientKey(), track_id: "", car_id: "" },
  ]);
  const [randomCount, setRandomCount] = useState(5);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);

  useEffect(() => {
    let cancelled = false;
    setReady(false);
    (async () => {
      try {
        const [c, t] = await Promise.all([api.listCars(), api.listTracks()]);
        if (cancelled) return;
        setCars(c);
        setTracks(t);
        if (campaignId) {
          const [campaign, existing] = await Promise.all([
            api.getCampaign(campaignId),
            api.listRounds(campaignId),
          ]);
          if (cancelled) return;
          setSettings({
            name: campaign.name,
            practice_minutes: campaign.practice_minutes,
            qualifying_minutes: campaign.qualifying_minutes,
            race_laps: campaign.race_laps,
            ai_difficulty: campaign.ai_difficulty,
            ai_skill_min: campaign.ai_skill_min,
            ai_skill_max: campaign.ai_skill_max,
            opponent_count: campaign.opponent_count,
            one_make: campaign.one_make,
          });
          setRounds(
            existing.length
              ? existing.map((r) => ({
                  id: r.id,
                  key: r.id,
                  track_id: r.track_id,
                  car_id: r.car_id,
                  customized: Boolean(r.customized),
                  practice_minutes:
                    r.practice_minutes ?? campaign.practice_minutes,
                  qualifying_minutes:
                    r.qualifying_minutes ?? campaign.qualifying_minutes,
                  race_laps: r.race_laps ?? campaign.race_laps,
                  ai_skill_min: r.ai_skill_min ?? campaign.ai_skill_min,
                  ai_skill_max: r.ai_skill_max ?? campaign.ai_skill_max,
                  opponent_count: r.opponent_count ?? campaign.opponent_count,
                  one_make: r.one_make ?? campaign.one_make,
                }))
              : [
                  {
                    key: clientKey(),
                    track_id: t[0]?.id ?? "",
                    car_id: c[0]?.id ?? "",
                  },
                ],
          );
          setRandomCount(Math.max(existing.length, 1));
        } else {
          setSettings(defaultSettings);
          setRounds([
            {
              key: clientKey(),
              track_id: t[0]?.id ?? "",
              car_id: c[0]?.id ?? "",
            },
          ]);
        }
      } catch (e) {
        if (!cancelled) setError(String(e));
      } finally {
        if (!cancelled) setReady(true);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [campaignId]);

  const sortable = useSortable((from, to) => {
    setRounds((prev) => moveItem(prev, from, to));
  });

  function updateRound(index: number, patch: Partial<RoundDraft>) {
    setRounds((prev) =>
      prev.map((r, i) => (i === index ? { ...r, ...patch } : r)),
    );
  }

  function toggleCustomize(index: number, checked: boolean) {
    if (!checked) {
      updateRound(index, { customized: false });
      return;
    }
    updateRound(index, {
      customized: true,
      practice_minutes: settings.practice_minutes,
      qualifying_minutes: settings.qualifying_minutes,
      race_laps: settings.race_laps,
      ai_skill_min: settings.ai_skill_min,
      ai_skill_max: settings.ai_skill_max,
      opponent_count: settings.opponent_count,
      one_make: settings.one_make,
    });
  }

  function roundPayload(round: RoundDraft): RoundSettingsDraft {
    if (!round.customized) {
      return {
        id: round.id,
        track_id: round.track_id,
        car_id: round.car_id,
        customized: false,
      };
    }
    return {
      id: round.id,
      track_id: round.track_id,
      car_id: round.car_id,
      customized: true,
      practice_minutes: round.practice_minutes ?? settings.practice_minutes,
      qualifying_minutes:
        round.qualifying_minutes ?? settings.qualifying_minutes,
      race_laps: round.race_laps ?? settings.race_laps,
      ai_skill_min: round.ai_skill_min ?? settings.ai_skill_min,
      ai_skill_max: round.ai_skill_max ?? settings.ai_skill_max,
      opponent_count: round.opponent_count ?? settings.opponent_count,
      one_make: round.one_make ?? settings.one_make,
    };
  }

  async function randomize() {
    if (
      editing &&
      !confirm(
        "Randomize replaces all rounds and deletes recorded results on rounds you drop. Continue?",
      )
    ) {
      return;
    }
    setError(null);
    try {
      const seeds = await api.randomizeRounds(randomCount);
      setRounds(seeds.map((seed) => ({ ...seed, key: clientKey() })));
    } catch (e) {
      setError(String(e));
    }
  }

  async function submit() {
    setBusy(true);
    setError(null);
    try {
      if (campaignId) {
        const input: UpdateCampaignInput = {
          id: campaignId,
          ...settings,
          rounds: rounds.map(roundPayload),
        };
        const campaign = await api.updateCampaign(input);
        onSaved(campaign.id);
      } else {
        const input: CreateCampaignInput = {
          ...settings,
          rounds: rounds.map(roundPayload),
        };
        const campaign = await api.createCampaign(input);
        onSaved(campaign.id);
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="panel fade-in">
      <div className="section-head">
        <div>
          <h2 className="panel-title">
            {editing ? "Edit campaign" : "New campaign"}
          </h2>
          <p className="panel-copy">
            {editing
              ? "Change settings, cars, tracks, or laps even while the campaign is in progress. Recorded results stay on rounds you keep."
              : "Shared session settings apply to every round unless you customize a round."}
          </p>
        </div>
        <button className="btn btn-secondary" type="button" onClick={onCancel}>
          Cancel
        </button>
      </div>

      {error && <div className="error">{error}</div>}

      {!ready ? (
        <div className="empty">Loading campaign…</div>
      ) : (
      <div className="inline-form">
        <div className="field">
          <label htmlFor="name">Campaign name</label>
          <input
            id="name"
            value={settings.name}
            onChange={(e) =>
              setSettings((s) => ({ ...s, name: e.target.value }))
            }
            placeholder="GT3 Sprint Cup"
          />
        </div>

        <div className="grid-3">
          <div className="field">
            <label htmlFor="practice">Practice (min)</label>
            <input
              id="practice"
              type="number"
              min={1}
              value={settings.practice_minutes}
              onChange={(e) =>
                setSettings((s) => ({
                  ...s,
                  practice_minutes: Number(e.target.value),
                }))
              }
            />
          </div>
          <div className="field">
            <label htmlFor="quali">Qualifying (min)</label>
            <input
              id="quali"
              type="number"
              min={1}
              value={settings.qualifying_minutes}
              onChange={(e) =>
                setSettings((s) => ({
                  ...s,
                  qualifying_minutes: Number(e.target.value),
                }))
              }
            />
          </div>
          <div className="field">
            <label htmlFor="laps">Race laps</label>
            <input
              id="laps"
              type="number"
              min={1}
              value={settings.race_laps}
              onChange={(e) =>
                setSettings((s) => ({
                  ...s,
                  race_laps: Number(e.target.value),
                }))
              }
            />
          </div>
        </div>

        <div className="grid-3">
          <div className="field">
            <label htmlFor="ai-min">AI skill min %</label>
            <input
              id="ai-min"
              type="number"
              min={0}
              max={100}
              value={settings.ai_skill_min}
              onChange={(e) => {
                const lo = Number(e.target.value);
                setSettings((s) => {
                  const hi = Math.max(lo, s.ai_skill_max);
                  return {
                    ...s,
                    ai_skill_min: lo,
                    ai_skill_max: hi,
                    ai_difficulty: Math.round((lo + hi) / 2),
                  };
                });
              }}
            />
          </div>
          <div className="field">
            <label htmlFor="ai-max">AI skill max %</label>
            <input
              id="ai-max"
              type="number"
              min={0}
              max={100}
              value={settings.ai_skill_max}
              onChange={(e) => {
                const hi = Number(e.target.value);
                setSettings((s) => {
                  const lo = Math.min(s.ai_skill_min, hi);
                  return {
                    ...s,
                    ai_skill_min: lo,
                    ai_skill_max: hi,
                    ai_difficulty: Math.round((lo + hi) / 2),
                  };
                });
              }}
            />
          </div>
          <div className="field">
            <label htmlFor="opponents">Opponents</label>
            <input
              id="opponents"
              type="number"
              min={0}
              max={30}
              value={settings.opponent_count}
              onChange={(e) =>
                setSettings((s) => ({
                  ...s,
                  opponent_count: Number(e.target.value),
                }))
              }
            />
          </div>
          <div className="field">
            <label htmlFor="onemake">Grid</label>
            <select
              id="onemake"
              value={settings.one_make ? "one" : "mixed"}
              onChange={(e) =>
                setSettings((s) => ({
                  ...s,
                  one_make: e.target.value === "one",
                }))
              }
            >
              <option value="one">One-make</option>
              <option value="mixed">Mixed class</option>
            </select>
          </div>
        </div>

        <div className="panel" style={{ boxShadow: "none" }}>
          <div className="section-head">
            <div>
              <h3 className="panel-title">Rounds</h3>
              <p className="panel-copy">
                Each round is Practice + Qualifying + Race. Drag the grip to
                change order. Check Customize to override laps, AI, or session
                times for that round.
                {editing
                  ? " Removing a round deletes its recorded results."
                  : ""}
              </p>
            </div>
            <div className="row-actions">
              <input
                type="number"
                min={1}
                max={30}
                value={randomCount}
                onChange={(e) => setRandomCount(Number(e.target.value))}
                style={{ width: 72 }}
                aria-label="Random round count"
              />
              <button
                className="btn btn-secondary"
                type="button"
                onClick={randomize}
              >
                Randomize
              </button>
              <button
                className="btn btn-secondary"
                type="button"
                onClick={() =>
                  setRounds((prev) => [
                    ...prev,
                    {
                      key: clientKey(),
                      track_id: tracks[0]?.id ?? "",
                      car_id: cars[0]?.id ?? "",
                    },
                  ])
                }
              >
                Add round
              </button>
            </div>
          </div>

          <div className="list">
            {rounds.map((round, index) => (
              <div
                className={`round-row${round.customized ? " is-custom" : ""} ${sortable.itemClass(index)}`}
                key={round.id ?? round.key}
                {...sortable.itemProps(index)}
              >
                <DragHandle
                  label={`Reorder round ${index + 1}`}
                  disabled={rounds.length === 1}
                  {...(rounds.length === 1 ? {} : sortable.handleProps(index))}
                />
                <div className="round-meta" style={{ width: "100%" }}>
                  <div className="round-head">
                    <strong>Round {index + 1}</strong>
                    {round.customized ? (
                      <span className="badge badge-custom">Custom</span>
                    ) : null}
                  </div>
                  <div className="grid-2" style={{ marginTop: "0.55rem" }}>
                    <div className="field">
                      <label>Track</label>
                      <TrackPicker
                        tracks={tracks}
                        value={round.track_id}
                        onChange={(track_id) => updateRound(index, { track_id })}
                      />
                    </div>
                    <div className="field">
                      <label>Car</label>
                      <CarPicker
                        cars={cars}
                        value={round.car_id}
                        onChange={(car_id) => updateRound(index, { car_id })}
                      />
                    </div>
                  </div>
                  <div className="round-customize">
                    <label className="round-customize-toggle">
                      <input
                        type="checkbox"
                        checked={Boolean(round.customized)}
                        onChange={(e) =>
                          toggleCustomize(index, e.target.checked)
                        }
                      />
                      Customize
                    </label>
                    {round.customized ? (
                      <RoundSessionFields
                        round={round}
                        onChange={(patch) => updateRound(index, patch)}
                      />
                    ) : (
                      <p className="muted">
                        Uses campaign settings: {settings.practice_minutes}m /{" "}
                        {settings.qualifying_minutes}m / {settings.race_laps}{" "}
                        laps · AI {settings.ai_skill_min}–{settings.ai_skill_max}
                        %
                      </p>
                    )}
                  </div>
                </div>
                <div className="row-actions">
                  <button
                    className="btn btn-secondary"
                    type="button"
                    disabled={rounds.length === 1}
                    onClick={() =>
                      setRounds((prev) => prev.filter((_, i) => i !== index))
                    }
                  >
                    Remove
                  </button>
                </div>
              </div>
            ))}
          </div>
        </div>

        <div className="row-actions">
          <button
            className="btn btn-primary"
            type="button"
            disabled={busy}
            onClick={submit}
          >
            {busy
              ? editing
                ? "Saving…"
                : "Creating…"
              : editing
                ? "Save changes"
                : "Create campaign"}
          </button>
        </div>
      </div>
      )}
    </section>
  );
}

function RoundSessionFields({
  round,
  onChange,
}: {
  round: RoundDraft;
  onChange: (patch: Partial<RoundDraft>) => void;
}) {
  return (
    <div className="round-custom-fields">
      <div className="grid-3">
        <div className="field">
          <label>Practice (min)</label>
          <input
            type="number"
            min={1}
            value={round.practice_minutes ?? 15}
            onChange={(e) =>
              onChange({ practice_minutes: Number(e.target.value) })
            }
          />
        </div>
        <div className="field">
          <label>Qualifying (min)</label>
          <input
            type="number"
            min={1}
            value={round.qualifying_minutes ?? 10}
            onChange={(e) =>
              onChange({ qualifying_minutes: Number(e.target.value) })
            }
          />
        </div>
        <div className="field">
          <label>Race laps</label>
          <input
            type="number"
            min={1}
            value={round.race_laps ?? 12}
            onChange={(e) => onChange({ race_laps: Number(e.target.value) })}
          />
        </div>
      </div>
      <div className="grid-3">
        <div className="field">
          <label>AI skill min %</label>
          <input
            type="number"
            min={0}
            max={100}
            value={round.ai_skill_min ?? 80}
            onChange={(e) => {
              const lo = Number(e.target.value);
              const hi = Math.max(lo, round.ai_skill_max ?? lo);
              onChange({ ai_skill_min: lo, ai_skill_max: hi });
            }}
          />
        </div>
        <div className="field">
          <label>AI skill max %</label>
          <input
            type="number"
            min={0}
            max={100}
            value={round.ai_skill_max ?? 90}
            onChange={(e) => {
              const hi = Number(e.target.value);
              const lo = Math.min(round.ai_skill_min ?? hi, hi);
              onChange({ ai_skill_min: lo, ai_skill_max: hi });
            }}
          />
        </div>
        <div className="field">
          <label>Opponents</label>
          <input
            type="number"
            min={0}
            max={30}
            value={round.opponent_count ?? 19}
            onChange={(e) =>
              onChange({ opponent_count: Number(e.target.value) })
            }
          />
        </div>
        <div className="field">
          <label>Grid</label>
          <select
            value={round.one_make ? "one" : "mixed"}
            onChange={(e) => onChange({ one_make: e.target.value === "one" })}
          >
            <option value="one">One-make</option>
            <option value="mixed">Mixed class</option>
          </select>
        </div>
      </div>
    </div>
  );
}
