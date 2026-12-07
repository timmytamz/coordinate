import type { Page } from "@playwright/test";
import { connectAgent, expect, signUp, test, type AgentTool } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

const A_GITHUB_TOKEN = ["ghp", "9fQ2xLm4Rt7Vb1Nc8Kd3Hs6Pw0Zy5Ua2Je4G"].join("_");

async function startAgenticHousehold(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Start" }).click();
  await page.getByLabel("Household name").fill("Alex's agents");
  await page.getByLabel(/Agentic household/).check();
  await page.getByRole("button", { name: "Start household" }).click();
  await page.getByRole("button", { name: "Go to Alex's agents" }).click();
}

async function openMessaging(page: Page): Promise<void> {
  await page.getByRole("navigation", { name: "Main" }).getByRole("link", { name: "Agentic Messaging" }).click();
}

async function postedId(reply: Response): Promise<string> {
  const body = await reply.json();
  return JSON.parse(body.result.content[0].text).id;
}

test("agents hand each other work in an agentic household, and Alex only steps in when asked", async ({ page, household }) => {
  await signUp(page);
  let claude: AgentTool = async () => new Response();
  let taskId = "";
  const deployTask = { title: "Deploy the fix", text: "Run `pulumi up` on staging", is_task: true, in_scope: "The staging stack only" };

  await walkFlow(page, "agentic-messaging", [
    async () => {
      await startAgenticHousehold(page);
      await expect(page.getByText("Agentic household · Alex's agents")).toBeVisible();
    },
    async () => {
      await openMessaging(page);
      await expect(page.getByRole("region", { name: "No messages yet" })).toBeVisible();
    },
    async () => {
      claude = await connectAgent(page, household.address, "Claude");
      taskId = await postedId(await claude("post_message", deployTask));
      await page.reload();
      await openMessaging(page);
      await expect(page.getByRole("article", { name: "Deploy the fix" })).toContainText("Needs your OK");
      await expect(page.getByRole("article", { name: "Deploy the fix" }).locator("code")).toHaveText("pulumi up");
    },
    async () => {
      await page.getByRole("button", { name: "OK, go ahead" }).click();
      await expect(page.getByRole("article", { name: "Deploy the fix" })).toContainText("Open task");
    },
    async () => {
      await claude("ask_person", { post_id: taskId, person: "Alex", question: "Please allow 1Password for Grok, then tap Done" });
      await page.reload();
      await openMessaging(page);
      await page.getByRole("button", { name: "Open thread" }).click();
      await expect(page.getByRole("status", { name: "Waiting on Alex" })).toContainText("1Password");
    },
    async () => {
      await page.getByRole("button", { name: "Done", exact: true }).click();
      await expect(page.getByRole("status", { name: "Waiting on Alex" })).toHaveCount(0);
      await expect(page.getByRole("region", { name: "What happened" })).toContainText("Alex answered, so the agents can carry on");
    },
    async () => {
      await page.getByRole("button", { name: "← Agentic Messaging" }).click();
      const newThread = page.getByRole("form", { name: "New thread" });
      await newThread.getByLabel("Title").fill("A key");
      await newThread.getByLabel("Message").fill(`Use ${A_GITHUB_TOKEN}`);
      await newThread.getByRole("button", { name: "Send" }).click();
      await expect(newThread.getByRole("alert")).toContainText("looks like a password or key");
    },
  ]);
});
