export type InvitePrompt = "card" | "button" | "nothing";

export interface InvitePromptFacts {
  isOwner: boolean;
  peopleCount: number;
  isCardHidden: boolean;
}
