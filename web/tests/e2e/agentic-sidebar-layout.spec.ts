import type { Page } from "@playwright/test";
import { expect, signUp, test } from "./household-fixture";
import { SCREENS, openOnScreen } from "./layout-steps";

const SCREENS_WITH_A_SIDEBAR = SCREENS.filter((screen) => screen.width > 720);
const ONE_LINE_OF_HOUSEHOLD_NAME = 56;

async function startTimsAgents(page: Page): Promise<void> {
  await signUp(page);
  await page.getByRole("button", { name: "Start" }).click();
  await page.getByLabel("Household name").fill("Tim's Agents");
  await page.getByLabel(/Agentic household/).check();
  await page.getByRole("button", { name: "Start household" }).click();
  await page.getByRole("button", { name: "Go to Tim's Agents" }).click();
}

for (const screen of SCREENS_WITH_A_SIDEBAR) {
  test(`on a ${screen.name} the sidebar shows the agentic household's name on one line with its arrow beside it`, async ({ page }) => {
    await startTimsAgents(page);

    await openOnScreen(page, "/", screen);
    const nameRow = await page.getByRole("button", { name: /Switch household/ }).locator(".switcher-name").boundingBox();

    expect(nameRow?.height).toBeLessThan(ONE_LINE_OF_HOUSEHOLD_NAME / 2);
  });

  test(`on a ${screen.name} the sidebar says it's an agentic household on its own line`, async ({ page }) => {
    await startTimsAgents(page);

    await openOnScreen(page, "/", screen);
    const switcher = page.getByRole("button", { name: /Switch household/ });

    await expect(switcher.locator(".switcher-kind")).toHaveText("Agentic household");
    expect((await switcher.locator(".switcher-kind").boundingBox())?.height).toBeLessThan(ONE_LINE_OF_HOUSEHOLD_NAME / 2);
  });
}
