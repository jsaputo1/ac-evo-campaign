import { useCallback, useEffect, useMemo, useState } from "react";
import { api } from "./api";
import { CampaignWizard } from "./components/CampaignWizard";
import { RoundDetailView } from "./components/RoundDetailView";
import { unlockBadgeClass, unlockLabel } from "./lib/format";
import type { Campaign, Round } from "./types";
import "./styles.css";

type View =
  | { name: "home" }
  | { name: "create" }
  | { name: "edit"; campaignId: string }
  | { name: "campaign"; campaignId: string; readOnly?: boolean }
  | { name: "round"; campaignId: string; roundId: string; readOnly?: boolean };

type HomeTab = "in-progress" | "completed" | "favourites";

function HeartButton({
  on,
  onClick,
}: {
  on: boolean;
  onClick: () => void;
}) {
  return (
    <button
      className={`btn-heart${on ? " is-fav" : ""}`}
      type="button"
      aria-label={on ? "Remove from favourites" : "Add to favourites"}
      aria-pressed={on}
      onClick={onClick}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M12.1 21.35 10.6 20C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54z" />
      </svg>
    </button>
  );
}

export default function App() {
  const [view, setView] = useState<View>({ name: "home" });
  const [homeTab, setHomeTab] = useState<HomeTab>("in-progress");
  const [campaigns, setCampaigns] = useState<Campaign[]>([]);
  const [campaign, setCampaign] = useState<Campaign | null>(null);
  const [rounds, setRounds] = useState<Round[]>([]);
  const [error, setError] = useState<string | null>(null);

  const refreshCampaigns = useCallback(async () => {
    const list = await api.listCampaigns();
    setCampaigns(list);
  }, []);

  const loadCampaign = useCallback(async (campaignId: string) => {
    const [c, r] = await Promise.all([
      api.getCampaign(campaignId),
      api.listRounds(campaignId),
    ]);
    setCampaign(c);
    setRounds(r);
  }, []);

  useEffect(() => {
    if (view.name === "home") {
      refreshCampaigns().catch((e) => setError(String(e)));
    }
  }, [view, refreshCampaigns]);

  useEffect(() => {
    if (view.name === "campaign" || view.name === "round") {
      loadCampaign(view.campaignId).catch((e) => setError(String(e)));
    }
  }, [view, loadCampaign]);

  const visibleCampaigns = useMemo(() => {
    if (homeTab === "completed") return campaigns.filter((c) => c.completed);
    if (homeTab === "favourites") return campaigns.filter((c) => c.favourite);
    return campaigns.filter((c) => !c.completed);
  }, [campaigns, homeTab]);

  async function removeCampaign(id: string, name: string) {
    if (!confirm(`Delete "${name}"? This cannot be undone.`)) return;
    await api.deleteCampaign(id);
    await refreshCampaigns();
    setView({ name: "home" });
  }

  async function toggleFavourite(c: Campaign) {
    setError(null);
    try {
      const updated = await api.setCampaignFavourite(c.id, !c.favourite);
      setCampaigns((prev) =>
        prev.map((item) => (item.id === updated.id ? updated : item)),
      );
      setCampaign((current) =>
        current?.id === updated.id ? updated : current,
      );
    } catch (e) {
      setError(String(e));
    }
  }

  async function startCampaign(id: string) {
    setError(null);
    try {
      const started = await api.startCampaign(id);
      setHomeTab("in-progress");
      await refreshCampaigns();
      setView({ name: "campaign", campaignId: started.id });
    } catch (e) {
      setError(String(e));
    }
  }

  async function endCampaign(id: string) {
    if (
      !confirm(
        "End this campaign? It will move to Completed. Recorded results are kept.",
      )
    ) {
      return;
    }
    setError(null);
    try {
      await api.endCampaign(id);
      await refreshCampaigns();
      setView({ name: "home" });
    } catch (e) {
      setError(String(e));
    }
  }

  function emptyCopy(tab: HomeTab) {
    if (tab === "completed") {
      return "No completed campaigns yet. End a campaign or finish every round to see them here.";
    }
    if (tab === "favourites") {
      return "No favourite campaigns yet. Heart a campaign to keep it here.";
    }
    return "No campaigns in progress. Create one or start a favourite.";
  }

  return (
    <div className="app-shell">
      <header className="topbar">
        <div>
          <div className="brand-mark">ACE Campaign</div>
          <div className="brand-sub">Assetto Corsa Evo career campaigns</div>
        </div>
        <div className="topbar-actions">
          {view.name !== "home" && (
            <button
              className="btn btn-ghost"
              type="button"
              onClick={() => setView({ name: "home" })}
            >
              Campaigns
            </button>
          )}
          <button
            className="btn btn-ghost"
            type="button"
            onClick={() => setView({ name: "create" })}
          >
            New campaign
          </button>
        </div>
      </header>

      <main className="content">
        {error && <div className="error">{error}</div>}

        {view.name === "home" && (
          <>
            <section className="hero-home">
              <h1>ACE Campaign</h1>
              <p>
                Build multi-round race weekends, record results against the
                field, and launch sessions into Assetto Corsa Evo.
              </p>
            </section>

            <section className="panel fade-in">
              <div className="section-head">
                <div>
                  <h2 className="panel-title">Your campaigns</h2>
                  <p className="panel-copy">
                    Practice, qualifying, and race — one weekend per round.
                  </p>
                </div>
                <button
                  className="btn btn-primary"
                  type="button"
                  onClick={() => setView({ name: "create" })}
                >
                  New campaign
                </button>
              </div>

              <div className="tabs" role="tablist" aria-label="Campaign lists">
                {(
                  [
                    ["in-progress", "In progress"],
                    ["completed", "Completed"],
                    ["favourites", "Favourites"],
                  ] as const
                ).map(([id, label]) => (
                  <button
                    key={id}
                    className={`tab${homeTab === id ? " is-active" : ""}`}
                    type="button"
                    role="tab"
                    aria-selected={homeTab === id}
                    onClick={() => setHomeTab(id)}
                  >
                    {label}
                  </button>
                ))}
              </div>

              {visibleCampaigns.length === 0 ? (
                <div className="empty">{emptyCopy(homeTab)}</div>
              ) : (
                <div className="list">
                  {visibleCampaigns.map((c) => (
                    <div className="campaign-row" key={c.id}>
                      <div className="campaign-meta">
                        <strong>{c.name}</strong>
                        <span className="muted">
                          {c.practice_minutes}m / {c.qualifying_minutes}m /{" "}
                          {c.race_laps} laps · AI {c.ai_skill_min}–
                          {c.ai_skill_max}% · {c.opponent_count} opponents
                        </span>
                      </div>
                      <div className="row-actions">
                        <HeartButton
                          on={c.favourite}
                          onClick={() => toggleFavourite(c)}
                        />
                        {homeTab === "favourites" && (
                          <button
                            className="btn btn-primary"
                            type="button"
                            onClick={() => startCampaign(c.id)}
                          >
                            Start campaign
                          </button>
                        )}
                        <button
                          className={
                            homeTab === "favourites"
                              ? "btn btn-secondary"
                              : "btn btn-primary"
                          }
                          type="button"
                          onClick={() =>
                            setView({
                              name: "campaign",
                              campaignId: c.id,
                              readOnly: homeTab === "completed",
                            })
                          }
                        >
                          {homeTab === "completed" ? "View" : "View/Edit"}
                        </button>
                        {homeTab === "in-progress" && (
                          <button
                            className="btn btn-secondary"
                            type="button"
                            onClick={() => endCampaign(c.id)}
                          >
                            End campaign
                          </button>
                        )}
                        <button
                          className="btn btn-secondary"
                          type="button"
                          onClick={() => removeCampaign(c.id, c.name)}
                        >
                          Delete
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </section>
          </>
        )}

        {(view.name === "create" || view.name === "edit") && (
          <CampaignWizard
            campaignId={view.name === "edit" ? view.campaignId : undefined}
            onCancel={() =>
              setView(
                view.name === "edit"
                  ? { name: "campaign", campaignId: view.campaignId }
                  : { name: "home" },
              )
            }
            onSaved={(campaignId) => {
              refreshCampaigns();
              setView({ name: "campaign", campaignId });
            }}
          />
        )}

        {view.name === "campaign" && campaign && (
          <section className="panel fade-in">
            <div className="section-head">
              <div>
                <h2 className="panel-title">{campaign.name}</h2>
                <p className="panel-copy">
                  Shared weekend: {campaign.practice_minutes}m practice,{" "}
                  {campaign.qualifying_minutes}m qualifying, {campaign.race_laps}{" "}
                  race laps, AI {campaign.ai_skill_min}–{campaign.ai_skill_max}%
                  {campaign.one_make ? ", one-make" : ", mixed"}.
                </p>
              </div>
              <div className="row-actions">
                <HeartButton
                  on={campaign.favourite}
                  onClick={() => toggleFavourite(campaign)}
                />
                {!view.readOnly && (
                  <button
                    className="btn btn-secondary"
                    type="button"
                    onClick={() =>
                      setView({ name: "edit", campaignId: campaign.id })
                    }
                  >
                    Edit
                  </button>
                )}
                {!campaign.completed && (
                  <button
                    className="btn btn-secondary"
                    type="button"
                    onClick={() => endCampaign(campaign.id)}
                  >
                    End campaign
                  </button>
                )}
                <button
                  className="btn btn-secondary"
                  type="button"
                  onClick={() => removeCampaign(campaign.id, campaign.name)}
                >
                  Delete
                </button>
              </div>
            </div>

            <div className="list">
              {rounds.map((round) => (
                <div className="round-row" key={round.id}>
                  <div className="round-meta">
                    <strong>
                      Round {round.round_index}: {round.track_name} (
                      {round.track_layout})
                    </strong>
                    <span className="muted">
                      {round.car_name} · {round.car_class}
                    </span>
                    <span className={unlockBadgeClass(round.unlock_state)}>
                      {unlockLabel(round.unlock_state)}
                    </span>
                  </div>
                  <div className="row-actions">
                    <button
                      className="btn btn-primary"
                      type="button"
                      onClick={() =>
                        setView({
                          name: "round",
                          campaignId: campaign.id,
                          roundId: round.id,
                          readOnly: view.readOnly,
                        })
                      }
                    >
                      Open round
                    </button>
                  </div>
                </div>
              ))}
            </div>
          </section>
        )}

        {view.name === "round" && campaign && (
          <RoundDetailView
            campaign={campaign}
            roundId={view.roundId}
            onBack={() =>
              setView({
                name: "campaign",
                campaignId: view.campaignId,
                readOnly: view.readOnly,
              })
            }
            onChanged={() => loadCampaign(view.campaignId)}
          />
        )}
      </main>
    </div>
  );
}
