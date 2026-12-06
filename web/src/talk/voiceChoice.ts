import type { VoiceChoice } from "./talk.types";

const STORED_VOICE = "coordinate.talk-voice";

export function chooseVoice(choice: VoiceChoice): void {
  window.localStorage.setItem(STORED_VOICE, choice);
}

export function voiceToUse(canSpeak: boolean): VoiceChoice {
  const stored = window.localStorage.getItem(STORED_VOICE) as VoiceChoice | null;
  if (stored === "off") return "off";
  if (stored === "device") return "device";
  return canSpeak ? "natural" : "device";
}
