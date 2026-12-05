import type { Browser, Page } from "@playwright/test";
import { TEAM_ADMIN_NAME } from "../deployments/team-feedback-settings";
import { expect, openAccountMenu, openFeedbackPage, personInNewBrowser, setUpHome, startHouseholdNamed, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

const sentList = (page: Page) => page.getByRole("region", { name: "What you’ve sent" });
const shareTick = (page: Page) => page.getByRole("checkbox", { name: /Also send to the Coordinate team/ });
const SHARED_WORDS = "Could the fridge sort by use-by date?";

async function writeFeedback(page: Page, words: string): Promise<void> {
  await setUpHome(page);
  await openFeedbackPage(page);
  await page.getByLabel("Your feedback").fill(words);
}

async function timOpensTheInbox(browser: Browser, baseURL: string): Promise<Page> {
  const tim = await personInNewBrowser(browser, baseURL, TEAM_ADMIN_NAME);
  await startHouseholdNamed(tim, "Tim’s place");
  await openAccountMenu(tim);
  await tim.getByRole("link", { name: /Feedback from everyone/ }).click();
  return tim;
}

test("ticking share sends one piece of feedback to the Coordinate team and says what was sent", async ({ page }) => {
  await writeFeedback(page, SHARED_WORDS);

  await walkFlow(page, "share-feedback-with-team", [
    async () => {
      await expect(shareTick(page)).not.toBeChecked();
      await shareTick(page).check();
    },
    async () => {
      await expect(page.getByText("The Coordinate version and the date")).toBeVisible();
      await expect(page.getByText(/Not sent: your name, account email, household/)).toBeVisible();
      await page.getByLabel("Email for a reply (optional)").fill("alex.reply@example.com");
    },
    async () => {
      await page.getByRole("button", { name: "Send and share" }).click();
      await expect(page.getByRole("status")).toContainText("sent to the Coordinate team");
    },
    async () => {
      await expect(sentList(page)).toContainText("Sent to the team");
      await expect(shareTick(page)).not.toBeChecked();
    },
  ]);
});

test("feedback kept in the home can be sent to the team later", async ({ page }) => {
  await writeFeedback(page, "Love the week strip");
  await page.getByRole("button", { name: "Send feedback" }).click();
  await expect(sentList(page)).toContainText("Only in this home");

  await sentList(page).getByRole("button", { name: "Send to the team" }).click();

  await expect(sentList(page)).toContainText("Sent to the team");
});

test("a reply email that doesn't look right keeps the words and says how to fix it", async ({ page }) => {
  await writeFeedback(page, SHARED_WORDS);
  await shareTick(page).check();
  await page.getByLabel("Email for a reply (optional)").fill("tim@");

  await page.getByRole("button", { name: "Send and share" }).click();

  await expect(page.getByRole("alert")).toContainText("That email doesn’t look right");
  await expect(page.getByLabel("Email for a reply (optional)")).toHaveAttribute("aria-invalid", "true");
  await expect(page.getByLabel("Your feedback")).toHaveValue(SHARED_WORDS);
});

test("the team admin sorts shared feedback, and nobody else sees the inbox", async ({ page, browser, baseURL }) => {
  await writeFeedback(page, SHARED_WORDS);
  await shareTick(page).check();
  await page.getByLabel("Email for a reply (optional)").fill("alex.reply@example.com");
  await page.getByRole("button", { name: "Send and share" }).click();
  await expect(sentList(page)).toContainText("Sent to the team");
  const tim = await timOpensTheInbox(browser, baseURL ?? "");
  const item = tim.getByRole("article").filter({ hasText: SHARED_WORDS });

  await walkFlow(tim, "triage-team-feedback", [
    async () => {
      await expect(tim.getByRole("heading", { name: "Feedback from everyone" })).toBeVisible();
    },
    async () => {
      await expect(item).toContainText("alex.reply@example.com");
      await expect(item.getByRole("button", { name: "New" })).toHaveAttribute("aria-pressed", "true");
    },
    async () => {
      await item.getByRole("button", { name: "Planned" }).click();
      await expect(item.getByRole("button", { name: "Planned" })).toHaveAttribute("aria-pressed", "true");
      await item.getByLabel("Tags (separate with commas)").fill("fridge, sorting");
      await item.getByRole("button", { name: "Save tags" }).click();
      await expect(item.getByText("sorting")).toBeVisible();
    },
    async () => {
      await tim.getByRole("group", { name: "Status", exact: true }).getByRole("button", { name: "Done" }).click();
      await expect(tim.getByText("Nothing matches")).toBeVisible();
    },
  ]);
  await openAccountMenu(page);
  await expect(page.getByRole("link", { name: /Feedback from everyone/ })).toHaveCount(0);
});

test("the team inbox says when nothing has been shared yet", async ({ browser, baseURL }) => {
  const tim = await timOpensTheInbox(browser, baseURL ?? "");

  await expect(tim.getByText("No shared feedback yet")).toBeVisible();
});
