export const COUNTRY_NAMES: Record<string, string> = {
  AT: "Austria",
  AU: "Australia",
  BE: "Belgium",
  DE: "Germany",
  FR: "France",
  GB: "United Kingdom",
  IT: "Italy",
  JP: "Japan",
  KR: "South Korea",
  US: "United States",
  ZA: "South Africa",
};

export function countryName(code: string): string {
  return COUNTRY_NAMES[code] ?? code;
}

export function uniqueSorted<T>(
  items: T[],
  key: (item: T) => string,
  label: (value: string) => string = (value) => value,
): string[] {
  return [...new Set(items.map(key).filter(Boolean))].sort((a, b) =>
    label(a).localeCompare(label(b)),
  );
}
