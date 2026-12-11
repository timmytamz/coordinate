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

export const SPEECH_PRIVACY = "Uses your browser’s speech service. Typed text isn’t sent until you press Send.";
export const DATA_SHARING = "Your messages and needed household details go to your chosen AI under your account. Your AI provider bills you directly.";
export const SUBSCRIPTIONS_NOTE = "Consumer plans (Claude Pro, ChatGPT Plus, SuperGrok) don’t work here—use OpenRouter or an API key.";
