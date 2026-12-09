import { carBrand } from "../lib/brands";

const FALLBACK_EXT: Record<string, string> = {
  lancia: "png",
};

export function CarLogo({
  carId,
  title,
}: {
  carId: string;
  title?: string;
}) {
  const brand = carBrand(carId);
  const label = title ?? brand.name;
  const ext = FALLBACK_EXT[brand.id] ?? "svg";
  return (
    <img
      className="car-logo"
      src={`${import.meta.env.BASE_URL}logos/${brand.id}.${ext}`}
      alt={label}
      title={label}
    />
  );
}
