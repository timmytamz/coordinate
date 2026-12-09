export type AskState = "waiting" | "allowed" | "done" | "said_no" | "taken_back" | "ran_out";
export type AskAnswer = "allow" | "refuse" | "take-back";

export interface Ask {
  id: string;
  agent: string | null;
  wants: string;
  question: string;
  words: string;
  cannot_be_undone: boolean;
  state: AskState;
  asked_at: string;
  answered_at: string | null;
}

export interface Asks {
  asks: Ask[];
}
