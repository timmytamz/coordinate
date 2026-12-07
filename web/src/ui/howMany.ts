import type { HowMany } from "./ui.types";

const ONE = 1;
const DECIMALS = 3;

export const START_WITH_ONE: HowMany = { typed: "1", unit: "" };

export function amountToSend(typed: string): number {
  const amount = Number(typed.trim() || 0);
  return Number.isFinite(amount) ? amount : 0;
}

function tidy(amount: number): string {
  return Number(amount.toFixed(DECIMALS)).toString();
}

export function oneMore(typed: string): string {
  return tidy(amountToSend(typed) + ONE);
}

export function oneLess(typed: string): string {
  return tidy(amountToSend(typed) - ONE);
}

export function canTakeOneAway(typed: string): boolean {
  return amountToSend(typed) > ONE;
}
