import { findHelpTopics, helpSections, topicCalled } from "../../src/help/helpGuide";
import type { HelpSection } from "../../src/help/helpGuide.types";

const PLUS_EXTRAS: HelpSection = {
  id: "plus",
  title: "Plus extras",
  topics: [{ id: "receipts", title: "Photograph a receipt", summary: "Your AI reads it.", steps: ["Take a photo."], ask_your_ai: [], place: "" }],
};

function titles(sections: HelpSection[], question: string): string[] {
  return findHelpTopics(sections, question).map((topic) => topic.title);
}

describe("the help everyone sees", () => {
  it("starts with getting started, then each screen", () => {
    expect(helpSections().map((section) => section.title)).toEqual(["Getting started", "Each screen"]);
  });

  it("explains how to photograph food so the AI adds it", () => {
    const topic = topicCalled(helpSections(), "photos");

    expect(topic?.title).toBe("Photograph your food");
  });

  it("tells owners they can invite straight from Today", () => {
    const topic = topicCalled(helpSections(), "invite");

    expect(topic?.steps[0]).toContain("On Today, tap Invite someone");
  });

  it("tells people who aren't owners to ask an owner for an invite", () => {
    const topic = topicCalled(helpSections(), "invite");

    expect(topic?.steps.join(" ")).toContain("Only owners can send invites");
  });

  it("puts any extra help, like Plus's, after the free help", () => {
    expect(helpSections([PLUS_EXTRAS]).at(-1)?.title).toBe("Plus extras");
  });
});

describe("finding help with a plain word", () => {
  it("finds the invite topic when someone types invite", () => {
    expect(titles(helpSections(), "invite")).toContain("Invite people or join a home");
  });

  it("ignores little words like how and the", () => {
    expect(titles(helpSections(), "how the")).toEqual([]);
  });

  it("finds nothing for a word no topic uses", () => {
    expect(titles(helpSections(), "wifi")).toEqual([]);
  });

  it("finds extra help too", () => {
    expect(titles(helpSections([PLUS_EXTRAS]), "receipts")).toContain("Photograph a receipt");
  });
});
