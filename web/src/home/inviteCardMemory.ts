const INVITE_CARD_HIDDEN = "coordinate.invite-card.hidden";

function keyFor(householdId: string): string {
  return `${INVITE_CARD_HIDDEN}.${householdId}`;
}

export function hideInviteCard(householdId: string): void {
  localStorage.setItem(keyFor(householdId), "yes");
}

export function isInviteCardHidden(householdId: string): boolean {
  return localStorage.getItem(keyFor(householdId)) !== null;
}
