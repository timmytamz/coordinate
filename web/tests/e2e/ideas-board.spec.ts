import type { Browser, Page } from "@playwright/test";
import { TEAM_ADMIN_NAME } from "../deployments/team-feedback-settings";
import { expect, openAccountMenu, openFeedbackPage, personInNewBrowser, setUpHome, startHouseholdNamed, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

const IDEA = "Dark mode for late-night checks";
const sentList = (page: Page) => page.getByRole("region", { name: "What you’ve sent" });
const boardTick = (page: Page) => page.getByRole("checkbox", { name: /Also show it on the public ideas board/ });

async function alexAsksForTheBoard(page: Page): Promise<void> {
  await setUpHome(page);
  await openFeedbackPage(page);
  await page.getByLabel("Your feedback").fill(IDEA);
  await page.getByRole("checkbox", { name: /Also send to the Coordinate team/ }).check();
  await boardTick(page).check();
  await page.getByRole("button", { name: "Send and share" }).click();
  await expect(sentList(page)).toContainText("Asked for the ideas board");
}

async function timApprovesIt(browser: Browser, baseURL: string): Promise<void> {
  const tim = await personInNewBrowser(browser, baseURL, TEAM_ADMIN_NAME);
  await startHouseholdNamed(tim, "Tim’s place");
  await openAccountMenu(tim);
  await tim.getByRole("link", { name: /Feedback from everyone/ }).click();
  await walkFlow(tim, "approve-for-ideas-board", [
    async () => {
      await tim.getByRole("group", { name: "Ideas board" }).getByRole("button", { name: "Waiting for the board" }).click();
      await expect(tim.getByText("Asks to be on the board")).toBeVisible();
    },
    async () => {
      await expect(tim.getByText(/check the words hold no names/)).toBeVisible();
    },
    async () => {
      await tim.getByRole("button", { name: "Show on the board" }).click();
      await expect(tim.getByText("Asks to be on the board")).toHaveCount(0);
    },
  ]);
}

async function openIdeasBoard(page: Page): Promise<void> {
  await openAccountMenu(page);
  await page.getByRole("link", { name: /Ideas board/ }).click();
}

test("the board tick only shows once the feedback is going to the team, and is off each time", async ({ page }) => {
  await setUpHome(page);
  await openFeedbackPage(page);

  await walkFlow(page, "share-on-ideas-board", [
    async () => {
      await expect(boardTick(page)).toHaveCount(0);
      await page.getByRole("checkbox", { name: /Also send to the Coordinate team/ }).check();
      await expect(boardTick(page)).not.toBeChecked();
      await expect(page.getByText(/never your name or email/)).toBeVisible();
      await boardTick(page).check();
      await page.getByLabel("Your feedback").fill(IDEA);
    },
    async () => {
      await page.getByRole("button", { name: "Send and share" }).click();
    },
    async () => {
      await expect(sentList(page)).toContainText("Asked for the ideas board");
      await expect(sentList(page).getByRole("button", { name: `Take “${IDEA}” off the ideas board` })).toBeVisible();
    },
  ]);
});

test("Tim approves an idea, then anyone can vote for it once and take the vote back", async ({ page, browser, baseURL }) => {
  await alexAsksForTheBoard(page);
  await timApprovesIt(browser, baseURL!);

  await walkFlow(page, "vote-on-ideas", [
    async () => {
      await openIdeasBoard(page);
      await expect(page.getByRole("heading", { name: "Ideas board" })).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: `Vote for “${IDEA}”, 0 votes` }).click();
      await expect(page.getByRole("button", { name: `Remove your vote for “${IDEA}”, 1 vote` })).toHaveAttribute("aria-pressed", "true");
    },
    async () => {
      await page.getByRole("button", { name: `Remove your vote for “${IDEA}”, 1 vote` }).click();
      await expect(page.getByRole("button", { name: `Vote for “${IDEA}”, 0 votes` })).toHaveAttribute("aria-pressed", "false");
    },
  ]);
});

test("an empty board says how to get an idea onto it", async ({ page }) => {
  await setUpHome(page);

  await openIdeasBoard(page);

  await expect(page.getByText("Nothing on the board yet.")).toBeVisible();
});

test("the sender can take their idea off the board", async ({ page, browser, baseURL }) => {
  await alexAsksForTheBoard(page);
  await timApprovesIt(browser, baseURL!);

  await sentList(page).getByRole("button", { name: `Take “${IDEA}” off the ideas board` }).click();

  await expect(sentList(page)).not.toContainText("Asked for the ideas board");
  await openIdeasBoard(page);
  await expect(page.getByText("Nothing on the board yet.")).toBeVisible();
});
