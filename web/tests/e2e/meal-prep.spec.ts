import { connectAgent, expect, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import { dayCard, dishSheet, openMealPrep, planTheWeek, STIR_FRY, stockTheKitchen, TRAYBAKE } from "./meal-prep-steps";

const PHONE = { width: 390, height: 844 };

test("an AI plans the week from what's at home, and the person sees, cooks and undoes it", async ({ page, household }) => {
  await setUpHome(page);
  await page.setViewportSize(PHONE);
  const useTool = await connectAgent(page, household.address, "Claude");
  await stockTheKitchen(useTool);
  await planTheWeek(useTool, 120);

  await walkFlow(page, "plan-meal-prep", [
    async () => {
      await openMealPrep(page);
      await expect(page.getByRole("heading", { name: "Dinners for two" })).toBeVisible();
      await expect(page.getByRole("region", { name: "Budget" })).toContainText("$18.50");
      await expect(page.getByRole("region", { name: "Budget" })).toContainText("$101.50 left");
      await expect(dayCard(page, STIR_FRY)).toContainText("7 from home · 1 to buy");
      await expect(dayCard(page, TRAYBAKE)).toContainText("2 to buy");
    },
    async () => {
      await dayCard(page, STIR_FRY).getByRole("button", { name: STIR_FRY, exact: true }).click();
      await expect(dishSheet(page, STIR_FRY)).toContainText("Serves 2");
      await expect(dishSheet(page, STIR_FRY).getByRole("list", { name: "To buy" })).toContainText("Ginger");
      await expect(dishSheet(page, STIR_FRY).getByRole("list", { name: "From home" }).getByRole("listitem")).toHaveCount(4);
      await dishSheet(page, STIR_FRY).getByRole("button", { name: "Show 3 more" }).click();
      await expect(dishSheet(page, STIR_FRY).getByRole("list", { name: "From home" }).getByRole("listitem")).toHaveCount(7);
    },
    async () => {
      await dishSheet(page, STIR_FRY).getByRole("button", { name: "Start cooking" }).click();
      const cooking = page.getByRole("dialog", { name: `Cooking ${STIR_FRY}` });
      await expect(cooking).toContainText("Step 1 of 3");
      await cooking.getByRole("button", { name: "Next step" }).click();
      await expect(cooking).toContainText("Stir-fry the chicken");
      await expect(cooking.getByRole("timer")).toHaveText("08:00");
      await cooking.getByRole("button", { name: "Start timer" }).click();
      await expect(cooking.getByRole("button", { name: "Pause timer" })).toBeVisible();
      await cooking.getByRole("button", { name: "Close" }).click();
    },
    async () => {
      await dayCard(page, STIR_FRY).getByRole("button", { name: `Cooked ${STIR_FRY}` }).click();
      await expect(page.getByRole("status")).toContainText(`${STIR_FRY} cooked`);
      await expect(dayCard(page, STIR_FRY)).toContainText("Cooked ✓");
    },
    async () => {
      await expect(page.getByRole("list", { name: "To buy for meal prep" })).toContainText("Salmon fillets");
      await expect(page.getByRole("list", { name: "To buy for meal prep" })).toContainText("about $14.00");
      await expect(page.getByRole("list", { name: "Already at home" })).toContainText("Rice");
    },
  ]);

  await page.getByRole("status").getByRole("button", { name: "Undo" }).click();
  await expect(dayCard(page, STIR_FRY).getByRole("button", { name: `Cooked ${STIR_FRY}` })).toHaveText("Cooked");
});

test("meal prep starts with what to tell your AI, and says kindly when a plan is over budget", async ({ page, household }) => {
  await setUpHome(page);
  await page.setViewportSize(PHONE);
  const useTool = await connectAgent(page, household.address, "Claude");

  await walkFlow(page, "meal-prep-first-run", [
    async () => {
      await openMealPrep(page);
      await expect(page.getByRole("heading", { name: "What do you fancy this week?" })).toBeVisible();
    },
    async () => {
      await planTheWeek(useTool, 10);
      await page.reload();
      await openMealPrep(page);
      await expect(page.getByRole("region", { name: "Budget" })).toContainText("About $8.50 over");
    },
  ]);
});
