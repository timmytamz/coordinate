import type { Page } from "@playwright/test";
import { expect, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import { addToShoppingList, openShoppingList } from "./quick-add-steps";

const everyday = (page: Page) => page.getByRole("list", { name: "Everyday" });
const aisleSheet = (page: Page, name: string) => page.getByRole("dialog", { name: `Which aisle is ${name} in?` });
const aisleHeadings = (page: Page) => everyday(page).getByRole("heading", { level: 3 });

async function addAll(page: Page, names: string[]): Promise<void> {
  for (const name of names) await addToShoppingList(page, name);
}

async function moveTo(page: Page, name: string, aisle: string): Promise<void> {
  await page.getByRole("button", { name: new RegExp(`^Change aisle for ${name}`) }).click();
  await aisleSheet(page, name).getByRole("radio", { name: aisle }).click();
}

test("the shopping list sorts itself by supermarket aisle, and things can be moved", async ({ page }) => {
  await setUpHome(page);
  await addAll(page, ["Milk", "Bananas", "Bread", "Thing for Mum"]);

  await walkFlow(page, "shop-by-aisle", [
    async () => {
      await openShoppingList(page);
      await expect(aisleHeadings(page)).toHaveText(["Fruit & veg 1", "Bakery 1", "Dairy & eggs 1", "Other 1"]);
    },
    async () => {
      await page.getByRole("button", { name: "Change aisle for Bread, now Bakery" }).click();
      await expect(aisleSheet(page, "Bread").getByRole("radio", { name: "Bakery now" })).toBeChecked();
    },
    async () => {
      await aisleSheet(page, "Bread").getByRole("radio", { name: "Pantry" }).click();
      await expect(page.getByRole("status")).toContainText("Bread moved to Pantry");
      await expect(page.getByText("Not sure where these go.")).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "As added" }).click();
      await expect(everyday(page).getByRole("heading")).toHaveCount(0);
      await expect(everyday(page)).toContainText("Added by Alex · Pantry");
    },
  ]);

  await page.reload();
  await expect(page.getByRole("button", { name: "As added" })).toHaveAttribute("aria-pressed", "true");
});

test("moving something to another aisle can be undone", async ({ page }) => {
  await setUpHome(page);
  await addAll(page, ["Bread"]);
  await openShoppingList(page);

  await moveTo(page, "Bread", "Pantry");
  await page.getByRole("status").getByRole("button", { name: "Undo" }).click();

  await expect(aisleHeadings(page)).toHaveText(["Bakery 1"]);
});

test("a food moved once goes straight to that aisle next time", async ({ page }) => {
  await setUpHome(page);
  await addAll(page, ["Birthday candles"]);
  await openShoppingList(page);
  await moveTo(page, "Birthday candles", "Snacks & sweets");
  await page.getByRole("button", { name: /^Bought Birthday candles/ }).click();

  await addAll(page, ["Birthday candles"]);

  await expect(aisleHeadings(page)).toHaveText(["Snacks & sweets 1"]);
});

test("the aisle sheet closes with Cancel or Escape and moves nothing", async ({ page }) => {
  await setUpHome(page);
  await addAll(page, ["Bread"]);
  await openShoppingList(page);

  await page.getByRole("button", { name: /^Change aisle for Bread/ }).click();
  await aisleSheet(page, "Bread").getByRole("button", { name: "Cancel" }).click();
  await page.getByRole("button", { name: /^Change aisle for Bread/ }).click();
  await page.keyboard.press("Escape");

  await expect(aisleSheet(page, "Bread")).toHaveCount(0);
  await expect(aisleHeadings(page)).toHaveText(["Bakery 1"]);
});

test("when moving fails, the item stays put and you can try again", async ({ page }) => {
  await setUpHome(page);
  await addAll(page, ["Bread"]);
  await openShoppingList(page);
  await page.route("**/api/shopping/*/aisle", (route) => route.abort());

  await moveTo(page, "Bread", "Pantry");

  const moveProblem = page.getByRole("alert").filter({ hasText: "Couldn’t move Bread. Check your connection." });
  await expect(moveProblem).toBeVisible();
  await expect(aisleHeadings(page)).toHaveText(["Bakery 1"]);
  await page.unroute("**/api/shopping/*/aisle");
  await moveProblem.getByRole("button", { name: "Try again" }).click();
  await expect(aisleHeadings(page)).toHaveText(["Pantry 1"]);
});
