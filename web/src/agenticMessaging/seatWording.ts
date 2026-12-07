import type { ModelChoice, SeatView } from "../api/agentSeats.types";

const SMALLEST_SHOWN = 0.01;

export function usDollars(amount: number): string {
  if (amount > 0 && amount < SMALLEST_SHOWN) return "under US$0.01";
  return `US$${amount.toFixed(2)}`;
}

export function pricePerMillion(choice: ModelChoice): string {
  return `$${choice.us_dollars_per_million_read} / $${choice.us_dollars_per_million_written} per 1M tokens in / out`;
}

export function repliesForLimit(limit: number, choice: ModelChoice | undefined): string {
  if (!choice || choice.us_dollars_per_reply <= 0) return "";
  return `≈ ${Math.floor(limit / choice.us_dollars_per_reply)} ${choice.label} replies`;
}

export function seatState(seat: SeatView): string {
  if (seat.key_stopped_working) return "Key stopped working";
  if (seat.is_paused) return "Paused";
  if (seat.limit_reached) return "Limit reached today";
  return "On";
}

export function paysWithText(seat: SeatView): string {
  const company = { anthropic: "Anthropic", xai: "xAI", openrouter: "OpenRouter" }[seat.pays_with];
  return `${seat.key_owner}'s ${company} key · ${seat.model}`;
}

export function spentShare(seat: SeatView): number {
  if (seat.daily_limit_us_dollars <= 0) return 100;
  return Math.min(100, Math.round((seat.spent_today_us_dollars / seat.daily_limit_us_dollars) * 100));
}
