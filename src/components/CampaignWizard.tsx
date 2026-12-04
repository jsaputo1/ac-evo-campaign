import { useEffect, useState } from "react";
import { api } from "../api";
import type { CatalogCar, CatalogTrack, CreateCampaignInput } from "../types";

type RoundDraft = { track_id: string; car_id: string };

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
  onCancel,
  onCreated,
}: {
  onCancel: () => void;
  onCreated: (campaignId: string) => void;
}) {
  const [cars, setCars] = useState<CatalogCar[]>([]);
  const [tracks, setTracks] = useState<CatalogTrack[]>([]);
  const [settings, setSettings] = useState(defaultSettings);
  const [rounds, setRounds] = useState<RoundDraft[]>([
    { track_id: "", car_id: "" },
  ]);
  const [randomCount, setRandomCount] = useState(5);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    Promise.all([api.listCars(), api.listTracks()])
      .then(([c, t]) => {
        setCars(c);
        setTracks(t);
        setRounds([
          {
            track_id: t[0]?.id ?? "",
            car_id: c[0]?.id ?? "",
          },
        ]);
      })
      .catch((e) => setError(String(e)));
  }, []);

  function updateRound(index: number, patch: Partial<RoundDraft>) {
    setRounds((prev) =>
      prev.map((r, i) => (i === index ? { ...r, ...patch } : r)),
    );
  }

  async function randomize() {
    setError(null);
    try {
      const seeds = await api.randomizeRounds(randomCount);
      setRounds(seeds);
    } catch (e) {
      setError(String(e));
    }
  }

  async function submit() {
    setBusy(true);
    setError(null);
    try {
      const input: CreateCampaignInput = {
        ...settings,
        rounds,
      };
      const campaign = await api.createCampaign(input);
      onCreated(campaign.id);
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
          <h2 className="panel-title">New campaign</h2>
          <p className="panel-copy">
            Shared session settings apply to every round. Choose car and track
            per round.
          </p>
        </div>
        <button className="btn btn-secondary" type="button" onClick={onCancel}>
          Cancel
        </button>
      </div>

      {error && <div className="error">{error}</div>}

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
                Each round is Practice + Qualifying + Race.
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
              <div className="round-row" key={index}>
                <div className="round-meta" style={{ width: "100%" }}>
                  <strong>Round {index + 1}</strong>
                  <div className="grid-2" style={{ marginTop: "0.55rem" }}>
                    <div className="field">
                      <label>Track</label>
                      <select
                        value={round.track_id}
                        onChange={(e) =>
                          updateRound(index, { track_id: e.target.value })
                        }
                      >
                        {tracks.map((t) => (
                          <option key={t.id} value={t.id}>
                            {t.name} — {t.layout}
                          </option>
                        ))}
                      </select>
                    </div>
                    <div className="field">
                      <label>Car</label>
                      <select
                        value={round.car_id}
                        onChange={(e) =>
                          updateRound(index, { car_id: e.target.value })
                        }
                      >
                        {cars.map((c) => (
                          <option key={c.id} value={c.id}>
                            {c.name} ({c.class_name})
                          </option>
                        ))}
                      </select>
                    </div>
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
            {busy ? "Creating…" : "Create campaign"}
          </button>
        </div>
      </div>
    </section>
  );
}
