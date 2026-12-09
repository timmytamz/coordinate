import type { Ask, AskAnswer } from "../api/asks.types";

export interface AskAnswering {
  asks: Ask[];
  hasLoaded: boolean;
  answer: (ask: Ask, answer: AskAnswer) => Promise<void>;
}

export interface AskCardProps {
  ask: Ask;
  onReview: (ask: Ask) => void;
  onTakeBack: (ask: Ask) => void;
}

export interface AskSheetProps {
  ask: Ask;
  onAnswer: (answer: AskAnswer) => Promise<void>;
  onClose: () => void;
}
