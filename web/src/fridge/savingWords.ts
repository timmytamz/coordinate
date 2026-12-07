import type { ItemView, SavedFor } from "../api/household.types";
import { shortDate } from "../time/formatting";

const FRACTIONS: Record<string, string> = { "0.5": "½", "0.25": "¼", "0.75": "¾" };
const AMOUNT_DECIMALS = 2;

function savingsOf(item: ItemView): SavedFor[] {
  return item.saved_for ?? [];
}

function tidy(amount: number): string {
  return Number(amount.toFixed(AMOUNT_DECIMALS)).toString();
}

function savedAmount(item: ItemView): number {
  return savingsOf(item).reduce((total, saving) => total + (saving.amount ? parseFloat(saving.amount) || 0 : 0), 0);
}

export function amountWords(amount: string): string {
  const [number, ...unit] = amount.split(" ");
  const whole = Math.trunc(Number(number));
  const fraction = FRACTIONS[tidy(Number(number) - whole)];
  if (Number.isNaN(whole) || !fraction) return amount;
  return [`${whole > 0 ? whole : ""}${fraction}`, ...unit].join(" ");
}

function shortBy(item: ItemView): string {
  return tidy(savedAmount(item) - item.quantity);
}

export function savedSummary(item: ItemView): string {
  if (savingsOf(item).length === 0) return "";
  if (item.is_over_saved) return `${tidy(savedAmount(item))} saved · short ${shortBy(item)}`;
  if (item.free <= 0) return "all saved";
  return `${amountWords(tidy(item.free))} free`;
}

export function savedChip(item: ItemView): string | null {
  const savings = savingsOf(item);
  if (savings.length === 0) return null;
  if (item.is_over_saved) return `Short ${shortBy(item)}`;
  const savers = new Set(savings.map((saving) => saving.by));
  if (item.free <= 0 && savers.size === 1) return `Saved · ${savings[0].by}`;
  return `${amountWords(tidy(item.quantity - item.free))} saved`;
}

export function savingTitle(saving: SavedFor): string {
  return `${saving.by} · ${saving.purpose}`;
}

export function savingDetails(saving: SavedFor): string {
  const parts = [saving.amount ? amountWords(saving.amount) : "some", saving.day ? shortDate(saving.day) : null, saving.meal_plan_id ? "meal plan" : null];
  return parts.filter(Boolean).join(" · ");
}

export function shortfallNote(name: string, shortBy: string): string {
  return `Only part was free. To have enough, buy ${amountWords(shortBy)} more ${name}.`;
}

export function howMuchLabel(unit: string): string {
  return unit.trim() ? `How much to save (${unit.trim()})` : "How many to save";
}

export function freeNow(item: ItemView): string {
  const free = [amountWords(tidy(item.free)), item.unit.trim()].filter(Boolean).join(" ");
  return `${free} is free right now. Ask for more and it saves what’s free and tells you how much to buy.`;
}
