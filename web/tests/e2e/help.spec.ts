import type { Page } from "@playwright/test";
import { connectAgent, emailFor, expect, openAccountMenu, PASSWORD, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

const PHONE = { width: 390, height: 844 };

async function makeAccountWithHome(page: Page, homeName: string): Promise<void> {
  await page.goto("/");
  await page.getByRole("link", { name: "Make an account" }).click();
  await page.getByLabel("Your name").fill("Tim");
  await page.getByLabel("Email").fill(emailFor("Tim"));
  await page.getByLabel("Password").fill(PASSWORD);
  await page.getByLabel("Name your household").fill(homeName);
  await page.getByRole("button", { name: "Create account and household" }).click();
  await page.getByLabel("I've saved it somewhere safe").check();
  await page.getByRole("button", { name: "Continue" }).click();
}

async function openHelp(page: Page): Promise<void> {
  await page.getByRole("navigation", { name: "Main" }).getByRole("link", { name: "Help" }).click();
  await expect(page.getByRole("heading", { name: "How to use Coordinate" })).toBeVisible();
}

test("the beginner tour walks a new person through their phone, their people, their AI and a photo of the fridge", async ({ page, baseURL }) => {
  await makeAccountWithHome(page, "Our place");

  await walkFlow(page, "beginner-tour", [
    async () => {
      await expect(page.getByRole("heading", { name: "Your home, all in one place" })).toBeVisible();
      await expect(page.getByText("Step 1 of 5")).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "Show me how" }).click();
      await expect(page.getByRole("heading", { name: "Put Coordinate on your phone" })).toBeVisible();
      await page.getByRole("button", { name: "iPhone" }).click();
      await expect(page.getByText("Add to Home Screen", { exact: false }).first()).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "Next" }).click();
      await expect(page.getByRole("heading", { name: "Invite the people you live with" })).toBeVisible();
      await expect(page.getByRole("region", { name: "Invite someone" })).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "Next" }).click();
      await expect(page.getByRole("heading", { name: "Let your AI do the typing" })).toBeVisible();
      await expect(page.getByText(`${baseURL}/mcp`)).toBeVisible();
      await expect(page.getByRole("status")).toContainText("Waiting for your AI");
    },
    async () => {
      await page.getByRole("button", { name: "Next" }).click();
      await expect(page.getByRole("heading", { name: "Snap your fridge" })).toBeVisible();
      await page.getByRole("button", { name: "Go to Our place" }).click();
      await expect(page.getByRole("navigation", { name: "Main" })).toContainText("Our place");
      await expect(page.getByText("New here? Take the tour")).toHaveCount(0);
    },
  ]);
});

test("you can go back a step in the tour", async ({ page }) => {
  await makeAccountWithHome(page, "Our place");
  await page.getByRole("button", { name: "Show me how" }).click();

  await page.getByRole("button", { name: "Back" }).click();

  await expect(page.getByRole("heading", { name: "Your home, all in one place" })).toBeVisible();
});

test("someone who skipped the tour is offered it on Today, and Not now hides it", async ({ page }) => {
  await makeAccountWithHome(page, "Our place");
  await page.getByRole("button", { name: "Skip, I’ll look around" }).click();

  const card = page.getByRole("region", { name: "New here? Take the tour" });
  await expect(card).toBeVisible();
  await card.getByRole("button", { name: "Not now" }).click();

  await expect(card).toHaveCount(0);
  await page.reload();
  await expect(page.getByRole("navigation", { name: "Main" })).toContainText("Our place");
  await expect(card).toHaveCount(0);
});

test("finding help: search with a plain word, read a topic, and take the tour again", async ({ page }) => {
  await setUpHome(page);

  await walkFlow(page, "find-help", [
    async () => {
      await openHelp(page);
      await expect(page.getByRole("region", { name: "Getting started" })).toBeVisible();
    },
    async () => {
      await page.getByLabel("Find a help topic").fill("invite");
      await expect(page.getByRole("button", { name: /Invite people or join a home/ })).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: /Invite people or join a home/ }).click();
      await expect(page.getByRole("heading", { name: "Invite people or join a home" })).toBeVisible();
      await expect(page.getByRole("list", { name: "Steps" })).toContainText("Invite someone");
      await page.getByRole("button", { name: "Back to Help" }).click();
    },
    async () => {
      await page.getByLabel("Find a help topic").fill("wifi");
      await expect(page.getByRole("status")).toContainText("No help topic matches “wifi”");
      await page.getByLabel("Find a help topic").fill("");
    },
    async () => {
      await page.getByRole("button", { name: "Start the tour" }).click();
      await expect(page.getByRole("heading", { name: "Your home, all in one place" })).toBeVisible();
    },
  ]);
});

test("the tour ticks off your AI when it is already connected", async ({ page, baseURL }) => {
  await setUpHome(page);
  await connectAgent(page, baseURL ?? "", "Claude");
  await openHelp(page);
  await page.getByRole("button", { name: "Start the tour" }).click();

  for (let step = 0; step < 3; step += 1) await page.getByRole("button", { name: /Show me how|Next/ }).click();

  await expect(page.getByRole("heading", { name: "Let your AI do the typing" })).toBeVisible();
  await expect(page.getByRole("status")).toContainText("Your AI is connected");
});

test("on a phone, Help is in the account menu", async ({ page }) => {
  await setUpHome(page);
  await page.setViewportSize(PHONE);

  await openAccountMenu(page);
  await page.getByRole("link", { name: /Help/ }).click();

  await expect(page.getByRole("heading", { name: "How to use Coordinate" })).toBeVisible();
});
