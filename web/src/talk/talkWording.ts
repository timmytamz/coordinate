import type { AiProvider } from "../api/talk.types";
import type { KeyProviderChoice, KeySteps, ProblemWording } from "./talk.types";

export const KEY_PROVIDERS: KeyProviderChoice[] = [
  { provider: "anthropic", label: "Claude" },
  { provider: "openai", label: "ChatGPT" },
  { provider: "xai", label: "Grok" },
  { provider: "google", label: "Gemini" },
];

const KEY_STEPS: Partial<Record<AiProvider, KeySteps>> = {
  anthropic: { address: "https://console.anthropic.com/settings/keys", where: "console.anthropic.com › API keys" },
  openai: { address: "https://platform.openai.com/api-keys", where: "platform.openai.com › API keys" },
  xai: { address: "https://console.x.ai", where: "console.x.ai › API keys" },
  google: { address: "https://aistudio.google.com/apikey", where: "aistudio.google.com › Get API key" },
};

export function keyStepsFor(provider: AiProvider): KeySteps {
  return KEY_STEPS[provider] ?? KEY_STEPS.anthropic!;
}

const ACTIONS: Record<string, string> = {
  ai_out_of_credit: "Top up",
  ai_link_broken: "Fix the link",
  link_your_ai: "Link your AI",
};

export function problemWording(code: string | null, text: string): ProblemWording {
  return { text, action: ACTIONS[code ?? ""] ?? "Try again" };
}

export const YOUR_AI_ADDRESS = "/talk#your-ai";

export const SUGGESTIONS = [
  "Who’s doing the bins this week?",
  "We’re out of milk and eggs",
  "What can we cook with what’s in the fridge?",
  "Remind me to call the plumber at 5",
];

export const SPEECH_PRIVACY = "Your browser’s speech service hears your voice (Google in Chrome, Apple in Safari). Typing sends nothing until you press Send.";
export const DATA_SHARING = "What you say, and the household details it needs (names, chores, items), go to the AI you pick, under your own account. Your AI company bills you for what you use.";
export const SUBSCRIPTIONS_NOTE = "Claude Pro, SuperGrok and ChatGPT Plus subscriptions can’t be used by other apps, only these accounts and keys.";
