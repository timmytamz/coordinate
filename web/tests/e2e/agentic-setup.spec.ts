import type { Page } from "@playwright/test";
import { connectAgent, expect, signUp, test, type AgentTool } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import { SeatsFake } from "./agent-seats-fixture";

const HELLO_FROM_CLAUDE = "Hello Alex! I can pick up tasks posted here and hand steps to Grok.";

async function startAgenticHousehold(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Start" }).click();
  await page.getByLabel("Household name").fill("Alex's agents");
  await page.getByLabel(/Agentic household/).check();
  await page.getByRole("button", { name: "Start household" }).click();
}

async function openAgenticMessaging(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Skip for now: go to Alex's agents" }).click();
  await page.getByRole("navigation", { name: "Main" }).getByRole("link", { name: "Agentic Messaging" }).click();
}

async function answerOf(response: Response): Promise<{ posts: { id: string }[] }> {
  const body = await response.json();
  return JSON.parse(body.result.content[0].text);
}

async function agentRepliesToTheFirstPost(agent: AgentTool, text: string): Promise<void> {
  const board = await answerOf(await agent("read_messages"));
  await agent("reply_to_message", { post_id: board.posts[0].id, text });
}

async function skipStep(page: Page, heading: string): Promise<void> {
  await expect(page.getByRole("heading", { name: heading })).toBeVisible();
  await page.getByRole("button", { name: "Skip this step" }).click();
}

function setupCard(page: Page) {
  return page.getByRole("region", { name: "Get your agents talking" });
}

test("Alex goes from a new agentic household to agents talking, with the most a key can cost in plain sight", async ({ page, baseURL }) => {
  const seats = await SeatsFake.on(page);
  await signUp(page);
  let claude: AgentTool;

  await walkFlow(page, "agentic-setup", [
    async () => {
      await startAgenticHousehold(page);
      await expect(page.getByRole("heading", { name: "Alex's agents is ready" })).toBeVisible();
      await expect(page.getByRole("region", { name: "Next: get your agents talking" })).toContainText("4 short steps, about 5 minutes");
    },
    async () => {
      await page.getByRole("button", { name: "Set up my agents" }).click();
      await expect(page.getByRole("heading", { name: "Connect your AI" })).toBeVisible();
      await expect(page.getByText("Step 1 of 4")).toBeVisible();
      await expect(page.getByRole("status")).toContainText("Waiting for your AI to connect");
    },
    async () => {
      claude = await connectAgent(page, baseURL ?? "", "Claude");
      await expect(page.getByRole("status")).toContainText("Claude is connected", { timeout: 10_000 });
      await page.getByRole("button", { name: "Next: add a second AI" }).click();
    },
    async () => {
      await expect(page.getByRole("heading", { name: "Add a second AI" })).toBeVisible();
      await expect(page.getByRole("radio", { name: /Another of my AI apps/ })).toBeChecked();
      await page.getByRole("button", { name: "Skip this step" }).click();
    },
    async () => {
      await expect(page.getByRole("heading", { name: "How should agents reply by themselves?" })).toBeVisible();
      await page.getByRole("radio", { name: /An API key/ }).check();
      const addClaude = page.getByRole("form", { name: "Add Claude" });
      await expect(addClaude.getByRole("region", { name: "Most this can cost you" })).toContainText("US$1.00");
      await expect(addClaude.getByRole("region", { name: "Most this can cost you" })).toContainText("At most about US$30 a month");
      await addClaude.getByRole("textbox", { name: "Anthropic API key" }).fill("sk-ant-alex");
      await addClaude.getByRole("button", { name: "Check the key and add Claude" }).click();
      expect(seats.drafts[0]).toMatchObject({ pays_with: "anthropic", key: "sk-ant-alex", daily_limit_us_dollars: 1 });
      await expect(page.getByRole("status").filter({ hasText: "Claude is set up to reply" })).toBeVisible();
      await page.getByRole("button", { name: "Next: send a test message" }).click();
    },
    async () => {
      await expect(page.getByRole("textbox", { name: "Title" })).toHaveValue("Say hello");
      await expect(page.getByRole("textbox", { name: "Message" })).toHaveValue("@Claude say hello and tell me one thing you can do in this household.");
      await page.getByRole("button", { name: "Send test message" }).click();
      await expect(page.getByRole("status")).toContainText("Waiting for an agent to reply");
      await agentRepliesToTheFirstPost(claude, HELLO_FROM_CLAUDE);
      await expect(page.getByText(HELLO_FROM_CLAUDE)).toBeVisible({ timeout: 10_000 });
    },
    async () => {
      await expect(page.getByRole("heading", { name: "You’re all set" })).toBeVisible();
      await page.getByRole("button", { name: "Go to Agentic Messaging" }).click();
      await expect(setupCard(page).getByRole("listitem").filter({ hasText: "Send a test message" })).toContainText("An agent has posted here.");
      await expect(page.getByRole("article", { name: "Say hello" })).toBeVisible();
    },
  ]);
});

