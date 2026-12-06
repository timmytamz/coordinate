import { expect, type Page } from "@playwright/test";

export const BYRON = "Byron Bay long weekend";
export const PHONE = { width: 390, height: 844 };

export async function openTrips(page: Page): Promise<void> {
  await page.goto("/trips");
  await expect(page.getByRole("heading", { name: "Trips & events" })).toBeVisible();
}

export async function startByron(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Start a trip or event" }).click();
  const sheet = page.getByRole("dialog", { name: "Start a trip or event" });
  await sheet.getByLabel("What is it?").fill(BYRON);
  await sheet.getByLabel("Where (optional)").fill("Byron Bay NSW");
  await sheet.getByLabel("From").fill("2027-01-15");
  await sheet.getByLabel("To (optional)").fill("2027-01-18");
  await sheet.getByRole("radio", { name: "Sky" }).check();
  await sheet.getByRole("button", { name: "Start it" }).click();
  await expect(page.getByRole("region", { name: BYRON })).toBeVisible();
}

export function tripTab(page: Page, name: string) {
  return page.getByRole("tab", { name });
}

export async function addPlan(page: Page, day: string, title: string, time: string): Promise<void> {
  await page.getByRole("button", { name: `+ Add to ${day}` }).click();
  const sheet = page.getByRole("dialog", { name: `Add to ${day}` });
  await sheet.getByLabel("What’s the plan?").fill(title);
  await sheet.getByLabel("Time (optional)").fill(time);
  await sheet.getByRole("button", { name: /^Add to/ }).click();
  await expect(sheet).toBeHidden();
}

export async function addCost(page: Page, what: string, amount: string): Promise<void> {
  await page.getByRole("button", { name: "+ Add a cost" }).click();
  const sheet = page.getByRole("dialog", { name: "Add a cost" });
  await sheet.getByLabel("What for?").fill(what);
  await sheet.getByLabel("How much (AUD)").fill(amount);
  await sheet.getByRole("button", { name: "Add cost" }).click();
  await expect(sheet).toBeHidden();
}

export async function inviteLink(page: Page): Promise<string> {
  await page.getByRole("button", { name: "+ Invite" }).click();
  const link = page.getByRole("dialog", { name: "Invite friends" }).getByLabel("Invite link");
  await expect(link).toContainText("/t/");
  return (await link.textContent()) ?? "";
}
