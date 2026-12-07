import { connectAgent, expect, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import { confirmSheet, openInventory, openItem, toast, undoFromToast } from "./clearing-steps";

test("clearing the fridge asks first, empties it, and Undo brings it all back", async ({ page, household }) => {
  await setUpHome(page);
  const useTool = await connectAgent(page, household.address, "Claude");
  await useTool("add_items", { items: [{ name: "Milk", place: "fridge" }, { name: "Eggs", place: "fridge" }, { name: "Peas", place: "freezer" }] });

  await walkFlow(page, "clear-a-place", [
    async () => {
      await openInventory(page);
      await expect(page.getByRole("table")).toContainText("Milk");
    },
    async () => {
      await page.getByRole("button", { name: "Clear fridge…" }).click();
      await expect(confirmSheet(page, "Clear the fridge?")).toContainText("This takes all 2 things out of the fridge.");
    },
    async () => {
      await confirmSheet(page, "Clear the fridge?").getByRole("button", { name: "Clear 2 things" }).click();
    },
    async () => {
      await expect(toast(page)).toContainText("Cleared 2 things from the fridge.");
      await expect(page.getByText("Nothing in the fridge yet.")).toBeVisible();
      await expect(page.getByRole("tab", { name: "Freezer · 1" })).toBeVisible();
    },
    async () => {
      await undoFromToast(page);
      await expect(page.getByRole("table")).toContainText("Eggs");
    },
  ]);
});

test("keeping the fridge leaves everything where it was", async ({ page, household }) => {
  await setUpHome(page);
  const useTool = await connectAgent(page, household.address, "Claude");
  await useTool("add_item", { name: "Milk", place: "fridge" });
  await openInventory(page);

  await page.getByRole("button", { name: "Clear fridge…" }).click();
  await confirmSheet(page, "Clear the fridge?").getByRole("button", { name: "Keep them" }).click();

  await expect(page.getByRole("table")).toContainText("Milk");
});

test("an item can be moved to the freezer, then removed with Undo", async ({ page, household }) => {
  await setUpHome(page);
  const useTool = await connectAgent(page, household.address, "Claude");
  await useTool("add_item", { name: "Milk", place: "fridge", unit: "L" });
  await openInventory(page);

  await walkFlow(page, "edit-or-remove-an-item", [
    async () => {
      await openItem(page, "Milk");
    },
    async () => {
      await page.getByRole("dialog", { name: "Milk" }).getByRole("button", { name: "Edit" }).click();
      const form = page.getByRole("form", { name: "Edit Milk" });
      await form.getByRole("group", { name: "Where it lives" }).getByRole("button", { name: "Freezer" }).click();
      await form.getByRole("button", { name: "Save" }).click();
      await page.getByRole("dialog", { name: "Milk" }).getByRole("button", { name: "Close" }).click();
      await page.getByRole("tab", { name: "Freezer · 1" }).click();
      await expect(page.getByRole("table")).toContainText("Milk");
    },
    async () => {
      await openItem(page, "Milk");
      await page.getByRole("button", { name: "Remove Milk" }).click();
      await expect(toast(page)).toContainText("Removed Milk from the freezer.");
      await undoFromToast(page);
      await expect(page.getByRole("table")).toContainText("Milk");
    },
  ]);
});

test("an item can't be renamed to nothing", async ({ page, household }) => {
  await setUpHome(page);
  const useTool = await connectAgent(page, household.address, "Claude");
  await useTool("add_item", { name: "Milk", place: "fridge" });
  await openInventory(page);
  await openItem(page, "Milk");

  await page.getByRole("dialog", { name: "Milk" }).getByRole("button", { name: "Edit" }).click();
  await page.getByLabel("Name").fill("   ");
  await page.getByRole("form", { name: "Edit Milk" }).getByRole("button", { name: "Save" }).click();

  await expect(page.getByRole("form", { name: "Edit Milk" })).toContainText("Give the item a name");
});
