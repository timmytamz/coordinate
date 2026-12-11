const CENTS_IN_A_DOLLAR = 100;
const NOON = 12;
const MONEY = new Intl.NumberFormat("en-AU", { style: "currency", currency: "AUD" });

export function dollars(cents: number, currency = "AUD"): string {
  if (currency === "AUD") return MONEY.format(cents / CENTS_IN_A_DOLLAR);
  try {
    return new Intl.NumberFormat("en-AU", { style: "currency", currency }).format(cents / CENTS_IN_A_DOLLAR);
  } catch {
    return MONEY.format(cents / CENTS_IN_A_DOLLAR);
  }
}

export function centsFromTyped(typed: string): number | null {
  const amount = Number(typed.replace(/[$,\s]/g, ""));
  return typed.trim() === "" || !Number.isFinite(amount) ? null : Math.round(amount * CENTS_IN_A_DOLLAR);
}

export function countdownWords(daysToGo: number, isOver: boolean): string {
  if (isOver) return "been and gone";
  if (daysToGo < 0) return "on now";
  if (daysToGo === 0) return "today";
  if (daysToGo === 1) return "tomorrow";
  return `in ${daysToGo} days`;
}

function asDate(day: string): Date {
  return new Date(`${day}T00:00:00Z`);
}

function weekdayAndDate(day: string): string {
  const date = asDate(day);
  return `${date.toLocaleDateString("en-AU", { weekday: "short", timeZone: "UTC" })} ${date.getUTCDate()}`;
}

function month(day: string): string {
  return asDate(day).toLocaleDateString("en-AU", { month: "short", timeZone: "UTC" });
}

export function tripDates(startsOn: string, endsOn: string | null): string {
  if (!endsOn || endsOn === startsOn) return `${weekdayAndDate(startsOn)} ${month(startsOn)}`;
  const firstMonth = month(startsOn) === month(endsOn) ? "" : ` ${month(startsOn)}`;
  return `${weekdayAndDate(startsOn)}${firstMonth} – ${weekdayAndDate(endsOn)} ${month(endsOn)}`;
}

export function dayParts(day: string): { weekday: string; date: number } {
  const date = asDate(day);
  return { weekday: date.toLocaleDateString("en-AU", { weekday: "short", timeZone: "UTC" }), date: date.getUTCDate() };
}

export function planTime(time: string): string {
  const [hours, minutes] = time.split(":").map(Number);
  const twelveHour = hours % NOON === 0 ? NOON : hours % NOON;
  return `${twelveHour}:${String(minutes).padStart(2, "0")} ${hours < NOON ? "am" : "pm"}`;
}

export function packedWords(packed: number, total: number): string {
  return `${packed} of ${total} packed`;
}
