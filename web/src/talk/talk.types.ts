import type { AiProvider } from "../api/talk.types";

export type VoiceChoice = "natural" | "device" | "off";

export type TalkView = "talk" | "chats" | "your-ai";

export interface KeyProviderChoice {
  provider: AiProvider;
  label: string;
}

export interface KeySteps {
  address: string;
  where: string;
}

export interface ProblemWording {
  text: string;
  action: string;
}

export interface HeardSpeech {
  results: ArrayLike<ArrayLike<{ transcript: string }>>;
}

export interface ListeningSession {
  lang: string;
  interimResults: boolean;
  onresult: ((heard: HeardSpeech) => void) | null;
  onend: (() => void) | null;
  start: () => void;
  stop: () => void;
}

export type SpeechRecognitionEngine = new () => ListeningSession;

export interface ListeningWindow {
  SpeechRecognition?: unknown;
  webkitSpeechRecognition?: unknown;
}
