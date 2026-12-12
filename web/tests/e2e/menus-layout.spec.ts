import type { Page } from "@playwright/test";
import { expect, signUp, test } from "./household-fixture";
import { SCREENS, openOnScreen, setUpABusyHome, wordsBrokenOrSpillingIn } from "./layout-steps";

const WIDE = 721;

async function ownTwoHomesOneAgentic(page: Page): Promise<void> {
  await signUp(page);
  await page.getByRole("button", { name: "Start" }).click();
  await page.getByLabel("Household name").fill("Nancarrow Street");
  await page.getByRole("button", { name: "Start household" }).click();
  await page.getByRole("button", { name: "Go to Nancarrow Street" }).click();
  await page.getByRole("button", { name: "Switch household" }).click();
  await page.getByRole("menuitem", { name: "+ Start or join another" }).click();
  await page.getByRole("button", { name: "Start" }).click();
  await page.getByLabel("Household name").fill("Tim's Agents");
  await page.getByLabel(/Agentic household/).check();
  await page.getByRole("button", { name: "Start household" }).click();
  await page.getByRole("button", { name: "Go to Tim's Agents" }).click();
}

async function openHouseholdChoices(page: Page, width: number): Promise<string> {
  if (width >= WIDE) {
    await page.getByRole("button", { name: "Switch household" }).click();
    return ".switcher-menu";
  }
  await page.locator(".account-phone").click();
  return ".account-sheet";
}

for (const screen of SCREENS) {
  test(`on a ${screen.name} each household in the household menu keeps its name, role and Agentic tag tidy`, async ({ page }) => {
    // Arrange
    await ownTwoHomesOneAgentic(page);
    await openOnScreen(page, "/", screen);

    // Act
    const menu = await openHouseholdChoices(page, screen.width);

    // Assert
    expect(await wordsBrokenOrSpillingIn(page, menu)).toEqual([]);
    await expect(page.locator(menu).getByText("Agentic", { exact: true })).toBeVisible();
  });
}

const OVERLAYS = [
  { name: "account menu", selector: ".account-sheet", open: (page: Page) => page.getByRole("button", { name: "Your account and household" }).locator("visible=true").click() },
  { name: "Add something", selector: ".quick-add-sheet", open: (page: Page) => page.getByRole("button", { name: "Add", exact: true }).locator("visible=true").first().click() },
  { name: "search", selector: ".search-sheet", open: async (page: Page) => {
    await page.getByRole("button", { name: /Search/ }).locator("visible=true").first().click();
    await page.getByLabel("Search everything").fill("milk");
  } },
];

for (const screen of SCREENS) {
  test(`on a ${screen.name} the account menu, Add something and search keep every choice on its own tidy line`, async ({ page, household }) => {
    // Arrange
    await setUpABusyHome(page, household.address);
    const problems: Record<string, string[]> = {};

    for (const overlay of OVERLAYS) {
      // Act
      await openOnScreen(page, "/", screen);
      await overlay.open(page);
      await page.locator(overlay.selector).waitFor();
      const found = await wordsBrokenOrSpillingIn(page, overlay.selector);
      if (found.length > 0) problems[overlay.name] = found;
    }

    // Assert
    expect(problems).toEqual({});
  });
}

for (const screen of SCREENS) {
  test(`on a ${screen.name} every kind in Add something keeps its choices on tidy lines`, async ({ page, household }) => {
    // Arrange
    await setUpABusyHome(page, household.address);
    await openOnScreen(page, "/", screen);
    await page.getByRole("button", { name: "Add", exact: true }).locator("visible=true").first().click();
    const kinds = page.getByRole("group", { name: "What kind" }).getByRole("button");
    const problems: Record<string, string[]> = {};

    for (const [position, kind] of (await kinds.allTextContents()).entries()) {
      // Act
      await kinds.nth(position).click();
      const found = await wordsBrokenOrSpillingIn(page, ".quick-add-sheet");
      if (found.length > 0) problems[kind] = found;
    }

    // Assert
    expect(problems).toEqual({});
  });
}
