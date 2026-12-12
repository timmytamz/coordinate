import { expect, joinWithCode, personInNewBrowser, setUpHome, signUp, startHouseholdNamed, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import { lastShared, lastSharedLink, useStandInShareSheet } from "./share-sheet";
import type { Page } from "@playwright/test";
import { SHARED_HOME_HOST } from "../../playwright.config";

// why: a plain-http address other than localhost has no real share sheet, and loopback addresses get no link
test.use({ baseURL: async ({ household }, use) => use(household.address.replace("localhost", SHARED_HOME_HOST)) });

function inviteCard(page: Page) {
  return page.getByRole("region", { name: "Invite the people you live with" });
}

function inviteSheet(page: Page) {
  return page.getByRole("dialog", { name: "Invite someone" });
}

function inviteButtonOnToday(page: Page) {
  return page.getByRole("button", { name: "Invite someone" });
}

test("inviting from Today: a card while you're on your own, then one Invite someone button", async ({ page, browser, baseURL }) => {
  await useStandInShareSheet(page);
  const joinCode = await setUpHome(page, "Home");
  let sam: Page | undefined;

  await walkFlow(page, "invite-from-today", [
    async () => {
      await inviteCard(page).getByRole("button", { name: "Share invite link" }).click();
      expect(await lastShared(page)).toContain("Join Home on Coordinate");
      await expect(inviteButtonOnToday(page)).toBeHidden();
    },
    async () => {
      await inviteCard(page).getByRole("button", { name: "Not now" }).click();
      await inviteButtonOnToday(page).click();
      await inviteSheet(page).getByRole("button", { name: "Share invite link" }).click();
      expect(await lastSharedLink(page)).not.toBe("");
      await inviteSheet(page).getByRole("button", { name: "Close" }).click();
    },
    async () => {
      sam = await personInNewBrowser(browser, baseURL ?? "", "Sam");
      await joinWithCode(sam, joinCode, "Home");
      await page.reload();
      await expect(page.getByRole("img", { name: "Sam" })).toBeVisible();
      await expect(inviteButtonOnToday(page)).toBeVisible();
      await expect(inviteCard(page)).toBeHidden();
    },
    async () => {
      await expect((sam as Page).getByRole("img", { name: "Alex" })).toBeVisible();
      await expect(inviteButtonOnToday(sam as Page)).toBeHidden();
    },
  ]);
});

test("after Not now, the invite card stays away when Today opens again", async ({ page }) => {
  await setUpHome(page, "Home");

  await inviteCard(page).getByRole("button", { name: "Not now" }).click();
  await page.reload();

  await expect(inviteButtonOnToday(page)).toBeVisible();
  await expect(inviteCard(page)).toBeHidden();
});

test("when an invite link can't be made, Today says so and lets you try again", async ({ page }) => {
  await signUp(page);
  await page.route("**/api/household/invite-link", (route) => route.fulfill({ status: 500, body: "{}" }));
  await startHouseholdNamed(page, "Home");

  await expect(inviteCard(page).getByRole("alert")).toContainText("Couldn’t make an invite link just now");
  await page.unroute("**/api/household/invite-link");
  await inviteCard(page).getByRole("button", { name: "Try again" }).click();

  await expect(inviteCard(page).getByRole("button", { name: "Share invite link" })).toBeVisible();
});
