import type { AiLinkStatus, ChangeLine, ChatLine, LinkedAi } from "../api/talk.types";
import type { ApiProblem } from "../api/problems";

export interface LinkedProps {
  onLinked: (status: AiLinkStatus) => void;
}

export interface LinkYourAiProps extends LinkedProps {
  status: AiLinkStatus;
}

export type DockState = "closed" | "open" | "small";

export interface TalkControls {
  status: AiLinkStatus | null;
  talking: Talking;
  listening: Listening;
  dock: DockState;
  showDock: (dock: DockState) => void;
  onLinked: (status: AiLinkStatus) => void;
  onUnlinked: () => void;
}

export interface ConversationProps {
  linked: LinkedAi;
  controls: TalkControls;
}

export interface Talking {
  lines: ChatLine[];
  isWorking: boolean;
  problem: ApiProblem | null;
  undone: ReadonlySet<string>;
  say: (text: string, wasSpoken: boolean) => Promise<void>;
  answer: (waitingId: string, isYes: boolean) => Promise<void>;
  undo: (change: ChangeLine) => Promise<void>;
  startNew: () => void;
  open: (chatId: string) => Promise<void>;
}

export interface ChatLinesProps {
  talking: Talking;
}

export interface ComposerProps {
  isWorking: boolean;
  listening: Listening;
  onSay: (text: string, wasSpoken: boolean) => void;
}

export interface ChatsViewProps {
  aiName: string;
  onOpen: (chatId: string) => void;
  onNewChat: () => void;
  onShowYourAi: () => void;
}

export interface YourAiViewProps {
  linked: LinkedAi;
  onBack: () => void;
  onUnlinked: () => void;
}

export interface Listening {
  isAvailable: boolean;
  isListening: boolean;
  start: () => void;
  stop: () => void;
}
