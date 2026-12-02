import "./styles.css";

export default function App() {
  return (
    <div className="app-shell">
      <header className="topbar">
        <div>
          <div className="brand-mark">ACE Campaign</div>
          <div className="brand-sub">Assetto Corsa Evo career campaigns</div>
        </div>
      </header>

      <main className="content">
        <section className="hero-home">
          <h1>ACE Campaign</h1>
          <p>
            Build multi-round race weekends, lock progression behind podiums,
            and launch sessions into Assetto Corsa Evo.
          </p>
        </section>

        <section className="panel">
          <h2 className="panel-title">Phase 1 scaffold</h2>
          <p className="panel-copy">
            App shell is ready. Next phase: campaigns, rounds, and SQLite
            persistence.
          </p>
          <div className="empty">No campaigns yet — coming in Phase 2.</div>
        </section>
      </main>
    </div>
  );
}
