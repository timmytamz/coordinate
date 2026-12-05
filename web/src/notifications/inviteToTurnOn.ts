import type { TurnOnInviteFacts } from "./inviteToTurnOn.types";

export function invitesToTurnOn(facts: TurnOnInviteFacts): boolean {
  return !facts.wasDismissed && !facts.alreadyGetsBannersSomewhere && (facts.deviceState === "off" || facts.deviceState === "asking");
}
