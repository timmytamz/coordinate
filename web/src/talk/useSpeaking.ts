import { useRef } from "react";
import { talkApi } from "../api/talk";
import { voiceToUse } from "./voiceChoice";

function speakOnDevice(text: string): void {
  if (!("speechSynthesis" in window)) return;
  window.speechSynthesis.cancel();
  window.speechSynthesis.speak(new SpeechSynthesisUtterance(text));
}

export function useSpeaking(canSpeak: boolean) {
  const playing = useRef<HTMLAudioElement | null>(null);
  const playNatural = async (text: string) => {
    const sound = await talkApi.speech(text);
    playing.current?.pause();
    const url = URL.createObjectURL(sound);
    const audio = new Audio(url);
    audio.onended = () => URL.revokeObjectURL(url);
    audio.onerror = () => URL.revokeObjectURL(url);
    playing.current = audio;
    await audio.play();
  };
  return async (text: string) => {
    const voice = voiceToUse(canSpeak);
    if (voice === "off") return;
    if (voice === "device") return speakOnDevice(text);
    await playNatural(text).catch(() => speakOnDevice(text));
  };
}
