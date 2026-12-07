import { expect, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import { addSheet, openAdd, openShoppingList, pickKind } from "./quick-add-steps";

test("shopping, inventory and saved food always say how many", async ({ page }) => {
  await setUpHome(page);
  const howMany = addSheet(page).getByRole("group", { name: "How many" });
  const eggs = page.getByRole("dialog", { name: "Eggs" });

  await walkFlow(page, "say-how-many", [
    async () => {
      await openAdd(page);
      await pickKind(page, "Shopping");
      await expect(howMany.getByLabel("Amount")).toHaveValue("1");
      await expect(howMany.getByRole("button", { name: "One less" })).toBeDisabled();
      await addSheet(page).getByLabel("What to buy").fill("Milk");
      await howMany.getByRole("button", { name: "One more" }).click();
      await addSheet(page).getByLabel("Unit (optional)").fill("L");
      await addSheet(page).getByRole("button", { name: "Add", exact: true }).click();
      await expect(addSheet(page).getByRole("status")).toContainText("Milk is on the shopping list.");
      await expect(howMany.getByLabel("Amount")).toHaveValue("1");
    },
    async () => {
      await addSheet(page).getByRole("button", { name: "Close" }).click();
      await openShoppingList(page);
      await expect(page.getByRole("list", { name: "Everyday" }).getByLabel("2 L to buy")).toBeVisible();
    },
    async () => {
      await openAdd(page);
      await pickKind(page, "Shopping");
      await addSheet(page).getByLabel("What to buy").fill("Bread");
      await howMany.getByLabel("Amount").fill("0");
      await addSheet(page).getByRole("button", { name: "Add", exact: true }).click();
      await expect(addSheet(page).getByRole("alert")).toContainText("Type an amount above 0");
      await expect(addSheet(page).getByLabel("What to buy")).toHaveValue("Bread");
    },
    async () => {
      await pickKind(page, "Inventory");
      await addSheet(page).getByLabel("What", { exact: true }).fill("Eggs");
      await howMany.getByLabel("Amount").fill("6");
      await addSheet(page).getByRole("button", { name: "Add", exact: true }).click();
      await addSheet(page).getByRole("button", { name: "Close" }).click();
      await page.getByRole("link", { name: "Inventory", exact: true }).click();
      await page.getByRole("button", { name: "Eggs", exact: true }).first().click();
      await eggs.getByRole("button", { name: "Save some" }).click();
      await expect(eggs).toContainText("6 is free right now");
      await eggs.getByLabel("What for").fill("pancakes");
      await eggs.getByRole("button", { name: "Save", exact: true }).click();
      await expect(page.getByRole("alert")).toContainText("Say how much Eggs to save: 6 is free.");
    },
  ]);
});
