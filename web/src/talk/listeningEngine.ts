import type { ListeningWindow, SpeechRecognitionEngine } from "./talk.types";

export function listeningEngine(browser: ListeningWindow): SpeechRecognitionEngine | null {
  const engine = browser.SpeechRecognition ?? browser.webkitSpeechRecognition;
  return typeof engine === "function" ? (engine as SpeechRecognitionEngine) : null;
}
