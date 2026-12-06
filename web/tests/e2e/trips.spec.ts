import { expect, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import { addCost, addPlan, BYRON, inviteLink, openTrips, PHONE, startByron, tripTab } from "./trip-steps";

test("a home plans a trip day by day, splits the costs, packs and votes on ideas", async ({ page }) => {
  await setUpHome(page);
  await page.setViewportSize(PHONE);

  await walkFlow(page, "plan-a-trip", [
    async () => {
      await openTrips(page);
      await expect(page.getByRole("region", { name: "Going somewhere?" })).toBeVisible();
    },
    async () => startByron(page),
    async () => {
      await addPlan(page, "Fri 15", "Dinner at The Farm", "19:00");
      const friday = page.getByRole("region", { name: "Fri 15" });
      await expect(friday.getByRole("article", { name: "Dinner at The Farm" })).toContainText("7:00 pm");
      await friday.getByRole("button", { name: "Mark booked" }).click();
      await expect(friday.getByRole("button", { name: "Booked ✓" })).toBeVisible();
    },
    async () => {
      await tripTab(page, "Costs").click();
      await addCost(page, "Wategos cottage", "1200");
      await expect(page.getByRole("region", { name: "Spent together" })).toContainText("$1,200.00");
      await expect(page.getByText("Everyone’s square.")).toBeVisible();
    },
    async () => {
      await tripTab(page, "Packing").click();
      await page.getByLabel("Something to bring").fill("Esky");
      await page.getByRole("button", { name: "Add to packing" }).click();
      await page.getByRole("checkbox", { name: "Esky" }).check();
      await expect(page.getByText("1 of 1 packed")).toBeVisible();
    },
    async () => {
      await tripTab(page, "Ideas").click();
      await page.getByLabel("An idea").fill("Surf lesson at Main Beach");
      await page.getByRole("button", { name: "Add idea" }).click();
      await page.getByRole("button", { name: "Vote for Surf lesson at Main Beach" }).click();
      await expect(page.getByRole("button", { name: "Vote for Surf lesson at Main Beach" })).toHaveText("♥ 1");
    },
    async () => {
      await page.getByRole("button", { name: "Remove Surf lesson at Main Beach" }).click();
      await expect(page.getByRole("status")).toContainText("Removed “Surf lesson at Main Beach”");
      await page.getByRole("status").getByRole("button", { name: "Undo" }).click();
      await expect(page.getByRole("article", { name: "Surf lesson at Main Beach" })).toBeVisible();
    },
  ]);
});

test("a friend outside the home joins with a link, plans with their AI, and is locked out once removed", async ({ page, browser, baseURL }) => {
  await setUpHome(page);
  await page.setViewportSize(PHONE);
  await openTrips(page);
  await startByron(page);
  const friend = await (await browser.newContext({ baseURL, viewport: PHONE })).newPage();

  await walkFlow(page, "trip-guests", [
    async () => {
      const link = await inviteLink(page);
      await friend.goto(link);
    },
    async () => {
      await expect(friend.getByRole("region", { name: BYRON })).toContainText("Alex invited you to plan");
      await friend.getByLabel("Your name").fill("Priya");
      await friend.getByRole("button", { name: "Join the trip" }).click();
    },
    async () => {
      await expect(friend.getByRole("region", { name: "Plan with your own AI" }).getByLabel("AI address")).toContainText("/mcp/trip/");
      await expect(friend.getByRole("button", { name: "+ Invite" })).toHaveCount(0);
      await expect(friend.getByRole("link", { name: "Chores" })).toHaveCount(0);
    },
    async () => {
      await page.reload();
      await page.getByRole("button", { name: "+ Invite" }).click();
      await page.getByRole("dialog", { name: "Invite friends" }).getByRole("button", { name: "Remove Priya" }).click();
      await friend.reload();
      await expect(friend.getByRole("region", { name: "This invite has stopped working" })).toBeVisible();
    },
  ]);
});
