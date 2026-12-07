import type { Page } from "@playwright/test";
import { expect, openAccountMenu, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

const VERSION_ADDRESS = "**/api/version";
const WHATS_NEW_ADDRESS = "**/api/whats-new";
const UPDATE_CHANGE = "Show the version, updates and what’s new";

const runningVersion = (version: string) => ({
  build: `Coordinate ${version}`,
  products: [{ product: "Coordinate", version }],
});

const whatsNewAt = (version: string) => ({
  products: [{
    product: "Coordinate",
    version,
    releases: [
      { version, released_at: "2026-12-07T01:00:00Z", changes: [UPDATE_CHANGE] },
      { version: "v1.6.0", released_at: "2026-12-06T02:00:00Z", changes: ["Plan trips and events together, with guests and their own AIs"] },
    ],
  }],
});

async function serverRuns(page: Page, version: string): Promise<void> {
  await page.unroute(VERSION_ADDRESS);
  await page.unroute(WHATS_NEW_ADDRESS);
  await page.route(VERSION_ADDRESS, (route) => route.fulfill({ json: runningVersion(version) }));
  await page.route(WHATS_NEW_ADDRESS, (route) => route.fulfill({ json: whatsNewAt(version) }));
}

async function pageLooksForUpdates(page: Page): Promise<void> {
  await page.evaluate(() => document.dispatchEvent(new Event("visibilitychange")));
}

test("see your version, what's new, and an update arriving while Coordinate is open", async ({ page }) => {
  await serverRuns(page, "v1.7.0");
  await setUpHome(page);

  await walkFlow(page, "see-whats-new", [
    async () => {
      await openAccountMenu(page);
      await expect(page.getByRole("link", { name: /What’s new/ })).toContainText("Coordinate v1.7.0");
      await page.getByRole("link", { name: /What’s new/ }).click();
    },
    async () => {
      await expect(page.getByRole("heading", { name: "What’s new", level: 1 })).toBeVisible();
      const newest = page.getByRole("article", { name: "Coordinate v1.7.0" });
      await expect(newest).toContainText("Your version");
      await expect(newest).toContainText("7 Dec 2026");
      await expect(newest).toContainText(UPDATE_CHANGE);
      await expect(page.getByRole("article", { name: "Coordinate v1.6.0" })).not.toContainText("Your version");
    },
    async () => {
      await serverRuns(page, "v1.8.0");
      await pageLooksForUpdates(page);
      await expect(page.getByRole("status").filter({ hasText: "Updating to the latest version" })).toContainText("Coordinate v1.8.0 is ready");
      await page.waitForEvent("load");
    },
    async () => {
      await page.getByRole("link", { name: "Today" }).first().click();
      const notice = page.getByRole("region", { name: "You’re on the latest version" });
      await expect(notice).toContainText("Coordinate v1.8.0 is installed.");
      await notice.getByRole("button", { name: "Got it" }).click();
      await expect(notice).toHaveCount(0);
    },
  ]);
});

test("a copy with no version info says so instead of listing versions", async ({ page }) => {
  await setUpHome(page);

  await page.goto("/whats-new");

  await expect(page.getByText("No version info in this copy")).toBeVisible();
  await expect(page.getByRole("article")).toHaveCount(0);
});

test("when what's new can't be loaded, it says so and offers to try again", async ({ page }) => {
  await setUpHome(page);
  await page.route(WHATS_NEW_ADDRESS, (route) => route.fulfill({ status: 500, json: { error: "down" } }));

  await page.goto("/whats-new");
  await expect(page.getByText("Couldn’t load what’s new.")).toBeVisible();
  await page.unroute(WHATS_NEW_ADDRESS);
  await page.getByRole("button", { name: "Try again" }).click();

  await expect(page.getByText("No version info in this copy")).toBeVisible();
});

test("an update in the inbox links to what's new", async ({ page }) => {
  await setUpHome(page);
  await page.route("**/api/notifications/inbox", (route) =>
    route.fulfill({ json: { new_count: 1, items: [{ kind: "update", id: "Coordinate v1.8.0", title: "Updating to the latest version", detail: "Coordinate v1.8.0", from_member_id: null, from_name: null, starts_at: null, at: new Date().toISOString(), is_new: true }] } }),
  );

  await page.goto("/inbox");

  const today = page.getByRole("region", { name: "Today" });
  await expect(today).toContainText("Updating to the latest version");
  await expect(today).toContainText("Coordinate v1.8.0");
  await today.getByRole("link", { name: "See what’s new" }).click();
  await expect(page.getByRole("heading", { name: "What’s new", level: 1 })).toBeVisible();
});
