import { beforeEach, describe, expect, it } from "vitest";
import type { AisleName } from "../../src/api/household.types";
import { groupedByAisle } from "../../src/shopping/aisleGroups";
import { chooseListOrder, listOrderOnThisDevice } from "../../src/shopping/listOrder";
import { toBuy } from "./builders";

const STORE_AISLES: AisleName[] = [
  { aisle: "fruit_veg", name: "Fruit & veg" },
  { aisle: "bakery", name: "Bakery" },
  { aisle: "dairy_eggs", name: "Dairy & eggs" },
  { aisle: "frozen", name: "Frozen" },
  { aisle: "other", name: "Other" },
];

const headings = (entries: Parameters<typeof groupedByAisle>[0]) =>
  groupedByAisle(entries, STORE_AISLES).map((group) => group.name);

describe("grouping the shopping list by aisle", () => {
  it("puts aisles in the order you walk the shop and leaves out empty ones", () => {
    const list = [toBuy("Milk", "dairy_eggs"), toBuy("Frozen peas", "frozen"), toBuy("Bananas", "fruit_veg")];

    expect(headings(list)).toEqual(["Fruit & veg", "Dairy & eggs", "Frozen"]);
  });

  it("keeps things in the order they were added within one aisle", () => {
    const list = [toBuy("Bananas", "fruit_veg"), toBuy("Milk", "dairy_eggs"), toBuy("Apples", "fruit_veg")];

    const fruit = groupedByAisle(list, STORE_AISLES)[0];

    expect(fruit.entries.map((entry) => entry.name)).toEqual(["Bananas", "Apples"]);
  });

  it("puts something without a known aisle under Other, at the end", () => {
    const list = [toBuy("Thing for Mum", null), toBuy("Candles", "the_back_room"), toBuy("Bread", "bakery")];

    const groups = groupedByAisle(list, STORE_AISLES);

    expect(groups.map((group) => [group.name, group.entries.length])).toEqual([["Bakery", 1], ["Other", 2]]);
  });

  it("shows nothing for an empty list", () => {
    expect(headings([])).toEqual([]);
  });
});

describe("remembering how this device orders the list", () => {
  beforeEach(() => localStorage.clear());

  it("starts in aisle order", () => {
    expect(listOrderOnThisDevice()).toBe("by_aisle");
  });

  it("remembers As added once it is picked", () => {
    chooseListOrder("as_added");

    expect(listOrderOnThisDevice()).toBe("as_added");
  });

  it("goes back to aisle order when what was saved makes no sense", () => {
    localStorage.setItem("coordinate.shopping.order", "sideways");

    expect(listOrderOnThisDevice()).toBe("by_aisle");
  });
});
