import type { Page } from "@playwright/test";
import { expect, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

async function addSixEggs(page: Page): Promise<void> {
  await page.getByRole("link", { name: "Inventory", exact: true }).click();
  await page.getByRole("button", { name: "Add item" }).click();
  await page.getByLabel("Item", { exact: true }).fill("Eggs");
  await page.getByLabel("How much").fill("6");
  await page.getByRole("button", { name: "Add to fridge" }).click();
}

async function openEggs(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Eggs", exact: true }).first().click();
}

async function saveEggs(page: Page, howMany: string, purpose: string): Promise<void> {
  await page.getByRole("button", { name: "Save some" }).click();
  await page.getByLabel("How many to save").fill(howMany);
  await page.getByLabel("What for").fill(purpose);
  await page.getByRole("button", { name: "Save", exact: true }).click();
}

test("saving eggs for pancakes keeps them from being offered to anyone else", async ({ page }) => {
  await setUpHome(page);
  await addSixEggs(page);
  const sheet = page.getByRole("dialog", { name: "Eggs" });

  await walkFlow(page, "save-food-for-someone", [
    async () => {
      await openEggs(page);
      await expect(sheet).toContainText("Nobody has saved any yet");
    },
    async () => {
      await saveEggs(page, "2", "pancakes");
      await expect(sheet).toContainText("Alex · pancakes");
    },
    async () => {
      await sheet.getByRole("button", { name: "Close" }).click();
      await expect(page.getByRole("row", { name: /Eggs/ })).toContainText("4 free");
    },
    async () => {
      await openEggs(page);
      await saveEggs(page, "5", "cake");
      await expect(sheet).toContainText("buy 1 more Eggs");
    },
    async () => {
      await expect(sheet).toContainText("None free");
      await expect(sheet.getByRole("button", { name: "Add Eggs to shopping" })).toBeVisible();
    },
    async () => {
      await sheet.getByRole("button", { name: "Used it: Alex · pancakes" }).click();
      await expect(page.getByRole("status").filter({ hasText: "Used Eggs for pancakes" })).toBeVisible();
      await expect(page.getByRole("row", { name: /Eggs/ })).toContainText("4");
    },
  ]);
});

test("freeing a saving gives the food back to everyone", async ({ page }) => {
  await setUpHome(page);
  await addSixEggs(page);
  await openEggs(page);
  await saveEggs(page, "6", "cake");

  await page.getByRole("dialog", { name: "Eggs" }).getByRole("button", { name: "Free it: Alex · cake" }).click();

  await expect(page.getByRole("dialog", { name: "Eggs" })).toContainText("Nobody has saved any yet");
});

test("a saving without words for what it is for is not sent", async ({ page }) => {
  await setUpHome(page);
  await addSixEggs(page);
  await openEggs(page);

  await page.getByRole("button", { name: "Save some" }).click();
  await page.getByRole("button", { name: "Save", exact: true }).click();

  await expect(page.getByRole("alert")).toContainText("Say what it's saved for");
});
