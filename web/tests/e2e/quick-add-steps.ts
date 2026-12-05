import { expect, type Page } from "@playwright/test";

export const addSheet = (page: Page) => page.getByRole("dialog", { name: "Add something" });

export async function openAdd(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Add", exact: true }).click();
}

export async function pickKind(page: Page, kind: string): Promise<void> {
  await addSheet(page).getByRole("group", { name: "What kind" }).getByRole("button", { name: kind, exact: true }).click();
}

export async function addToShoppingList(page: Page, name: string): Promise<void> {
  await openAdd(page);
  await pickKind(page, "Shopping");
  await addSheet(page).getByLabel("What to buy").fill(name);
  await addSheet(page).getByLabel("What to buy").press("Enter");
  await expect(addSheet(page).getByRole("status")).toContainText(`${name} is on the shopping list.`);
  await addSheet(page).getByRole("button", { name: "Close" }).click();
}

export async function openShoppingList(page: Page): Promise<void> {
  await page.getByRole("link", { name: "Shopping", exact: true }).click();
}
