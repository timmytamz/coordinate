import { expect, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import { aiSays, TalkFake } from "./talk-fixture";

const BINS_DONE = aiSays("Done. Sam has the bins on Tuesday, and oat milk is on the list.", {
  changes: [
    { activity_id: "activity-bins", summary: "Added chore Bins for Sam" },
    { activity_id: "activity-milk", summary: "Added Oat milk to shopping" },
  ],
});
const ASKS_FIRST = aiSays("I found 14 things past their date. Remove them all?", {
  waiting_change: { id: "waiting-1", question: "Remove 14 things from the inventory?" },
});

test("linking your own AI checks the key, says plainly when it's wrong, and then you can talk", async ({ page }) => {
  await setUpHome(page);
  await TalkFake.on(page);

  await walkFlow(page, "link-your-ai", [
    async () => {
      await page.goto("/talk");
      await expect(page.getByRole("heading", { name: "Talk to Coordinate with your own AI" })).toBeVisible();
      await expect(page.getByText("go to the AI you pick")).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: /Use a key from your AI/ }).click();
      await page.getByRole("radio", { name: "Claude" }).check();
      await page.getByLabel("Your key").fill("sk-ant-wrong");
      await page.getByRole("button", { name: "Check and save" }).click();
      await expect(page.getByRole("alert")).toContainText("Claude said this key isn't valid");
    },
    async () => {
      await page.getByLabel("Your key").fill("sk-ant-api03-good");
      await page.getByRole("button", { name: "Check and save" }).click();
      await expect(page.getByRole("heading", { name: "Talk" })).toBeVisible();
      await expect(page.getByRole("button", { name: "Who’s doing the bins this week?" })).toBeVisible();
    },
  ]);
});

test("your AI makes changes you can undo, asks before big ones, and keeps your chats", async ({ page }) => {
  await setUpHome(page);
  const talk = await TalkFake.on(page);
  talk.linked = { provider: "anthropic", name: "Claude", model: "claude-opus-5-5", can_speak: false, linked_at: "2026-12-06T09:00:00" };
  talk.willReply(BINS_DONE);
  talk.willReply(ASKS_FIRST);

  await walkFlow(page, "talk-to-your-ai", [
    async () => {
      await page.getByRole("link", { name: "Tell Coordinate…" }).click();
      await expect(page.getByRole("heading", { name: "Talk" })).toBeVisible();
    },
    async () => {
      await page.getByLabel("Message your AI").fill("Sam does the bins Tuesday, and add oat milk");
      await page.getByRole("button", { name: "Send" }).click();
      await expect(page.getByText("Sam has the bins on Tuesday")).toBeVisible();
      await page.getByRole("button", { name: "Undo: Added Oat milk to shopping" }).click();
      await expect(page.getByText("Undone")).toBeVisible();
    },
    async () => {
      await page.getByLabel("Message your AI").fill("Clear out everything expired");
      await page.getByRole("button", { name: "Send" }).click();
      await page.getByRole("button", { name: "Yes, do it" }).click();
      await expect(page.getByText("Removed 14 things")).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "Your chats" }).click();
      await expect(page.getByRole("link", { name: /Sam does the bins Tuesday/ })).toBeVisible();
      await expect(page.getByText("Only you can see these. Kept 30 days.")).toBeVisible();
    },
  ]);
  expect(talk.undone).toEqual(["/api/activity/activity-milk/undo"]);
});
