import { expect, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import { addSheet } from "./quick-add-steps";
import { openSearchWithKeys, searchBox, searchSheet, setUpHomeWithLemons } from "./search-steps";

const PHONE = { width: 390, height: 844 };
const LAPTOP = { width: 1280, height: 800 };

test("on a laptop, Ctrl K finds lemons despite a typo and shows them in Inventory", async ({ page, household }) => {
  await setUpHomeWithLemons(page, household.address);
  await page.setViewportSize(LAPTOP);

  await walkFlow(page, "search-everything", [
    async () => {
      await openSearchWithKeys(page, "Control+k");
    },
    async () => {
      await searchBox(page).fill("lemmon");
      await expect(searchSheet(page).getByRole("option", { name: /Lemons/ })).toBeVisible();
      await expect(searchSheet(page).getByRole("status")).toHaveText("Did you mean…");
    },
    async () => {
      await searchSheet(page).getByRole("option", { name: /Lemons/ }).click();
      await expect(page).toHaveURL(/\/fridge/);
      await expect(page.getByRole("row", { name: /Lemons/ })).toHaveAttribute("data-found", "");
      await expect(page.getByRole("status").filter({ hasText: "Showing Lemons in Inventory" })).toBeAttached();
    },
    async () => {
      await openSearchWithKeys(page, "Control+k");
      await searchBox(page).fill("dragonfruit");
      await expect(searchSheet(page)).toContainText("Nothing called “dragonfruit” at home.");
      await searchSheet(page).getByRole("button", { name: "Add “dragonfruit” to shopping" }).click();
      await expect(addSheet(page).getByLabel("What to buy")).toHaveValue("dragonfruit");
    },
  ]);
});

test("on a phone, the Search button opens a full-screen search that closes and gives focus back", async ({ page, household }) => {
  await setUpHomeWithLemons(page, household.address);
  await page.setViewportSize(PHONE);

  await page.getByRole("button", { name: "Search", exact: true }).click();
  await searchBox(page).fill("lemon");
  await expect(searchSheet(page).getByRole("option")).toHaveCount(2);
  await expect(searchSheet(page).getByText("Use ↑ and ↓ to pick")).toBeHidden();
  await searchSheet(page).getByRole("button", { name: "Close search" }).click();

  await expect(searchSheet(page)).toBeHidden();
  await expect(page.getByRole("button", { name: "Search", exact: true })).toBeFocused();
});

test("arrow keys pick a result and Escape closes search", async ({ page, household }) => {
  await setUpHomeWithLemons(page, household.address);
  await page.setViewportSize(LAPTOP);

  await openSearchWithKeys(page, "/");
  await searchBox(page).fill("lemon");
  await expect(searchSheet(page).getByRole("option")).toHaveCount(2);
  await searchBox(page).press("ArrowDown");
  await expect(searchSheet(page).getByRole("option").nth(1)).toHaveAttribute("aria-selected", "true");
  await searchBox(page).press("Escape");

  await expect(searchSheet(page)).toBeHidden();
});

test("when search can't be reached it says so, keeps the words and tries again", async ({ page, household }) => {
  await setUpHomeWithLemons(page, household.address);
  await page.setViewportSize(LAPTOP);
  await page.route("**/api/search**", (route) => route.abort());

  await openSearchWithKeys(page, "Control+k");
  await searchBox(page).fill("lemon");
  await expect(searchSheet(page).getByRole("alert")).toContainText("Search isn't working right now.");
  await page.unroute("**/api/search**");
  await searchSheet(page).getByRole("button", { name: "Try again" }).click();

  await expect(searchSheet(page).getByRole("option")).toHaveCount(2);
  await expect(searchBox(page)).toHaveValue("lemon");
});

test("before typing, search says what it can find", async ({ page, household }) => {
  await setUpHomeWithLemons(page, household.address);
  await page.setViewportSize(LAPTOP);

  await openSearchWithKeys(page, "Control+k");

  await expect(searchSheet(page)).toContainText("Search food, shopping, chores, meals, notes and people. Typos are fine.");
});

test("Enter waits for the results of the new words instead of opening an old result", async ({ page, household }) => {
  await setUpHomeWithLemons(page, household.address);
  await page.setViewportSize(LAPTOP);
  await openSearchWithKeys(page, "Control+k");
  await searchBox(page).fill("lemon");
  await expect(searchSheet(page).getByRole("option")).toHaveCount(2);
  await page.route("**/api/search**", async (route) => {
    await new Promise((resolve) => setTimeout(resolve, 1500));
    await route.continue();
  });

  await searchBox(page).fill("bread");
  await searchBox(page).press("Enter");

  await expect(searchSheet(page)).toBeVisible();
  await expect(page).toHaveURL(/\/$/);
});
