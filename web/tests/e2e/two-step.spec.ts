import { emailFor, expect, openAccountMenu, PASSWORD, setUpHome, test } from "./household-fixture";
import { authenticatorCodeNow } from "./authenticator";
import { walkFlow } from "./flows/walkFlow";
import type { Page } from "@playwright/test";

async function openPrivacy(page: Page): Promise<void> {
  await openAccountMenu(page);
  await page.getByRole("link", { name: /Privacy & security/ }).click();
  await expect(page.getByRole("heading", { name: "Privacy & security" })).toBeVisible();
}

async function turnOnTwoStep(page: Page): Promise<string[]> {
  await page.getByRole("button", { name: "Turn on two-step sign-in" }).click();
  await page.getByLabel("Your password").fill(PASSWORD);
  await page.getByRole("button", { name: "Continue" }).click();
  const key = (await page.getByLabel("Key for your authenticator app").textContent()) ?? "";
  await page.getByLabel("6-digit code from the app").fill(authenticatorCodeNow(key));
  await page.getByRole("button", { name: "Turn on" }).click();
  await expect(page.getByRole("heading", { name: "Save your backup codes" })).toBeVisible();
  return page.getByRole("list", { name: "Backup codes" }).getByRole("listitem").allTextContents();
}

async function signInWithPassword(page: Page): Promise<void> {
  await page.getByLabel("Email").fill(emailFor("Alex"));
  await page.getByLabel("Password").fill(PASSWORD);
  await page.getByRole("button", { name: "Sign in" }).click();
}

test("turning on two-step sign-in: confirm it's you, scan, type the code, save backup codes", async ({ page }) => {
  await setUpHome(page);
  await openPrivacy(page);

  await walkFlow(page, "turn-on-two-step", [
    async () => {
      await page.getByRole("button", { name: "Turn on two-step sign-in" }).click();
      await expect(page.getByRole("heading", { name: "Confirm it’s you" })).toBeVisible();
      await page.getByLabel("Your password").fill(PASSWORD);
    },
    async () => {
      await page.getByRole("button", { name: "Continue" }).click();
      await expect(page.getByRole("img", { name: "QR code for your authenticator app" })).toBeVisible();
      await page.getByLabel("6-digit code from the app").fill("000000");
      await page.getByRole("button", { name: "Turn on" }).click();
      await expect(page.getByRole("alert")).toContainText("That code didn't match");
      const key = (await page.getByLabel("Key for your authenticator app").textContent()) ?? "";
      await page.getByLabel("6-digit code from the app").fill(authenticatorCodeNow(key));
    },
    async () => {
      await page.getByRole("button", { name: "Turn on" }).click();
      await expect(page.getByRole("list", { name: "Backup codes" }).getByRole("listitem")).toHaveCount(10);
      await expect(page.getByRole("button", { name: "Done" })).toBeDisabled();
      await page.getByLabel("I’ve saved these codes").check();
      await page.getByRole("button", { name: "Done" }).click();
      await expect(page.getByText("Asks for a code from your authenticator app")).toBeVisible();
    },
  ]);
});

test("with two-step on, signing in asks for a code and a backup code works once", async ({ page }) => {
  await setUpHome(page);
  await openPrivacy(page);
  const backupCodes = await turnOnTwoStep(page);
  await page.getByLabel("I’ve saved these codes").check();
  await page.getByRole("button", { name: "Done" }).click();
  await page.context().clearCookies();

  await walkFlow(page, "sign-in-with-a-code", [
    async () => {
      await page.goto("/");
      await signInWithPassword(page);
      await expect(page.getByRole("heading", { name: "Enter your code" })).toBeVisible();
    },
    async () => {
      await page.getByLabel("6-digit code").fill("123456");
      await page.getByRole("button", { name: "Sign in" }).click();
      await expect(page.getByRole("alert")).toContainText("That code didn't work");
    },
    async () => {
      await page.getByRole("button", { name: "Use a backup code instead" }).click();
      await page.getByLabel("Backup code").fill(backupCodes[0]);
      await page.getByRole("button", { name: "Sign in" }).click();
      await expect(page.getByRole("heading", { name: "Today" })).toBeVisible();
    },
  ]);
});

test("Privacy & security shows your devices, signs one out, and downloads your data", async ({ page, browser, baseURL }) => {
  await setUpHome(page);
  const laptop = await (await browser.newContext({ baseURL })).newPage();
  await laptop.goto("/");
  await signInWithPassword(laptop);

  await walkFlow(page, "privacy-and-security", [
    async () => {
      await openPrivacy(page);
      await expect(page.getByRole("region", { name: "Who sees what" })).toContainText("Only you");
    },
    async () => {
      await expect(page.getByRole("region", { name: "Where you're signed in" }).getByRole("listitem")).toHaveCount(2);
      await expect(page.getByText("This device", { exact: true })).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: /^Sign out / }).first().click();
      await expect(page.getByRole("status")).toContainText("is signed out");
      await expect(page.getByRole("region", { name: "Where you're signed in" }).getByRole("listitem")).toHaveCount(1);
    },
    async () => {
      const download = page.waitForEvent("download");
      await page.getByRole("button", { name: "Download my data" }).click();
      expect((await download).suggestedFilename()).toBe("coordinate-my-data.json");
      await expect(page.getByRole("region", { name: "Recent security activity" })).toContainText("Signed in");
    },
  ]);
});

test("turning two-step off needs your password and a code", async ({ page }) => {
  await setUpHome(page);
  await openPrivacy(page);
  const backupCodes = await turnOnTwoStep(page);
  await page.getByLabel("I’ve saved these codes").check();
  await page.getByRole("button", { name: "Done" }).click();

  await walkFlow(page, "turn-off-two-step", [
    async () => {
      await page.getByRole("button", { name: "Turn off two-step sign-in" }).click();
      await expect(page.getByRole("heading", { name: "Turn off two-step sign-in?" })).toBeVisible();
    },
    async () => {
      await page.getByLabel("Your password").fill(PASSWORD);
      await page.getByLabel("Code from your app, or a backup code").fill(backupCodes[1]);
      await page.getByRole("button", { name: "Turn off" }).click();
      await expect(page.getByRole("button", { name: "Turn on two-step sign-in" })).toBeVisible();
    },
  ]);
});
