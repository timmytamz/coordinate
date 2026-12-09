import { ApiProblem } from "../../src/api/problems";
import type { Ask } from "../../src/api/asks.types";
import { answerProblemWords, asksOnCards, askedLine, stateLabel, stateTone } from "../../src/asks/asksWording";

function anAsk(changes: Partial<Ask>): Ask {
  return {
    id: "ask-1",
    agent: "Claude",
    wants: "Claude wants to delete Our place",
    question: "Let Claude delete Our place?",
    words: "Everything in Our place is deleted for good.",
    cannot_be_undone: true,
    state: "waiting",
    asked_at: "2026-12-05T08:00:00",
    answered_at: null,
    ...changes,
  };
}

describe("what each ask is called", () => {
  it.each([
    ["waiting", "Waiting for your answer"],
    ["allowed", "Allowed once"],
    ["done", "Done"],
    ["said_no", "Said no"],
    ["taken_back", "Taken back"],
    ["ran_out", "Ran out"],
  ] as const)("%s shows as “%s”", (state, label) => {
    expect(stateLabel(state)).toBe(label);
  });

  it("gives a waiting ask the butter chip so it stands out from finished ones", () => {
    expect([stateTone("waiting"), stateTone("done")]).toEqual(["butter", "stone"]);
  });
});

describe("the cards above every page", () => {
  it("show only asks that still need you: waiting ones and ones allowed but not yet used", () => {
    const asks = [anAsk({ id: "waiting" }), anAsk({ id: "allowed", state: "allowed" }), anAsk({ id: "done", state: "done" }), anAsk({ id: "no", state: "said_no" })];

    expect(asksOnCards(asks).map((ask) => ask.id)).toEqual(["waiting", "allowed"]);
  });
});

describe("the line under each ask in the history", () => {
  it("names the AI and when it asked", () => {
    expect(askedLine(anAsk({}))).toBe("Claude · 5 Dec, 8:00 am");
  });

  it("says “Your AI” when the app gave no name", () => {
    expect(askedLine(anAsk({ agent: null }))).toBe("Your AI · 5 Dec, 8:00 am");
  });
});

describe("when an answer can't be saved", () => {
  it("says you're offline and the AI is still waiting", () => {
    expect(answerProblemWords(new ApiProblem("stopped", "Can't reach Coordinate."))).toBe("You’re offline, so your AI is still waiting. Reconnect, then answer again.");
  });

  it("passes on what Coordinate said when it refused the answer", () => {
    expect(answerProblemWords(new ApiProblem("refused", "That was already answered, or it ran out. Nothing was changed."))).toBe("That was already answered, or it ran out. Nothing was changed.");
  });
});
