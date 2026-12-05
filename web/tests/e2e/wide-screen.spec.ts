import type { Locator, Page } from "@playwright/test";
import { expect, setUpHome, test } from "./household-fixture";

const WIDE_DESKTOP = { width: 2464, height: 1256 };
const LAPTOP = { width: 1280, height: 800 };
const PIXELS_OF_ROUNDING = 2;

async function setUpHomeOnScreen(page: Page, screen: { width: number; height: number }): Promise<void> {
  await setUpHome(page);
  await page.setViewportSize(screen);
  await expect(page.getByRole("heading", { level: 2, name: /What changed/ })).toBeVisible();
}

async function boxOf(locator: Locator): Promise<{ x: number; y: number; width: number }> {
  const box = await locator.boundingBox();
  if (!box) throw new Error("expected the element to be on screen");
  return box;
}

async function emptySpaceEitherSideOfThePage(page: Page): Promise<{ left: number; right: number }> {
  const sidebar = await boxOf(page.getByRole("navigation", { name: "Main" }));
  const content = await boxOf(page.getByRole("main"));
  const viewportWidth = page.viewportSize()?.width ?? 0;
  return { left: content.x - (sidebar.x + sidebar.width), right: viewportWidth - (content.x + content.width) };
}

async function panelsBesideFromYourAgents(page: Page): Promise<number> {
  const panelTops = await page.getByRole("main").getByRole("region").evaluateAll((panels) =>
    panels.map((panel) => ({ name: panel.getAttribute("aria-label"), top: (panel as HTMLElement).offsetTop })),
  );
  const agentsTop = panelTops.find((panel) => panel.name === "From your agents")?.top;
  return panelTops.filter((panel) => panel.top === agentsTop).length;
}

test("on a wide computer screen the page sits in the middle instead of hugging the left", async ({ page }) => {
  await setUpHomeOnScreen(page, WIDE_DESKTOP);

  const emptySpace = await emptySpaceEitherSideOfThePage(page);

  expect(Math.abs(emptySpace.left - emptySpace.right)).toBeLessThanOrEqual(PIXELS_OF_ROUNDING);
});

test("on a wide computer screen the Today panels spread across three columns", async ({ page }) => {
  await setUpHomeOnScreen(page, WIDE_DESKTOP);

  const panelsInTheFirstRow = await panelsBesideFromYourAgents(page);

  expect(panelsInTheFirstRow).toBe(3);
});

test("on a laptop the page still fills the space beside the sidebar", async ({ page }) => {
  await setUpHomeOnScreen(page, LAPTOP);

  const emptySpace = await emptySpaceEitherSideOfThePage(page);

  expect([emptySpace.left, emptySpace.right]).toEqual([0, 0]);
});