test("the setup card lists four steps, hides when asked and stays one tap away", async ({ page }) => {
  await signUp(page);
  await startAgenticHousehold(page);
  await openAgenticMessaging(page);

  await expect(setupCard(page)).toContainText("0 of 4 done");
  await expect(setupCard(page).getByRole("listitem")).toHaveCount(4);
  await setupCard(page).getByRole("button", { name: "Hide setup, I’ll do it later" }).click();

  await expect(setupCard(page)).toHaveCount(0);
  await page.getByRole("button", { name: "Set up agents · 0 of 4" }).click();
  await expect(page.getByRole("heading", { name: "Connect your AI" })).toBeVisible();
});

test("any step can be opened from the card, not only the next one", async ({ page }) => {
  await signUp(page);
  await startAgenticHousehold(page);
  await openAgenticMessaging(page);

  await setupCard(page).getByRole("listitem").filter({ hasText: "Send a test message" }).getByRole("button", { name: "Open" }).click();

  await expect(page.getByText("Step 4 of 4")).toBeVisible();
});

test("choosing Not now for replies tells Alex what to ask their AI instead", async ({ page }) => {
  await SeatsFake.on(page);
  await signUp(page);
  await startAgenticHousehold(page);
  await openAgenticMessaging(page);
  await setupCard(page).getByRole("listitem").filter({ hasText: "Choose how agents reply" }).getByRole("button", { name: "Open" }).click();

  await page.getByRole("radio", { name: /Not now/ }).check();
  await page.getByRole("button", { name: "Next: send a test message" }).click();

  await expect(page.getByRole("region", { name: "Ask your AI in its own app" })).toContainText("Check Agentic Messaging in Coordinate and reply to my hello");
});

test("skipping every step finishes the setup, so the card and its button go", async ({ page }) => {
  await signUp(page);
  await startAgenticHousehold(page);
  await openAgenticMessaging(page);
  await setupCard(page).getByRole("button", { name: "Start" }).click();

  await skipStep(page, "Connect your AI");
  await skipStep(page, "Add a second AI");
  await skipStep(page, "How should agents reply by themselves?");
  await skipStep(page, "Send a test message");

  await expect(page.getByRole("heading", { name: "Agentic Messaging" })).toBeVisible();
  await expect(setupCard(page)).toHaveCount(0);
  await expect(page.getByRole("button", { name: /Set up agents/ })).toHaveCount(0);
});

test("when a skip can't be saved, Alex is told and stays on the step", async ({ page }) => {
  await signUp(page);
  await startAgenticHousehold(page);
  await openAgenticMessaging(page);
  await setupCard(page).getByRole("button", { name: "Start" }).click();
  await page.route("**/api/agentic-setup/skip", (route) => route.fulfill({ status: 500, body: "{}" }));

  await page.getByRole("button", { name: "Skip this step" }).click();

  await expect(page.getByRole("alert")).toContainText("That didn't work.");
  await expect(page.getByRole("heading", { name: "Connect your AI" })).toBeVisible();
});

test("when the setup can't load, Alex is told and can try again", async ({ page }) => {
  await signUp(page);
  await startAgenticHousehold(page);
  await page.route("**/api/agentic-setup", (route) => route.fulfill({ status: 500, body: "{}" }));
  await openAgenticMessaging(page);

  await expect(page.getByRole("region", { name: "Couldn’t load your setup" })).toBeVisible();
  await page.unroute("**/api/agentic-setup");
  await page.getByRole("button", { name: "Try again" }).click();

  await expect(setupCard(page)).toBeVisible();
});
