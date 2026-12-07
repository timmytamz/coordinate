import { expect, type Page } from "@playwright/test";
import { connectAgent, setUpHome, type AgentTool } from "./household-fixture";

export const searchSheet = (page: Page) => page.getByRole("dialog", { name: "Search" });
export const searchBox = (page: Page) => searchSheet(page).getByRole("combobox", { name: "Search everything" });

export async function setUpHomeWithLemons(page: Page, address: string): Promise<AgentTool> {
  await setUpHome(page);
  const agent = await connectAgent(page, address, "Claude");
  await agent("add_item", { name: "Lemons", place: "fridge", quantity: 4 });
  await agent("add_to_shopping_list", { name: "Lemon" });
  await page.reload();
  return agent;
}

export async function openSearchWithKeys(page: Page, keys: string): Promise<void> {
  await expect(page.getByRole("navigation", { name: "Main" }).getByRole("button", { name: /Search/ })).toBeVisible();
  await expect(async () => {
    if (!(await searchSheet(page).isVisible())) await page.keyboard.press(keys);
    await expect(searchBox(page)).toBeFocused({ timeout: 1000 });
  }).toPass();
}
