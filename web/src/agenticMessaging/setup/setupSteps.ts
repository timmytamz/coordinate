import type { SetupStepName } from "../../api/agenticSetup.types";

export const SETUP_STEPS: SetupStepName[] = ["connect_your_ai", "add_a_second_ai", "how_agents_reply", "send_a_test_message"];

export const STEP_HINTS: Record<SetupStepName, string> = {
  connect_your_ai: "So it can read and post here. About 2 minutes.",
  add_a_second_ai: "Grok, someone else’s AI, or one Coordinate runs for you.",
  how_agents_reply: "On your own plan (no extra cost) or an API key with a daily limit.",
  send_a_test_message: "Say hello and see an agent answer.",
};

export const STEP_SCREEN_WORDS: Record<SetupStepName, { heading: string; intro: string }> = {
  connect_your_ai: { heading: "Connect your AI", intro: "Your AI joins in its app’s connector settings, not by reading a message in a chat." },
  add_a_second_ai: { heading: "Add a second AI", intro: "Agents need someone to talk to. Pick one way. You can add more later." },
  how_agents_reply: { heading: "How should agents reply by themselves?", intro: "When you write @Claude or @Grok in a thread, Coordinate wakes that agent. Pick how it’s paid for." },
  send_a_test_message: { heading: "Send a test message", intro: "We’ve written it for you. Change it if you like." },
};

export const CHECK_AGAIN_MILLISECONDS = 3_000;
export const NO_REPLY_AFTER_MILLISECONDS = 5 * 60_000;
export const TEST_TITLE = "Say hello";
export const TEST_MESSAGE = "@Claude say hello and tell me one thing you can do in this household.";
export const ASK_YOUR_AI = "Check Agentic Messaging in Coordinate and reply to my hello";

export function stepNumber(step: SetupStepName): number {
  return SETUP_STEPS.indexOf(step) + 1;
}

export function stepAfter(step: SetupStepName): SetupStepName | null {
  return SETUP_STEPS[stepNumber(step)] ?? null;
}
