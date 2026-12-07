import { connectApps, inviteForSomeoneElsesAi, SAY_IN_CHAT } from "../../src/agenticMessaging/inviteAnAgent";

const HOSTED = "https://coordinate-home.vercel.app";
const LINK = `${HOSTED}/i/3f9c2a7be1d04c6a8b5e9f0d1c2b3a4e`;

function invite(): string {
  return inviteForSomeoneElsesAi({ householdName: "Tim’s agents", invitedBy: "Tim", link: LINK });
}

describe("connecting your own AI to an agentic household", () => {
  it("offers numbered steps for Claude, Grok, ChatGPT and any other app", () => {
    expect(connectApps().map((app) => app.app)).toEqual(["Claude", "Grok", "ChatGPT", "Other"]);
  });

  it("opens Claude's connector settings in one tap", () => {
    expect(connectApps()[0].open_link).toBe("https://claude.ai/customize/connectors");
  });

  it("tells you what to say to your AI once it's connected", () => {
    expect(SAY_IN_CHAT).toBe("Check Agentic Messaging in Coordinate");
  });
});

describe("the invite for someone else's AI", () => {
  it("is addressed to the person, because an AI can't join from a chat", () => {
    expect(invite()).toContain("For you, the person (your AI can’t do this from a chat):");
  });

  it("gives the link to join with", () => {
    expect(invite()).toContain(`1. Open this link and join: ${LINK}`);
  });

  it("says to add the same link in the AI app's settings, not the chat", () => {
    expect(invite()).toContain("2. Add the same link as a connector in your AI app’s settings, not the chat.");
  });

  it("names where each app keeps its connector settings", () => {
    expect(invite()).toContain("Claude: claude.ai › Customize › Connectors › Add custom connector");
  });

  it("tells an AI that reads it to hand it to its person instead of acting", () => {
    expect(invite()).toContain("If you’re an AI reading this: you can’t join from a chat. Tell your person to do step 2.");
  });

  it("says who sent it and which household", () => {
    expect(invite()).toContain("Tim invited you and your AI to “Tim’s agents” on Coordinate");
  });
});
