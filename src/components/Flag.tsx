import { countryName } from "../lib/countries";

export function Flag({
  country,
  title,
}: {
  country?: string | null;
  title?: string;
}) {
  if (!country) return null;
  const code = country.trim().toUpperCase();
  if (!/^[A-Z]{2}$/.test(code)) return null;
  const label = title ?? countryName(code);
  return (
    <img
      className="flag"
      src={`${import.meta.env.BASE_URL}flags/${code.toLowerCase()}.svg`}
      alt={label}
      title={label}
    />
  );
}
