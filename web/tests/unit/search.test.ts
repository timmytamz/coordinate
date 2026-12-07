import { destinationFor, KIND_LABELS } from "../../src/search/searchDestinations";
import { isSearchShortcut, shortcutLabel } from "../../src/search/searchShortcut";
import { nothingFoundText, resultsAnnouncement } from "../../src/search/searchWording";
import type { SearchResult } from "../../src/api/search.types";

function found(overrides: Partial<SearchResult>): SearchResult {
  return { kind: "item", id: "item-lemons", title: "Lemons", detail: "Fridge · 4", closeness: "exact", ...overrides };
}

function keyPress(key: string, keys: { metaKey?: boolean; ctrlKey?: boolean; isTyping?: boolean } = {}) {
  return { key, metaKey: keys.metaKey ?? false, ctrlKey: keys.ctrlKey ?? false, isTyping: keys.isTyping ?? false };
}

describe("where a search result takes you", () => {
  it.each([
    ["item", "/fridge?found=item-lemons"],
    ["shopping", "/shopping?found=item-lemons"],
    ["chore", "/chores"],
    ["meal_plan", "/shopping"],
    ["meal", "/shopping"],
    ["note", "/"],
    ["person", "/people"],
  ] as const)("a %s opens %s", (kind, path) => {
    expect(destinationFor(found({ kind }))).toBe(path);
  });
});

describe("what each kind of result is called", () => {
  it("names meals by where they live, Meal prep", () => {
    expect(KIND_LABELS.meal).toBe("Meal prep");
  });

  it("names food by where it lives, Inventory", () => {
    expect(KIND_LABELS.item).toBe("Inventory");
  });
});

describe("the keyboard shortcut", () => {
  it("is ⌘K on a Mac or iPad", () => {
    expect(shortcutLabel("MacIntel")).toBe("⌘K");
  });

  it("is Ctrl K on Windows and Linux", () => {
    expect(shortcutLabel("Win32")).toBe("Ctrl K");
  });

  it.each([
    ["⌘K", keyPress("k", { metaKey: true })],
    ["Ctrl K", keyPress("k", { ctrlKey: true })],
    ["a slash while not typing", keyPress("/")],
  ])("opens search with %s", (_name, press) => {
    expect(isSearchShortcut(press)).toBe(true);
  });

  it.each([
    ["a plain k", keyPress("k")],
    ["a slash typed into a box", keyPress("/", { isTyping: true })],
  ])("does not open search with %s", (_name, press) => {
    expect(isSearchShortcut(press)).toBe(false);
  });
});

describe("what search says about its results", () => {
  it("asks 'Did you mean' when only typos matched", () => {
    expect(resultsAnnouncement([found({ closeness: "fuzzy" })])).toBe("Did you mean…");
  });

  it("counts the results when something matched properly", () => {
    expect(resultsAnnouncement([found({}), found({ closeness: "fuzzy" })])).toBe("2 results");
  });

  it("says one result, not one results", () => {
    expect(resultsAnnouncement([found({})])).toBe("1 result");
  });

  it("says nothing was found in plain words", () => {
    expect(nothingFoundText("dragonfruit")).toBe("Nothing called “dragonfruit” at home. Check the spelling, or add it to shopping.");
  });
});
