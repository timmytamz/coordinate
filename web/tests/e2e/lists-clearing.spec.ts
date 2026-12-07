import { connectAgent, expect, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import { confirmSheet, toast, undoFromToast } from "./clearing-steps";
import { openMealPrep, planTheWeek, stockTheKitchen } from "./meal-prep-steps";
import { openShoppingList } from "./quick-add-steps";
import { openTrips, startByron } from "./trip-steps";

test("one thing comes off the shopping list without being bought, and Undo puts it back", async ({ page, household }) => {
  await setUpHome(page);
  const useTool = await connectAgent(page, household.address, "Claude");
  await useTool("add_to_shopping_list", { name: "Bread" });
  await useTool("add_to_shopping_list", { name: "Bananas" });
  await openShoppingList(page);

  await walkFlow(page, "take-off-shopping", [
    async () => {
      await page.getByRole("button", { name: "Take Bread off" }).click();
      await expect(toast(page)).toContainText("Took Bread off the list.");
      await expect(page.getByRole("list", { name: "Everyday" })).not.toContainText("Bread");
    },
    async () => {
      await undoFromToast(page);
      await expect(page.getByRole("list", { name: "Everyday" })).toContainText("Bread");
    },
  ]);
});

test("both shopping lists can be cleared at once, and Undo brings them back", async ({ page, household }) => {
  await setUpHome(page);
  const useTool = await connectAgent(page, household.address, "Claude");
  await useTool("add_to_shopping_list", { name: "Bread" });
  await useTool("add_to_shopping_list", { name: "Rice", section: "meal_prep" });
  await openShoppingList(page);
  const sheet = confirmSheet(page, "Clear the shopping list?");

  await walkFlow(page, "clear-shopping-list", [
    async () => {
      await page.getByRole("button", { name: "Clear Everyday…" }).click();
      await expect(sheet).toContainText("Meal prep stays.");
    },
    async () => {
      await sheet.getByRole("group", { name: "What to clear" }).getByRole("button", { name: "Both lists · 2" }).click();
      await expect(sheet.getByRole("button", { name: "Clear all 2 things" })).toBeVisible();
    },
    async () => {
      await sheet.getByRole("button", { name: "Clear all 2 things" }).click();
      await expect(page.getByText("Nothing to buy.")).toBeVisible();
    },
    async () => {
      await undoFromToast(page);
      await expect(page.getByRole("list", { name: "Everyday" })).toContainText("Bread");
    },
  ]);
});

test("a chore can be changed, then deleted with Undo", async ({ page, household }) => {
  await setUpHome(page);
  const useTool = await connectAgent(page, household.address, "Claude");
  await useTool("add_chore", { title: "Bins" });
  await page.getByRole("link", { name: "Chores" }).click();

  await walkFlow(page, "edit-or-delete-a-chore", [
    async () => {
      await page.getByRole("button", { name: "Edit Bins" }).click();
      await expect(page.getByRole("dialog", { name: "Edit chore" })).toBeVisible();
    },
    async () => {
      await page.getByLabel("Chore", { exact: true }).fill("Take the bins out");
      await page.getByRole("button", { name: "Save" }).click();
      await expect(page.getByRole("button", { name: "Edit Take the bins out" })).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "Edit Take the bins out" }).click();
      await page.getByRole("button", { name: "Delete chore" }).click();
      await expect(toast(page)).toContainText("Deleted Take the bins out for everyone.");
      await undoFromToast(page);
      await expect(page.getByRole("button", { name: "Edit Take the bins out" })).toBeVisible();
    },
  ]);
});

test("a trip can be renamed, deleted after a confirm, and brought back", async ({ page }) => {
  await setUpHome(page);
  await openTrips(page);
  await startByron(page);

  await walkFlow(page, "edit-or-delete-a-trip", [
    async () => {
      await page.getByRole("button", { name: "Edit trip" }).click();
      await expect(page.getByRole("dialog", { name: "Edit trip" })).toBeVisible();
    },
    async () => {
      await page.getByLabel("Trip name").fill("Byron, take two");
      await page.getByRole("button", { name: "Save" }).click();
      await expect(page.getByRole("region", { name: "Byron, take two" })).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "Edit trip" }).click();
      await page.getByRole("button", { name: "Delete trip…" }).click();
      await confirmSheet(page, "Delete Byron, take two?").getByRole("button", { name: "Delete trip" }).click();
      await expect(toast(page)).toContainText("Deleted Byron, take two.");
      await expect(page.getByRole("heading", { name: "Trips & events" })).toBeVisible();
    },
    async () => {
      await undoFromToast(page);
      await expect(page.getByText("Byron, take two")).toBeVisible();
    },
  ]);
});

test("a meal plan can be cancelled after a confirm, and Undo brings it back", async ({ page, household }) => {
  await setUpHome(page);
  const useTool = await connectAgent(page, household.address, "Claude");
  await stockTheKitchen(useTool);
  await planTheWeek(useTool, 120);
  await openMealPrep(page);

  await walkFlow(page, "cancel-a-meal-plan", [
    async () => {
      await page.getByRole("button", { name: "Cancel plan…" }).click();
      await expect(confirmSheet(page, "Cancel this plan?")).toContainText("Its 2 meals go");
    },
    async () => {
      await confirmSheet(page, "Cancel this plan?").getByRole("button", { name: "Cancel the plan" }).click();
      await expect(page.getByRole("heading", { name: "Dinners for two" })).toBeHidden();
    },
    async () => {
      await undoFromToast(page);
      await expect(page.getByRole("heading", { name: "Dinners for two" })).toBeVisible();
    },
  ]);
});

test("notes from agents can be cleared one at a time or all at once, with Undo", async ({ page, household }) => {
  await setUpHome(page);
  const useTool = await connectAgent(page, household.address, "Claude");
  await useTool("post_conversation_note", { transcript: "Bins on Tuesdays from now on" });
  await useTool("post_conversation_note", { transcript: "We bought eggs" });
  await page.getByRole("link", { name: "Today" }).click();
  const notes = page.getByRole("region", { name: "From your agents" });

  await walkFlow(page, "clear-agent-notes", [
    async () => {
      await expect(notes).toContainText("We bought eggs");
    },
    async () => {
      await notes.getByRole("button", { name: /Clear the note from Claude/ }).first().click();
      await expect(notes).not.toContainText("We bought eggs");
    },
    async () => {
      await notes.getByRole("button", { name: "Clear all…" }).click();
      await confirmSheet(page, "Clear 1 note from your agents?").getByRole("button", { name: "Clear 1 note" }).click();
      await expect(notes).toContainText("When an agent hears you plan something");
    },
    async () => {
      await undoFromToast(page);
      await expect(notes).toContainText("Bins on Tuesdays from now on");
    },
  ]);
});
