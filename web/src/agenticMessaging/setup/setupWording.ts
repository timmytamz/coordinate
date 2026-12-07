import { usDollars } from "../seatWording";
import type { MostItCanCost, OtherAgentLimit } from "./setupWording.types";

const DAYS_IN_A_MONTH = 30;

function limitOrNothing(limit: number): number {
  return Number.isFinite(limit) && limit > 0 ? limit : 0;
}

function otherAgentsLine(limit: number, otherAgents: OtherAgentLimit[]): string {
  if (otherAgents.length === 0) return "Each agent has its own limit. Add another on a key and the most goes up by its limit.";
  const allAgents = otherAgents.reduce((total, other) => total + limitOrNothing(other.limit), limit);
  const names = otherAgents.map((other) => other.agent).join(" and ");
  const verb = otherAgents.length > 1 ? "are" : "is";
  return `${names} ${verb} on a key too, so the most for all agents is ${usDollars(allAgents)} a day.`;
}

export function mostItCanCost(dailyLimit: number, otherAgents: OtherAgentLimit[]): MostItCanCost {
  const limit = limitOrNothing(dailyLimit);
  return {
    perDay: usDollars(limit),
    perMonth: `At most about US$${Math.round(limit * DAYS_IN_A_MONTH)} a month, only if the limit is hit every day.`,
    withOtherAgents: otherAgentsLine(limit, otherAgents),
  };
}

export function setupProgressLabel(doneCount: number, stepCount: number): string {
  return `${doneCount} of ${stepCount} done`;
}

export function setupButtonLabel(doneCount: number, stepCount: number): string {
  return `Set up agents · ${doneCount} of ${stepCount}`;
}
