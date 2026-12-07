import { mostItCanCost, setupButtonLabel, setupProgressLabel } from "../../src/agenticMessaging/setup/setupWording";

describe("the most a daily limit can cost", () => {
  it("shows the daily limit as the most it can cost a day", () => {
    expect(mostItCanCost(1, []).perDay).toBe("US$1.00");
  });

  it("works out a month as 30 days of hitting the limit", () => {
    expect(mostItCanCost(1, []).perMonth).toBe("At most about US$30 a month, only if the limit is hit every day.");
  });

  it("rounds a month to whole dollars", () => {
    expect(mostItCanCost(2.5, []).perMonth).toBe("At most about US$75 a month, only if the limit is hit every day.");
  });

  it("adds other agents' limits, because each agent has its own", () => {
    expect(mostItCanCost(1, [{ agent: "Grok", limit: 1 }]).withOtherAgents).toBe("Grok is on a key too, so the most for all agents is US$2.00 a day.");
  });

  it("says what adding a second agent would do when this is the only one", () => {
    expect(mostItCanCost(1, []).withOtherAgents).toBe("Each agent has its own limit. Add another on a key and the most goes up by its limit.");
  });

  it("treats a blank or broken limit as nothing yet", () => {
    expect(mostItCanCost(Number.NaN, []).perDay).toBe("US$0.00");
  });
});

describe("how far setup has got", () => {
  it("counts the steps done out of four", () => {
    expect(setupProgressLabel(2, 4)).toBe("2 of 4 done");
  });

  it("keeps setup one tap away with how far it got", () => {
    expect(setupButtonLabel(2, 4)).toBe("Set up agents · 2 of 4");
  });
});
