import type { Page } from "@playwright/test";
import { connectAgent, setUpHome } from "./household-fixture";
import { daysFromNow } from "./meal-prep-steps";
import type { Screen } from "./layout-steps.types";

export const SCREENS: Screen[] = [
  { name: "small phone", width: 360, height: 760 },
  { name: "phone", width: 390, height: 844 },
  { name: "tablet", width: 744, height: 1133 },
  { name: "small laptop", width: 1024, height: 768 },
  { name: "laptop", width: 1280, height: 800 },
  { name: "wide computer screen", width: 2464, height: 1256 },
];

export const PHONE = SCREENS[1];
export const LAPTOP = SCREENS[4];

export const PLACES = [
  { name: "Today", path: "/" },
  { name: "Chores", path: "/chores" },
  { name: "Inventory", path: "/fridge" },
  { name: "Shopping", path: "/shopping" },
  { name: "People & agents", path: "/people" },
  { name: "Inbox", path: "/inbox" },
  { name: "Notifications", path: "/notifications" },
  { name: "Send feedback", path: "/feedback" },
  { name: "Privacy & security", path: "/privacy" },
  { name: "Help", path: "/help" },
];

const CHORES_ACROSS_THE_WEEK = [
  ["Bins out", -3, "19:00"], ["Groceries", -2, "17:30"], ["Water the plants", -1, "08:00"], ["Clean the bathroom", 0, "18:00"],
  ["Cook for the week", 1, "17:00"], ["Vacuum the lounge", 2, "10:00"], ["Mop the kitchen", 3, "09:30"],
] as const;

export async function setUpABusyHome(page: Page, address: string): Promise<string> {
  const joinCode = await setUpHome(page);
  const useTool = await connectAgent(page, address, "Claude");
  for (const [title, dayFromToday, time] of CHORES_ACROSS_THE_WEEK) {
    await useTool("add_chore", { title, assignee: "Alex", cadence: "weekly", minutes: 20, starts_at: `${daysFromNow(dayFromToday)}T${time}:00` });
  }
  await useTool("add_items", { items: [
    { name: "Greek yoghurt", place: "fridge", quantity: 1, unit: "tub" }, { name: "Dumplings", place: "freezer", quantity: 2, unit: "bags" },
    { name: "Rice", place: "pantry", quantity: 2, unit: "kg" }, { name: "Dish tablets", place: "house", quantity: 4 },
  ] });
  await useTool("post_conversation_note", { transcript: "I'll do bins this week if you take the bathroom, and we need oat milk.", summary: "Swapped bins and bathroom." });
  await useTool("add_to_shopping_list", { name: "Oat milk" });
  return joinCode;
}

export async function openOnScreen(page: Page, path: string, screen: Screen): Promise<void> {
  await page.setViewportSize({ width: screen.width, height: screen.height });
  await page.goto(path);
  await page.getByRole("main").getByRole("heading", { level: 1 }).waitFor();
  await page.waitForLoadState("networkidle");
}

export function thingsCutOffOrOffScreen(page: Page): Promise<string[]> {
  return page.getByRole("main").evaluate((main) => {
    const screenWidth = document.documentElement.clientWidth;
    const problems: string[] = [];
    if (document.documentElement.scrollWidth > screenWidth) problems.push("the whole page scrolls sideways");
    const scrollBoxes = [main, ...main.querySelectorAll<HTMLElement>("*")].filter((box) => ["auto", "scroll", "hidden", "clip"].includes(getComputedStyle(box).overflowX));
    for (const box of scrollBoxes) {
      if (box.scrollWidth > box.clientWidth + 1) problems.push(`"${(box.textContent ?? "").trim().slice(0, 40)}" is cut off at the side`);
    }
    for (const element of main.querySelectorAll<HTMLElement>("*")) {
      const edges = element.getBoundingClientRect();
      if (edges.width > 0 && !element.closest(".visually-hidden") && (edges.right > screenWidth + 1 || edges.left < -1)) problems.push(`"${(element.textContent ?? "").trim().slice(0, 40)}" sticks out of the screen`);
    }
    return [...new Set(problems)];
  });
}

