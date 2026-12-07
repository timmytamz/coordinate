import { describe, expect, it } from "vitest";
import { cancelPlanQuestion, clearNotesQuestion, clearPlaceQuestion, clearShoppingQuestion, deleteTripQuestion } from "../../src/undo/clearingWords";
import { notAllBackWords } from "../../src/undo/undoWords";
import type { ActivityEntry } from "../../src/api/household.types";

const undone: ActivityEntry = { id: "change-1", member_id: "alex", member_name: "Alex", agent: null, summary: "Removed Milk", record_kind: "item", record_id: "milk", happened_at: "2026-12-07T09:00:00", undone_at: "2026-12-07T09:01:00" };

describe("asking before clearing a whole place", () => {
  it("says how many things leave the fridge and which of them were being kept", () => {
    const question = clearPlaceQuestion("Fridge", 14, 2);

    expect(question).toEqual({
      title: "Clear the fridge?",
      words: "This takes all 14 things out of the fridge, including 2 being kept for a meal or a person. You can undo it straight after, or later from What changed on Today.",
      confirmLabel: "Clear 14 things",
    });
  });

  it("says one thing, not one things, and leaves out kept food when there is none", () => {
    const question = clearPlaceQuestion("Pantry", 1, 0);

    expect([question.words, question.confirmLabel]).toEqual([
      "This takes the 1 thing out of the pantry. You can undo it straight after, or later from What changed on Today.",
      "Clear 1 thing",
    ]);
  });
});

describe("asking before clearing the shopping list", () => {
  it("names the section that is cleared and the one that stays", () => {
    const question = clearShoppingQuestion("everyday", { everyday: 9, meal_prep: 4 });

    expect([question.words, question.confirmLabel]).toEqual([
      "This takes 9 things off Everyday. Meal prep stays. Nothing is counted as bought, and you can undo it straight after.",
      "Clear 9 Everyday things",
    ]);
  });

  it("clears both lists when you pick everything", () => {
    const question = clearShoppingQuestion(null, { everyday: 9, meal_prep: 4 });

    expect(question.confirmLabel).toBe("Clear all 13 things");
  });
});

describe("asking before deleting a trip", () => {
  it("warns that guests lose access now and need a new invite after Undo", () => {
    const question = deleteTripQuestion("Tassie long weekend", 2);

    expect([question.title, question.words]).toEqual([
      "Delete Tassie long weekend?",
      "Its plans, costs, packing list and ideas are deleted for everyone. Your 2 guests lose access now. Undo brings the trip back with everything in it, but guests stay out until you send a new invite link.",
    ]);
  });

  it("leaves guests out of the warning when nobody outside the household joined", () => {
    const question = deleteTripQuestion("Sydney Festival", 0);

    expect(question.words).toBe("Its plans, costs, packing list and ideas are deleted for everyone. Undo brings the trip back with everything in it.");
  });
});

describe("asking before cancelling a meal plan or clearing agent notes", () => {
  it("says how many meals go and that shopping stays", () => {
    expect(cancelPlanQuestion(3).words).toBe("Its 3 meals go, including any already cooked. Food kept for these meals can be used for anything again. Things it added to shopping that are still to buy come off the list. You can undo it straight after.");
  });

  it("says the chores and food agents added stay when their notes are cleared", () => {
    expect(clearNotesQuestion(2)).toEqual({
      title: "Clear 2 notes from your agents?",
      words: "They go for everyone in the household. The chores and food your agents added stay. You can undo it straight after.",
      confirmLabel: "Clear 2 notes",
    });
  });
});

describe("saying what Undo couldn't put back", () => {
  it("says nothing when everything went back", () => {
    expect(notAllBackWords({ undone: [undone], not_undone: [] })).toBeNull();
  });

  it("says how many went back and why the rest couldn't", () => {
    const report = { undone: [undone], not_undone: [{ change_id: "change-2", reason: "Something newer changed this too. Undo that first" }] };

    expect(notAllBackWords(report)).toBe("Put 1 back. 1 couldn’t go back: Something newer changed this too. Undo that first.");
  });
});
