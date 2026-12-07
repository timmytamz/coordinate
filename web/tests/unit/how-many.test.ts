import { amountToSend, canTakeOneAway, oneLess, oneMore, START_WITH_ONE } from "../../src/ui/howMany";
import { shoppingAmount } from "../../src/shopping/shoppingAmount";
import { toBuy } from "./builders";

describe("the How many box", () => {
  it("starts at 1 with no unit", () => {
    expect(START_WITH_ONE).toEqual({ typed: "1", unit: "" });
  });

  it.each([
    ["2", 2],
    ["0.5", 0.5],
    [" 3 ", 3],
  ])("sends %j as %d", (typed, amount) => {
    expect(amountToSend(typed)).toBe(amount);
  });

  it.each(["", "  ", "lots"])("sends %j as 0 so the server can say what to type", (typed) => {
    expect(amountToSend(typed)).toBe(0);
  });

  it("goes up by one, halves included", () => {
    expect([oneMore("1"), oneMore("0.5"), oneMore("")]).toEqual(["2", "1.5", "1"]);
  });

  it("goes down by one", () => {
    expect(oneLess("3")).toBe("2");
  });

  it.each([
    ["2", true],
    ["1", false],
    ["0.5", false],
    ["", false],
  ])("lets you take one away from %j: %s", (typed, allowed) => {
    expect(canTakeOneAway(typed)).toBe(allowed);
  });
});

describe("how much a shopping entry says to buy", () => {
  it.each([
    [1, "", "1"],
    [2, "L", "2 L"],
    [500, "g", "500 g"],
    [0.5, "", "½"],
  ])("%d %s reads as %s", (quantity, unit, words) => {
    expect(shoppingAmount(toBuy("Milk", null, { quantity, unit }))).toBe(words);
  });

  it("never shows a missing unit as words like undefined", () => {
    const fromAnOlderServer = { quantity: 1 } as Parameters<typeof shoppingAmount>[0];
    expect(shoppingAmount(fromAnOlderServer)).toBe("1");
  });
});
