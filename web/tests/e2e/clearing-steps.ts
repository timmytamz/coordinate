import { expect, type Page } from "@playwright/test";

export function toast(page: Page) {
  return page.getByRole("status").filter({ has: page.getByRole("button", { name: "Undo" }) });
}

export async function undoFromToast(page: Page): Promise<void> {
  await toast(page).getByRole("button", { name: "Undo" }).click();
}

export function confirmSheet(page: Page, title: string) {
  return page.getByRole("dialog", { name: title });
}

export async function openInventory(page: Page): Promise<void> {
  await page.getByRole("link", { name: "Inventory", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Inventory" })).toBeVisible();
}

export async function openItem(page: Page, name: string): Promise<void> {
  await page.getByRole("button", { name, exact: true }).click();
  await expect(page.getByRole("dialog", { name })).toBeVisible();
}
