import type { Page } from "@playwright/test";
import { expect, setUpHome, signUp, startAgenticHouseholdNamed, test } from "./household-fixture";
import { SCREENS, openOnScreen } from "./layout-steps";

const PHONES = SCREENS.filter((screen) => screen.width <= 720);

const NO_HARD_FRAME = "none";

function shellLook(page: Page): Promise<{ frame: string; glow: string }> {
  return page.locator(".shell").evaluate((shell) => {
    const style = getComputedStyle(shell);
    return { frame: style.boxShadow, glow: style.backgroundImage };
  });
}

test("an agentic household has no hard blue frame around the page", async ({ page }) => {
  await signUp(page);

  await startAgenticHouseholdNamed(page, "Side projects");

  expect((await shellLook(page)).frame).toBe(NO_HARD_FRAME);
});

test("an agentic household has a soft sky glow at the top of the page instead", async ({ page }) => {
  await signUp(page);

  await startAgenticHouseholdNamed(page, "Side projects");

  expect((await shellLook(page)).glow).toContain("linear-gradient");
});

test("the agentic badge says the household's agents are at work", async ({ page }) => {
  await signUp(page);

  await startAgenticHouseholdNamed(page, "Side projects");

  await expect(page.locator(".agentic-badge")).toContainText("Agentic household · Side projects");
  await expect(page.locator(".agentic-badge")).toContainText("agents at work");
});

test("a normal household has no sky glow", async ({ page }) => {
  await setUpHome(page);

  expect((await shellLook(page)).glow).toBe("none");
});

for (const screen of PHONES) {
  test(`on a ${screen.name} the agentic badge stays clear of the search and bell buttons`, async ({ page }) => {
    await signUp(page);
    await startAgenticHouseholdNamed(page, "Side projects");

    await openOnScreen(page, "/", screen);
    const badge = await page.locator(".agentic-badge").boundingBox();
    const search = await page.locator(".search-button").boundingBox();

    expect((badge?.x ?? 0) + (badge?.width ?? 0)).toBeLessThan(search?.x ?? 0);
  });
}
