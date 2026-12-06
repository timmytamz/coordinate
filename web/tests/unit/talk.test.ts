import { openRouterCodeIn, withoutOpenRouterCode } from "../../src/talk/openRouterReturn";
import { problemWording, keyStepsFor, KEY_PROVIDERS } from "../../src/talk/talkWording";
import { chooseVoice, voiceToUse } from "../../src/talk/voiceChoice";
import { listeningEngine } from "../../src/talk/listeningEngine";
import { linesAfterReply } from "../../src/talk/chatLines";
import type { ChatLine } from "../../src/api/talk.types";

describe("coming back from signing in with OpenRouter", () => {
  it("reads the code OpenRouter adds to the Talk page address", () => {
    expect(openRouterCodeIn("?code=or-code-123")).toBe("or-code-123");
  });

  it("finds no code on a plain visit", () => {
    expect(openRouterCodeIn("")).toBeNull();
  });

  it("tidies the code away from the address once it is used", () => {
    expect(withoutOpenRouterCode("/talk?code=or-code-123")).toBe("/talk");
  });
});

describe("what a problem with your AI says", () => {
  it.each([
    ["ai_out_of_credit", "Top up"],
    ["ai_link_broken", "Fix the link"],
    ["ai_did_not_answer", "Try again"],
  ])("for %s it offers %s", (code, action) => {
    expect(problemWording(code, "OpenRouter said there’s no money left.").action).toBe(action);
  });

  it("keeps the AI's own words so people know what happened", () => {
    expect(problemWording("ai_did_not_answer", "Claude didn't answer in time. Nothing was changed.").text).toBe("Claude didn't answer in time. Nothing was changed.");
  });
});

describe("where to get a key", () => {
  it("offers Claude, ChatGPT, Grok and Gemini", () => {
    expect(KEY_PROVIDERS.map((choice) => choice.label)).toEqual(["Claude", "ChatGPT", "Grok", "Gemini"]);
  });

  it("sends Claude users to the Anthropic console", () => {
    expect(keyStepsFor("anthropic").address).toBe("https://console.anthropic.com/settings/keys");
  });
});

describe("which voice reads replies aloud", () => {
  beforeEach(() => window.localStorage.clear());

  it("uses the natural voice when the linked AI can speak and nothing was chosen", () => {
    expect(voiceToUse(true)).toBe("natural");
  });

  it("uses the device's voice when the AI can't speak", () => {
    expect(voiceToUse(false)).toBe("device");
  });

  it("falls back to the device's voice if natural was chosen but the AI can no longer speak", () => {
    chooseVoice("natural");

    expect(voiceToUse(false)).toBe("device");
  });

  it("remembers that the person wants no voice", () => {
    chooseVoice("off");

    expect(voiceToUse(true)).toBe("off");
  });
});

describe("listening with the browser", () => {
  it("finds no listening in a browser without speech recognition", () => {
    expect(listeningEngine({})).toBeNull();
  });

  it("uses Safari's and Chrome's prefixed speech recognition", () => {
    class PrefixedRecognition {}

    expect(listeningEngine({ webkitSpeechRecognition: PrefixedRecognition })).toBe(PrefixedRecognition);
  });
});

describe("a chat after your AI replies", () => {
  const said = (text: string, speaker: "person" | "ai"): ChatLine => ({ speaker, text, said_at: "2026-12-06T09:41:00", changes: [], waiting_change: null });

  it("adds what you said and then the reply", () => {
    expect(linesAfterReply([], "Who has the bins?", said("Sam does.", "ai"), "2026-12-06T09:41:00").map((line) => line.text)).toEqual(["Who has the bins?", "Sam does."]);
  });
});
