import type { Page } from "@playwright/test";
import { connectAgent, expect, setUpHome, test, type AgentTool } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

async function toolText(reply: Response): Promise<string> {
  return (await reply.json()).result.content[0].text;
}

async function comeBackToTheApp(page: Page): Promise<void> {
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
}

async function homeWhereClaudeAsksFor(page: Page, address: string, tool: string): Promise<AgentTool> {
  await setUpHome(page);
  const claude = await connectAgent(page, address, "Claude");
  await claude(tool);
  await comeBackToTheApp(page);
  return claude;
}

const inviteCard = (page: Page) => page.getByRole("region", { name: "Claude wants to make an invite link" });

test("an AI's invite link waits until you tap Allow once, then shows as done", async ({ page, household }) => {
  let claude: AgentTool;

  await walkFlow(page, "allow-a-big-ai-action", [
    async () => {
      claude = await homeWhereClaudeAsksFor(page, household.address, "invite_link");
      await expect(inviteCard(page)).toContainText("Waiting for your answer");
      await expect(inviteCard(page)).toContainText("Nothing happens until you answer.");
    },
    async () => {
      await inviteCard(page).getByRole("button", { name: "Review" }).click();
      const sheet = page.getByRole("dialog", { name: "Let Claude make an invite link?" });
      await expect(sheet).toContainText("Anyone who gets the link can join Our place");
      await expect(sheet.getByRole("button", { name: "Don’t allow" })).toBeFocused();
    },
    async () => {
      await page.getByRole("button", { name: "Allow once" }).click();
      const allowed = page.getByRole("region", { name: "Claude can make an invite link, once" });
      await expect(allowed).toContainText("Go back to your AI and tell it you’ve allowed it.");
      await expect(allowed.getByRole("button", { name: "Take it back" })).toBeVisible();
    },
    async () => {
      expect(await toolText(await claude("invite_link"))).toContain("link_path");
      await page.goto("/privacy");
      const history = page.getByRole("region", { name: "What your AIs asked to do" });
      await expect(history).toContainText("Claude wants to make an invite link");
      await expect(history).toContainText("Done");
      await expect(page.getByRole("button", { name: "Take it back" })).toHaveCount(0);
    },
  ]);
});

test("saying no tells the AI no, changes nothing and shows in the history", async ({ page, household }) => {
  const claude = await homeWhereClaudeAsksFor(page, household.address, "download_backup");

  await page.getByRole("button", { name: "Review" }).click();
  await page.getByRole("button", { name: "Don’t allow" }).click();

  await expect(page.getByRole("status")).toContainText("Claude was told no. Nothing was changed.");
  expect(await toolText(await claude("download_backup"))).toContain("said no");
  await page.goto("/privacy");
  await expect(page.getByRole("region", { name: "What your AIs asked to do" })).toContainText("Said no");
});

test("taking it back before the AI acts stops it", async ({ page, household }) => {
  const claude = await homeWhereClaudeAsksFor(page, household.address, "download_backup");
  await page.getByRole("button", { name: "Review" }).click();
  await page.getByRole("button", { name: "Allow once" }).click();

  await page.getByRole("button", { name: "Take it back" }).click();

  await expect(page.getByRole("status")).toContainText("Taken back. Nothing was changed.");
  expect(await toolText(await claude("download_backup"))).toContain("tap Allow once");
});

test("an answer that can't be saved says so and leaves the AI waiting", async ({ page, household }) => {
  await homeWhereClaudeAsksFor(page, household.address, "download_backup");
  await page.getByRole("button", { name: "Review" }).click();
  await page.route("**/api/asks/*/allow", (route) => route.abort());

  await page.getByRole("button", { name: "Allow once" }).click();

  const sheet = page.getByRole("dialog", { name: "Let Claude download a backup of Our place?" });
  await expect(sheet.getByRole("alert")).toContainText("You’re offline, so your AI is still waiting. Reconnect, then answer again.");
  await expect(sheet.getByRole("button", { name: "Allow once" })).toBeEnabled();
});

test("each waiting ask gets its own card, and the history starts empty", async ({ page, household }) => {
  await setUpHome(page);
  await page.goto("/privacy");
  await expect(page.getByRole("region", { name: "What your AIs asked to do" })).toContainText("Your AIs haven’t asked for anything big in the last 30 days.");
  const claude = await connectAgent(page, household.address, "Claude");

  await claude("download_backup");
  await claude("invite_link");
  await comeBackToTheApp(page);

  await expect(page.getByRole("region", { name: "Claude wants to download a backup of Our place" })).toBeVisible();
  await expect(inviteCard(page)).toBeVisible();
});