export function buttonsWithWordsOutOfPlace(page: Page): Promise<string[]> {
  return page.getByRole("main").evaluate((main) => {
    const problems: string[] = [];
    const bodyFont = getComputedStyle(document.body).fontFamily;
    const LINE_TOLERANCE = 4;
    for (const button of main.querySelectorAll<HTMLElement>(".button")) {
      const words = (button.textContent ?? "").trim();
      if (!words || button.getBoundingClientRect().width === 0) continue;
      const wordsArea = document.createRange();
      const textWalker = document.createTreeWalker(button, NodeFilter.SHOW_TEXT);
      const lines: DOMRect[] = [];
      for (let text = textWalker.nextNode(); text; text = textWalker.nextNode()) {
        const textArea = document.createRange();
        textArea.selectNodeContents(text);
        lines.push(...[...textArea.getClientRects()].filter((line) => line.width > 0));
      }
      wordsArea.selectNodeContents(button);
      const lineTops = lines.map((line) => line.top).sort((above, below) => above - below);
      const lineCount = lineTops.filter((top, index) => index === 0 || top - lineTops[index - 1] > LINE_TOLERANCE).length;
      const wordsBox = wordsArea.getBoundingClientRect();
      const buttonBox = button.getBoundingClientRect();
      if (lineCount > 1) problems.push(`"${words}" wraps onto ${lineCount} lines`);
      if (Math.abs(wordsBox.top + wordsBox.height / 2 - (buttonBox.top + buttonBox.height / 2)) > 3) problems.push(`"${words}" is not in the middle of its button`);
      if (getComputedStyle(button).fontFamily !== bodyFont) problems.push(`"${words}" uses a different font`);
    }
    return problems;
  });
}

export function notesWithoutABox(page: Page): Promise<string[]> {
  return page.getByRole("main").evaluate((main) =>
    [...main.querySelectorAll<HTMLElement>(".note")]
      .filter((note) => getComputedStyle(note).backgroundColor === "rgba(0, 0, 0, 0)" && getComputedStyle(note).borderTopStyle === "none")
      .map((note) => (note.textContent ?? "").trim().slice(0, 40)),
  );
}

export function gapsBetweenParts(page: Page, sectionName: string): Promise<number[]> {
  return page.getByRole("region", { name: sectionName }).evaluate((section) => {
    const parts = [...section.children].map((part) => part.getBoundingClientRect());
    return parts.slice(1).map((part, index) => Math.round(part.top - parts[index].bottom));
  });
}

export function rowEndsDroppedBelowTheirText(page: Page, panelName: string): Promise<string[]> {
  return page.getByRole("region", { name: panelName }).evaluate((panel) =>
    [...panel.querySelectorAll<HTMLElement>(".row")]
      .filter((row) => {
        const [text, end] = [...row.children].map((part) => part.getBoundingClientRect());
        return end.top >= text.bottom;
      })
      .map((row) => (row.textContent ?? "").trim().slice(0, 40)),
  );
}

export function innerSpacingOfBoxes(page: Page, boxClass: string): Promise<string[]> {
  return page.getByRole("main").evaluate((main, wantedClass) =>
    [...main.querySelectorAll<HTMLElement>(`.${wantedClass}`)].map((box) => getComputedStyle(box).paddingLeft),
  boxClass);
}

export async function differentTabWidths(page: Page, groupName: string): Promise<number> {
  const widths = await page.getByRole("tablist", { name: groupName }).getByRole("tab").evaluateAll((tabs) => tabs.map((tab) => Math.round(tab.getBoundingClientRect().width)));
  return new Set(widths).size;
}

export function headerPictureDroppedBelowTitle(page: Page): Promise<boolean> {
  return page.locator(".page-header").first().evaluate((header) => {
    const picture = header.querySelector(":scope > svg");
    const title = header.querySelector("h1");
    if (!picture || !title || picture.getBoundingClientRect().height === 0) return false;
    return picture.getBoundingClientRect().top >= title.getBoundingClientRect().bottom;
  });
}

export function wordsBrokenOrSpillingIn(page: Page, overlaySelector: string): Promise<string[]> {
  return page.locator(overlaySelector).first().evaluate((overlay) => {
    const problems: string[] = [];
    const edges = overlay.getBoundingClientRect();
    const walker = document.createTreeWalker(overlay, NodeFilter.SHOW_TEXT);
    for (let text = walker.nextNode(); text; text = walker.nextNode()) {
      const words = (text.textContent ?? "").trim();
      const holder = text.parentElement;
      if (!words || !holder?.closest("button, a, [role=menuitem], .sheet-link")) continue;
      const area = document.createRange();
      area.selectNodeContents(text);
      const lineTops = new Set([...area.getClientRects()].filter((line) => line.width > 0).map((line) => Math.round(line.top)));
      if (lineTops.size > 1) problems.push(`"${words}" breaks onto ${lineTops.size} lines`);
      const box = area.getBoundingClientRect();
      if (box.width > 0 && (box.right > edges.right + 1 || box.left < edges.left - 1)) problems.push(`"${words}" spills out of the menu`);
    }
    return [...new Set(problems)];
  });
}
