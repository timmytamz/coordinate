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

test("Alex wakes Claude on their own plan and picks plan or API key for each thread", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  const seats = await SeatsFake.on(page);
  await signUp(page);
  const agents = page.getByRole("region", { name: "Agents Coordinate runs" });
  const plans = agents.getByRole("region", { name: "Use your subscriptions" });
  const wakeClaude = plans.getByRole("form", { name: "Wake Claude on your plan" });

  await walkFlow(page, "agents-on-your-plan", [
    async () => {
      await startAgenticHousehold(page);
      await expect(wakeClaude).toContainText("make a scheduled task that has the Coordinate connector");
    },
    async () => {
      await wakeClaude.getByRole("button", { name: "Copy the instructions" }).click();
      await expect(wakeClaude.getByRole("button", { name: "Copied" })).toBeVisible();
    },
    async () => {
      await wakeClaude.getByLabel("Scheduled task API link").fill("https://api.anthropic.com/v1/claude_code/routines/trig_01Alex/fire");
      await wakeClaude.getByLabel("Scheduled task token").fill("alex-routine-token");
      await wakeClaude.getByRole("button", { name: "Test and save" }).click();
      await expect(plans.getByRole("listitem", { name: "Claude plan" })).toContainText("0 of 25 wakes this hour");
      expect(seats.planDrafts[0]).toMatchObject({ fire_token: "alex-routine-token" });
    },
    async () => {
      seats.seats = [{ name: "claude", agent: "Claude", key_owner: "Alex", is_yours: true, pays_with: "anthropic", model: "claude-haiku-5-5", daily_limit_us_dollars: 1, spent_today_us_dollars: 0, replies_today: 0, is_paused: false, key_stopped_working: false, limit_reached: false }];
      await page.reload();
      const newThread = page.getByRole("form", { name: "New thread" });
      await newThread.getByLabel("Title").fill("Dinner");
      await newThread.getByLabel("Message").fill("@Claude ideas?");
      await newThread.getByRole("radio", { name: /On the API key/ }).check();
      await newThread.getByRole("radio", { name: /On your plans/ }).check();
      const posted = page.waitForRequest((request) => request.url().endsWith("/api/messages") && request.method() === "POST");
      await newThread.getByRole("button", { name: "Send" }).click();
      expect((await posted).postDataJSON()).toMatchObject({ agents_run_on: "subscription" });
    },
    async () => {
      await page.route("**/api/messages/*", async (route) => {
        if (route.request().method() !== "GET") return route.fallback();
        const answer = await route.fetch();
        return route.fulfill({ response: answer, json: { ...(await answer.json()), agents_on_their_way: ["Claude"], can_choose_how_agents_run: true, agents_run_on: "subscription" } });
      });
      await page.getByRole("article", { name: "Dinner" }).getByRole("button", { name: "Open thread" }).click();
      await expect(page.getByRole("status").filter({ hasText: "Claude is on the way" })).toBeVisible();
      await expect(page.getByRole("radio", { name: /On your plans/ })).toBeChecked();
    },
  ]);
});
