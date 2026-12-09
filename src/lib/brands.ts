const BRANDS: Array<{ id: string; name: string }> = [
  { id: "alfa_romeo", name: "Alfa Romeo" },
  { id: "lamborghini", name: "Lamborghini" },
  { id: "volkswagen", name: "Volkswagen" },
  { id: "mercedes", name: "Mercedes-Benz" },
  { id: "chevrolet", name: "Chevrolet" },
  { id: "caterham", name: "Caterham" },
  { id: "maserati", name: "Maserati" },
  { id: "porsche", name: "Porsche" },
  { id: "ferrari", name: "Ferrari" },
  { id: "hyundai", name: "Hyundai" },
  { id: "nissan", name: "Nissan" },
  { id: "toyota", name: "Toyota" },
  { id: "peugeot", name: "Peugeot" },
  { id: "renault", name: "Renault" },
  { id: "alpine", name: "Alpine" },
  { id: "abarth", name: "Abarth" },
  { id: "lancia", name: "Lancia" },
  { id: "dallara", name: "Dallara" },
  { id: "mazda", name: "Mazda" },
  { id: "honda", name: "Honda" },
  { id: "lotus", name: "Lotus" },
  { id: "audi", name: "Audi" },
  { id: "bmw", name: "BMW" },
  { id: "ford", name: "Ford" },
  { id: "mini", name: "Mini" },
  { id: "ktm", name: "KTM" },
];

export function carBrand(carId: string): { id: string; name: string } {
  return BRANDS.find((brand) => carId.startsWith(brand.id)) ?? {
    id: "unknown",
    name: "Car",
  };
}
