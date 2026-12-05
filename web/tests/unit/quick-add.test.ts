import { addedToShopping, choreDraftFor, hasWords, itemDraftFor, kindToStartOn, QUICK_ADD_WORDS, shoppingDraftFor } from "../../src/quickAdd/quickAddKinds";

describe("which kind the Add sheet starts on", () => {
  it.each([
    ["/", "shopping"],
    ["/chores", "chore"],
    ["/fridge", "item"],
    ["/people", "ping"],
    ["/shopping", "shopping"],
    ["/inbox", "shopping"],
  ] as const)("on %s it starts on %s", (path, kind) => {
    expect(kindToStartOn(path)).toBe(kind);
  });
});

describe("what one tap adds", () => {
  it("adds a chore with only its name as a one-off for anyone, waiting for a time", () => {
    expect(choreDraftFor("  Clean the shower ", null)).toEqual({ title: "Clean the shower", assignee_id: null, cadence: "once", starts_at: null });
  });

  it("gives the chore to the person picked", () => {
    expect(choreDraftFor("Take the bins out", "member-sam").assignee_id).toBe("member-sam");
  });

  it("adds one of an item, in the place picked, with no use-by or warning", () => {
    expect(itemDraftFor("Greek yoghurt", "fridge")).toEqual({ name: "Greek yoghurt", place: "fridge", quantity: 1, unit: "", use_by: null, low_at: null });
  });

  it("puts the name on the shopping list without the spaces around it", () => {
    expect(shoppingDraftFor(" Dishwasher tablets ", "everyday")).toEqual({ name: "Dishwasher tablets", section: "everyday" });
  });

  it("puts meal prep shopping in the meal prep section", () => {
    expect(shoppingDraftFor("Salmon fillets", "meal_prep").section).toBe("meal_prep");
  });
});

describe("an empty box", () => {
  it.each(["", "   ", "\n"])("counts %j as nothing typed", (typed) => {
    expect(hasWords(typed)).toBe(false);
  });

  it("counts a real name as typed", () => {
    expect(hasWords("Milk")).toBe(true);
  });

  it.each([
    ["chore", "Type the chore first."],
    ["item", "Type what to add first."],
    ["shopping", "Type what to buy first."],
  ] as const)("asks for the %s in its own words", (kind, words) => {
    expect(QUICK_ADD_WORDS[kind].nothingTyped).toBe(words);
  });
});

describe("what the sheet says after adding", () => {
  it.each([
    ["chore", "Clean the shower", "Clean the shower is in Not planned yet on Chores."],
    ["item", "Greek yoghurt", "Greek yoghurt is in Inventory."],
    ["shopping", "Dishwasher tablets", "Dishwasher tablets is on the shopping list."],
  ] as const)("for a %s it says where it went", (kind, name, words) => {
    expect(QUICK_ADD_WORDS[kind].added(name)).toBe(words);
  });
});

describe("which shopping list it says the thing went on", () => {
  it.each([
    ["everyday", "Bin bags is on the shopping list."],
    ["meal_prep", "Bin bags is on the meal prep list."],
  ] as const)("for %s it names that list", (section, words) => {
    expect(addedToShopping("Bin bags", section)).toBe(words);
  });
});
