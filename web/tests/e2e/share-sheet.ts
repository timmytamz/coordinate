import type { Page } from "@playwright/test";

export const INVITE_LINK = /https?:\/\/\S+\/i\/[0-9a-f]{32}/;

export async function useStandInShareSheet(page: Page): Promise<void> {
  await page.addInitScript(() => {
    const shareSheet = { lastShared: "" };
    Object.defineProperty(window, "shareSheet", { value: shareSheet });
    Object.defineProperty(navigator, "share", { value: async ({ text }: { text: string }) => { shareSheet.lastShared = text; } });
  });
}

export async function lastShared(page: Page): Promise<string> {
  return page.evaluate(() => (window as unknown as { shareSheet: { lastShared: string } }).shareSheet.lastShared);
}

export async function lastSharedLink(page: Page): Promise<string> {
  return (await lastShared(page)).match(INVITE_LINK)?.[0] ?? "";
}
