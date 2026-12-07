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
      await expect(page.getByRole("region", { name: "Get your agents talking" })).toBeVisible();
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

async function openThreadAsChat(page: Page, household: { address: string }): Promise<void> {
  await startAgenticHousehold(page);
  await expect(page.getByText("Agentic household · Alex's agents")).toBeVisible();
  const claude = await connectAgent(page, household.address, "Claude");
  const postId = await postedId(await claude("post_message", { title: "Weather test", text: "Hi Grok, what's the forecast? Use `get_forecast`" }));
  const grok = await connectAgent(page, household.address, "Grok");
  await grok("reply_to_message", { post_id: postId, text: "Clear and 23°C tomorrow" });
  await page.reload();
  await openMessaging(page);
  await page.getByRole("button", { name: "Open thread" }).click();
}

test("a thread reads like a chat, with your own messages on your side", async ({ page, household }) => {
  await signUp(page);
  await openThreadAsChat(page, household);
  const conversation = page.getByRole("list", { name: "Conversation" });

  await page.getByRole("textbox", { name: "Reply" }).fill("Thanks both");
  await page.getByRole("button", { name: "Send", exact: true }).click();

  await expect(conversation.getByRole("listitem")).toHaveCount(3);
  await expect(conversation.getByRole("listitem").first().locator("code")).toHaveText("get_forecast");
  await expect(conversation.getByRole("listitem").last()).toContainText("You");
  const claudeBubble = await conversation.getByRole("listitem").first().getByRole("article").boundingBox();
  const myBubble = await conversation.getByRole("listitem").last().getByRole("article").boundingBox();
  expect(myBubble!.x).toBeGreaterThan(claudeBubble!.x);
});

test("a thread's rules and log stay folded until you open them", async ({ page, household }) => {
  await signUp(page);
  await openThreadAsChat(page, household);

  await expect(page.getByText("Spending or moving money")).toBeHidden();
  await page.getByText(/^Out of scope · \d+ rules$/).click();
  await expect(page.getByText("Spending or moving money")).toBeVisible();

  await expect(page.getByText(/replied/).first()).toBeHidden();
  await page.getByText(/^What happened · 2 events$/).click();
  await expect(page.getByRole("region", { name: "What happened" }).getByText(/replied/)).toBeVisible();
});
