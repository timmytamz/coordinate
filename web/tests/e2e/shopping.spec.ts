import type { Page } from "@playwright/test";
import { expect, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import { addSheet, addToShoppingList, openAdd, openShoppingList, pickKind } from "./quick-add-steps";

const PHONE = { width: 390, height: 844 };

const sections = (page: Page) => page.getByRole("tablist", { name: "Which list" });

async function addToMealPrep(page: Page, name: string): Promise<void> {
  await openAdd(page);
  await pickKind(page, "Shopping");
  await addSheet(page).getByLabel("What to buy").fill(name);
  await addSheet(page).getByRole("group", { name: "Which list" }).getByRole("button", { name: "Meal prep" }).click();
  await addSheet(page).getByLabel("What to buy").press("Enter");
  await expect(addSheet(page).getByRole("status")).toContainText(`${name} is on the meal prep list.`);
  await addSheet(page).getByRole("button", { name: "Close" }).click();
}

test("the shopping list shows what to buy, and Bought ticks it off with an undo", async ({ page }) => {
  await setUpHome(page);
  await addToShoppingList(page, "Dishwasher tablets");

  await walkFlow(page, "shopping-list", [
    async () => {
      await openShoppingList(page);
      await expect(page.getByRole("heading", { level: 1, name: "Shopping" })).toBeVisible();
      await expect(sections(page).getByRole("tab", { name: "Everyday · 1" })).toHaveAttribute("aria-selected", "true");
      await expect(page.getByRole("list", { name: "Everyday" })).toContainText("Added by Alex");
    },
    async () => {
      await page.getByRole("button", { name: "Bought Dishwasher tablets" }).click();
      await expect(page.getByRole("status")).toContainText("Bought Dishwasher tablets");
    },
    async () => {
      await expect(page.getByText("Nothing to buy. Tap Add to put something on the list.")).toBeVisible();
    },
  ]);

  await page.getByRole("status").getByRole("button", { name: "Undo" }).click();
  await expect(page.getByRole("list", { name: "Everyday" })).toContainText("Dishwasher tablets");
});

test("on a phone, Shopping sits under Inventory and keeps meal prep apart from everyday things", async ({ page }) => {
  await setUpHome(page);
  await page.setViewportSize(PHONE);
  await addToShoppingList(page, "Bin bags");

  await walkFlow(page, "meal-prep-shopping", [
    async () => {
      const tabs = page.getByRole("navigation", { name: "Places" }).getByRole("link");
      await expect(tabs).toHaveText(["Today", "Chores", "Inventory", "Shopping", "People"]);
      await openShoppingList(page);
      await expect(page.getByRole("list", { name: "Everyday" })).toContainText("Bin bags");
    },
    async () => {
      await sections(page).getByRole("tab", { name: /Meal prep/ }).click();
      await expect(page.getByRole("heading", { name: "What do you fancy this week?" })).toBeVisible();
    },
    async () => {
      await addToMealPrep(page, "Salmon fillets");
    },
    async () => {
      await expect(sections(page).getByRole("tab", { name: "Meal prep · 1" })).toHaveAttribute("aria-selected", "true");
      await expect(page.getByRole("list", { name: "Meal prep" })).toContainText("Salmon fillets");
      await expect(page.getByRole("list", { name: "Meal prep" })).not.toContainText("Bin bags");
    },
  ]);
});

test("Inventory no longer holds the shopping list, and its To buy tile opens Shopping", async ({ page }) => {
  await setUpHome(page);
  await page.getByRole("link", { name: "Inventory", exact: true }).click();

  await expect(page.getByRole("tab", { name: /Shopping/ })).toHaveCount(0);
  await page.getByRole("link", { name: /To buy/ }).click();

  await expect(page.getByRole("heading", { level: 1, name: "Shopping" })).toBeVisible();
});
