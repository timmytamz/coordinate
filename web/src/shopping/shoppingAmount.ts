import type { ShoppingDraft, ShoppingEntry, ShoppingSection } from "../api/household.types";
import { amountWords } from "../fridge/savingWords";
import { amountToSend } from "../ui/howMany";
import type { HowMany } from "../ui/ui.types";

export function shoppingAmount(entry: Pick<ShoppingEntry, "quantity" | "unit">): string {
  return amountWords([entry.quantity, entry.unit?.trim()].filter(Boolean).join(" "));
}

export function shoppingDraftFor(name: string, section: ShoppingSection, howMany: HowMany): ShoppingDraft {
  return { name: name.trim(), section, quantity: amountToSend(howMany.typed), unit: howMany.unit.trim() };
}
