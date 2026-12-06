import type { AiLinkStatus, ChangeLine, ChatLine, LinkedAi } from "../api/talk.types";
import type { ApiProblem } from "../api/problems";
import type { TalkView } from "./talk.types";

export interface LinkedProps {
  onLinked: (status: AiLinkStatus) => void;
}

export interface LinkYourAiProps extends LinkedProps {
  status: AiLinkStatus;
}

export interface ConversationProps {
  linked: LinkedAi;
  talking: Talking;
  onShow: (view: TalkView) => void;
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
  onSay: (text: string, wasSpoken: boolean) => void;
}

export interface ChatsViewProps {
  onOpen: (chatId: string) => void;
  onNewChat: () => void;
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
