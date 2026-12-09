import { useEffect, useMemo, useRef, useState } from "react";
import { countryName, uniqueSorted } from "../lib/countries";
import type { CatalogTrack } from "../types";
import { Flag } from "./Flag";

export function TrackPicker({
  tracks,
  value,
  onChange,
}: {
  tracks: CatalogTrack[];
  value: string;
  onChange: (id: string) => void;
}) {
  const selected = tracks.find((t) => t.id === value);
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [countryFilter, setCountryFilter] = useState("");
  const rootRef = useRef<HTMLDivElement>(null);
  const searchRef = useRef<HTMLInputElement>(null);

  const countries = useMemo(
    () => uniqueSorted(tracks, (t) => t.country, countryName),
    [tracks],
  );

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return tracks.filter((t) => {
      if (countryFilter && t.country !== countryFilter) return false;
      if (!q) return true;
      return (
        t.name.toLowerCase().includes(q) ||
        t.layout.toLowerCase().includes(q) ||
        countryName(t.country).toLowerCase().includes(q)
      );
    });
  }, [tracks, query, countryFilter]);

  useEffect(() => {
    if (!open) return;
    searchRef.current?.focus();
    function onDoc(e: MouseEvent) {
      if (!rootRef.current?.contains(e.target as Node)) setOpen(false);
    }
    function onKey(e: KeyboardEvent) {
      if (e.key === "Escape") setOpen(false);
    }
    document.addEventListener("mousedown", onDoc);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("mousedown", onDoc);
      document.removeEventListener("keydown", onKey);
    };
  }, [open]);

  return (
    <div className={`catalog-picker${open ? " is-open" : ""}`} ref={rootRef}>
      <button
        type="button"
        className="catalog-picker-trigger"
        aria-haspopup="listbox"
        aria-expanded={open}
        onClick={() => setOpen((v) => !v)}
      >
        {selected ? (
          <span className="catalog-picker-choice">
            <Flag country={selected.country} />
            <span className="catalog-picker-copy">
              <strong>{selected.name}</strong>
              <span className="muted">{selected.layout}</span>
            </span>
          </span>
        ) : (
          <span className="muted">Select track</span>
        )}
      </button>
      {open ? (
        <div className="catalog-picker-panel">
          <input
            ref={searchRef}
            className="catalog-picker-search"
            placeholder="Search tracks"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            aria-label="Search tracks"
          />
          <div className="catalog-picker-filters">
            <label>
              Country
              <select
                value={countryFilter}
                onChange={(e) => setCountryFilter(e.target.value)}
              >
                <option value="">All</option>
                {countries.map((item) => (
                  <option key={item} value={item}>
                    {countryName(item)}
                  </option>
                ))}
              </select>
            </label>
          </div>
          <div className="catalog-picker-list" role="listbox">
            {filtered.length ? (
              filtered.map((track) => (
                <button
                  key={track.id}
                  type="button"
                  role="option"
                  aria-selected={track.id === value}
                  className={`catalog-picker-option${track.id === value ? " is-selected" : ""}`}
                  onClick={() => {
                    onChange(track.id);
                    setOpen(false);
                    setQuery("");
                  }}
                >
                  <Flag country={track.country} />
                  <span className="catalog-picker-copy">
                    <strong>{track.name}</strong>
                    <span className="muted">
                      {track.layout} · {countryName(track.country)}
                    </span>
                  </span>
                </button>
              ))
            ) : (
              <div className="muted catalog-picker-empty">No tracks match.</div>
            )}
          </div>
        </div>
      ) : null}
    </div>
  );
}
