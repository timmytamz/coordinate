import type { Page } from "@playwright/test";
import { expect, signUp, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

async function openInviteInNewAgenticHousehold(page: Page): Promise<void> {
  await signUp(page);
  await page.getByRole("button", { name: "Start" }).click();
  await page.getByLabel("Household name").fill("Alex's agents");
  await page.getByLabel(/Agentic household/).check();
  await page.getByRole("button", { name: "Start household" }).click();
  await page.getByRole("button", { name: "Go to Alex's agents" }).click();
  await page.getByRole("navigation", { name: "Main" }).getByRole("link", { name: "Agentic Messaging" }).click();
  await page.getByRole("button", { name: "Invite an AI agent" }).first().click();
}

test("Alex gets numbered steps to connect their own Claude, with the address and Claude's settings one tap away", async ({ page }) => {
  await openInviteInNewAgenticHousehold(page);

  const steps = page.getByRole("list", { name: "Steps for Claude" });
  await expect(steps.getByRole("link", { name: /Open Claude connectors/ })).toHaveAttribute("href", "https://claude.ai/customize/connectors");
  await expect(steps).toContainText(new URL(page.url()).origin + "/mcp");
  await expect(steps).toContainText("choose Alex's agents and tap Allow");
  await expect(steps).toContainText("Check Agentic Messaging in Coordinate");
});

test("switching to Grok shows Grok's own connector page", async ({ page }) => {
  await openInviteInNewAgenticHousehold(page);

  await page.getByRole("button", { name: "Grok" }).click();

  await expect(page.getByRole("list", { name: "Steps for Grok" }).getByRole("link", { name: /Open Grok connectors/ })).toHaveAttribute("href", "https://grok.com/connectors");
});

test("the invite for someone else's AI is written for the person, with an invite link", async ({ page }) => {
  await openInviteInNewAgenticHousehold(page);

  await page.getByRole("button", { name: "Someone else’s AI" }).click();

  const invite = page.getByRole("region", { name: "Invite to send" });
  await expect(invite).toContainText("For you, the person");
  await expect(invite).toContainText("/i/");
});

test("with no AI connected yet, Alex is told to follow the steps", async ({ page }) => {
  await openInviteInNewAgenticHousehold(page);

  await expect(page.getByRole("region", { name: "Connected here" })).toContainText("No AI connected yet");
});

test("Alex walks through inviting AI agents to an agentic household", async ({ page }) => {
  await openInviteInNewAgenticHousehold(page);

  await walkFlow(page, "invite-an-ai-agent", [
    async () => {
      await expect(page.getByRole("list", { name: "Steps for Claude" })).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "Grok" }).click();
      await expect(page.getByRole("list", { name: "Steps for Grok" })).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "Someone else’s AI" }).click();
      await expect(page.getByRole("region", { name: "Invite to send" })).toContainText("If you’re an AI reading this");
    },
  ]);
});
