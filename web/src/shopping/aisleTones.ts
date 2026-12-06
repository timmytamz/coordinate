import { toneClass } from "../ui/tones";

const AISLE_ZONES: Record<string, string> = {
  fruit_veg: "salmon", bakery: "salmon", deli: "salmon", meat_seafood: "salmon",
  pantry: "butter", breakfast: "butter", snacks: "butter", drinks: "butter",
  health_beauty: "pink", baby: "pink", cleaning: "pink", pets: "pink",
  dairy_eggs: "sky", frozen: "sky",
};

export function aisleToneClass(aisle: string): string {
  return toneClass(AISLE_ZONES[aisle] ?? "stone");
}
