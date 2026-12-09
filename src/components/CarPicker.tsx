import { useEffect, useMemo, useRef, useState } from "react";
import { countryName, uniqueSorted } from "../lib/countries";
import type { CatalogCar } from "../types";
import { CarLogo } from "./CarLogo";

export function CarPicker({
  cars,
  value,
  onChange,
}: {
  cars: CatalogCar[];
  value: string;
  onChange: (id: string) => void;
}) {
  const selected = cars.find((c) => c.id === value);
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [classFilter, setClassFilter] = useState("");
  const [countryFilter, setCountryFilter] = useState("");
  const rootRef = useRef<HTMLDivElement>(null);
  const searchRef = useRef<HTMLInputElement>(null);

  const classes = useMemo(() => uniqueSorted(cars, (c) => c.class_name), [cars]);
  const countries = useMemo(
    () => uniqueSorted(cars, (c) => c.country, countryName),
    [cars],
  );

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return cars.filter((c) => {
      if (classFilter && c.class_name !== classFilter) return false;
      if (countryFilter && c.country !== countryFilter) return false;
      if (!q) return true;
      return (
        c.name.toLowerCase().includes(q) ||
        c.class_name.toLowerCase().includes(q) ||
        countryName(c.country).toLowerCase().includes(q)
      );
    });
  }, [cars, query, classFilter, countryFilter]);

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
            <CarLogo carId={selected.id} />
            <span className="catalog-picker-copy">
              <strong>{selected.name}</strong>
              <span className="muted">{countryName(selected.country)}</span>
            </span>
            <span className="badge badge-class">{selected.class_name}</span>
          </span>
        ) : (
          <span className="muted">Select car</span>
        )}
      </button>
      {open ? (
        <div className="catalog-picker-panel">
          <input
            ref={searchRef}
            className="catalog-picker-search"
            placeholder="Search cars"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            aria-label="Search cars"
          />
          <div className="catalog-picker-filters">
            <label>
              Class
              <select
                value={classFilter}
                onChange={(e) => setClassFilter(e.target.value)}
              >
                <option value="">All</option>
                {classes.map((item) => (
                  <option key={item} value={item}>
                    {item}
                  </option>
                ))}
              </select>
            </label>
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
              filtered.map((car) => (
                <button
                  key={car.id}
                  type="button"
                  role="option"
                  aria-selected={car.id === value}
                  className={`catalog-picker-option${car.id === value ? " is-selected" : ""}`}
                  onClick={() => {
                    onChange(car.id);
                    setOpen(false);
                    setQuery("");
                  }}
                >
                  <CarLogo carId={car.id} />
                  <span className="catalog-picker-copy">
                    <strong>{car.name}</strong>
                    <span className="muted">{countryName(car.country)}</span>
                  </span>
                  <span className="badge badge-class">{car.class_name}</span>
                </button>
              ))
            ) : (
              <div className="muted catalog-picker-empty">No cars match.</div>
            )}
          </div>
        </div>
      ) : null}
    </div>
  );
}
