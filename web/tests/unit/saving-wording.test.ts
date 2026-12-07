import type { SavedFor } from "../../src/api/household.types";
import { amountWords, freeNow, howMuchLabel, savedChip, savedSummary, savingDetails, savingTitle, shortfallNote } from "../../src/fridge/savingWords";
import { item } from "./builders";

function savedBy(by: string, purpose: string, overrides: Partial<SavedFor> = {}): SavedFor {
  return { by, by_member_id: by.toLowerCase(), purpose, day: null, amount: "1", reservation_id: `${by}-${purpose}`, ...overrides };
}

const lemonForSam = item("Lemon", { quantity: 1, free: 0, saved_for: [savedBy("Sam", "lemon tart")] });
const eggsForTwo = item("Eggs", { quantity: 6, free: 3, saved_for: [savedBy("Sam", "pancakes", { amount: "2" }), savedBy("Alex", "Fri dinner", { amount: "1" })] });
const eggsShort = item("Eggs", { quantity: 1, free: 0, is_over_saved: true, saved_for: [savedBy("Sam", "pancakes", { amount: "2" }), savedBy("Alex", "Fri dinner", { amount: "1" })] });

describe("how saved food reads in Inventory", () => {
  it("says nothing extra about food nobody has saved", () => {
    expect([savedSummary(item("Milk", { quantity: 2 })), savedChip(item("Milk", { quantity: 2 }))]).toEqual(["", null]);
  });

  it("shows how much is free when some is saved", () => {
    expect([savedSummary(eggsForTwo), savedChip(eggsForTwo)]).toEqual(["3 free", "3 saved"]);
  });

  it("names the one person who saved all of it", () => {
    expect([savedSummary(lemonForSam), savedChip(lemonForSam)]).toEqual(["all saved", "Saved · Sam"]);
  });

  it("says how many are short when saved food got used", () => {
    expect([savedSummary(eggsShort), savedChip(eggsShort)]).toEqual(["3 saved · short 2", "Short 2"]);
  });

  it("writes a half as ½ and one and a half as 1½", () => {
    expect([amountWords("0.5"), amountWords("1.5"), amountWords("2"), amountWords("500 g")]).toEqual(["½", "1½", "2", "500 g"]);
  });

  it("names who saved it and what for, then how much and when", () => {
    const saving = savedBy("Sam", "lemon tart", { amount: "0.5", day: "2026-12-12" });

    expect([savingTitle(saving), savingDetails(saving)]).toEqual(["Sam · lemon tart", "½ · Sat 12 Dec"]);
  });

  it("says a meal plan's saving comes from the meal plan", () => {
    const saving = savedBy("Alex", "Lemon chicken", { reservation_id: undefined, meal_plan_id: "plan", day: "2026-12-07" });

    expect(savingDetails(saving)).toBe("1 · Mon 7 Dec · meal plan");
  });

  it("tells you what to buy when only part could be saved", () => {
    expect(shortfallNote("Lemon", "1")).toBe("Only part was free. To have enough, buy 1 more Lemon.");
  });
});

describe("asking how much to save", () => {
  it("names the unit the food is counted in", () => {
    expect([howMuchLabel("g"), howMuchLabel("")]).toEqual(["How much to save (g)", "How many to save"]);
  });

  it("says how much is free right now", () => {
    expect(freeNow(item("Rice", { quantity: 500, free: 500, unit: "g" }))).toMatch(/^500 g is free right now\./);
  });
});
