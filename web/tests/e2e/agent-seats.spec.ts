import type { Page } from "@playwright/test";
import { expect, signUp, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import { SeatsFake } from "./agent-seats-fixture";

async function startAgenticHousehold(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Start" }).click();
  await page.getByLabel("Household name").fill("Alex's agents");
  await page.getByLabel(/Agentic household/).check();
  await page.getByRole("button", { name: "Start household" }).click();
  await page.getByRole("button", { name: "Go to Alex's agents" }).click();
  await page.getByRole("navigation", { name: "Main" }).getByRole("link", { name: "Agentic Messaging" }).click();
}

test("Alex lets Coordinate run Claude, with the model, the daily limit and today's spending in plain sight", async ({ page }) => {
  const seats = await SeatsFake.on(page);
  await signUp(page);
  const agents = page.getByRole("region", { name: "Agents Coordinate runs" });

  await walkFlow(page, "agents-coordinate-runs", [
    async () => {
      await startAgenticHousehold(page);
      await expect(agents.getByRole("form", { name: "Add Claude" })).toBeVisible();
      await expect(agents.getByRole("form", { name: "Add Grok" })).toBeVisible();
    },
    async () => {
      const addClaude = agents.getByRole("form", { name: "Add Claude" });
      await addClaude.getByRole("textbox", { name: "Anthropic API key" }).fill("sk-ant-alex");
      await addClaude.getByRole("radio", { name: /Haiku 5.5/ }).check();
      await expect(addClaude).toContainText("≈ 1000 Haiku 5.5 replies");
      await addClaude.getByRole("button", { name: "Check the key and add Claude" }).click();
      expect(seats.drafts[0]).toMatchObject({ pays_with: "anthropic", key: "sk-ant-alex", model: "claude-haiku-5-5", daily_limit_us_dollars: 1 });
    },
    async () => {
      await expect(agents.getByRole("listitem", { name: "Claude" })).toContainText("US$0.42 of US$1.00 today");
      await expect(agents.getByRole("meter", { name: "Claude spent today" })).toBeVisible();
      await expect(agents.getByRole("status")).toContainText("Spent today by all agents: US$0.42");
    },
    async () => {
      const claude = agents.getByRole("listitem", { name: "Claude" });
      await claude.getByRole("button", { name: "Change model or limit" }).click();
      await claude.getByLabel(/Most Claude can spend a day/).fill("2.50");
      await claude.getByRole("button", { name: "Save" }).click();
      await expect(claude).toContainText("of US$2.50 today");
    },
    async () => {
      const claude = agents.getByRole("listitem", { name: "Claude" });
      await claude.getByRole("button", { name: "Pause" }).click();
      await expect(claude).toContainText("Paused");
    },
  ]);
});
