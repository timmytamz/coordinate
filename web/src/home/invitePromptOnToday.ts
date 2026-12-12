import type { InvitePrompt, InvitePromptFacts } from "./invitePromptOnToday.types";

export function invitePromptOnToday({ isOwner, peopleCount, isCardHidden }: InvitePromptFacts): InvitePrompt {
  if (!isOwner) return "nothing";
  const livesAlone = peopleCount <= 1;
  return livesAlone && !isCardHidden ? "card" : "button";
}
