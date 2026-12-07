import { bubbleSide, bubbleTone, foldedSummary } from "../../src/agenticMessaging/chatBubbles";
import { agent, member } from "./builders";

const tim = member("Tim", { id: "tim", colour: "butter", avatar: "sunny" });
const book = {
  people: [tim],
  agents: [agent("Claude", { member_id: "tim", avatar: "visor" }), agent("Grok", { member_id: "tim", avatar: "bolt" })],
};

describe("which side of the chat a message sits on", () => {
  it("puts what you wrote yourself on your side", () => {
    expect(bubbleSide({ member_id: "tim", agent: null }, "tim")).toBe("mine");
  });

  it("puts your own AI on the other side, because you didn't write it", () => {
    expect(bubbleSide({ member_id: "tim", agent: "Claude" }, "tim")).toBe("theirs");
  });

  it("puts someone else's message on the other side", () => {
    expect(bubbleSide({ member_id: "sam", agent: null }, "tim")).toBe("theirs");
  });

  it("puts everything on the other side while we don't yet know who you are", () => {
    expect(bubbleSide({ member_id: "tim", agent: null }, undefined)).toBe("theirs");
  });
});

describe("the colour of a speech bubble", () => {
  it("gives Claude and Grok different colours", () => {
    const claudeTone = bubbleTone(book, { member_id: "tim", agent: "Claude" });
    const grokTone = bubbleTone(book, { member_id: "tim", agent: "Grok" });
    expect(claudeTone).not.toBe(grokTone);
  });

  it("matches an agent's bubble to its robot's colour", () => {
    expect(bubbleTone(book, { member_id: "tim", agent: "Grok" })).toBe("salmon");
  });

  it("matches a person's bubble to their own colour", () => {
    expect(bubbleTone(book, { member_id: "tim", agent: null })).toBe("butter");
  });

  it("shows someone who has left the home in plain stone", () => {
    expect(bubbleTone(book, { member_id: "gone", agent: null })).toBe("stone");
  });
});

describe("what a folded panel says before you open it", () => {
  it("counts the out-of-scope rules", () => {
    expect(foldedSummary("Out of scope", 10, "rule")).toBe("Out of scope · 10 rules");
  });

  it("says one rule, not one rules", () => {
    expect(foldedSummary("Out of scope", 1, "rule")).toBe("Out of scope · 1 rule");
  });

  it("says nothing yet when there is nothing inside", () => {
    expect(foldedSummary("What happened", 0, "event")).toBe("What happened · nothing yet");
  });
});
