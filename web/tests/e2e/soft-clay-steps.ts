import type { Page } from "@playwright/test";

export const CLAY_GROUND = "rgb(244, 239, 231)";

export function pageGroundColour(page: Page): Promise<string> {
  return page.evaluate(() => getComputedStyle(document.body).backgroundColor);
}

export function boxesDrawnWithAThinOutline(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const isSeeThrough = (colour: string) => colour === "transparent" || /rgba\(.*,\s*0\)$/.test(colour);
    const isTyping = (element: Element) => element.matches("input, textarea, select");
    return [...document.querySelectorAll<HTMLElement>("main *, nav *")]
      .filter((element) => element.getBoundingClientRect().width > 0 && !isTyping(element))
      .filter((element) => {
        const look = getComputedStyle(element);
        const sides = ["Top", "Right", "Bottom", "Left"] as const;
        const outlinedAllRound = sides.every((side) =>
          look.getPropertyValue(`border-${side.toLowerCase()}-style`) === "solid"
          && parseFloat(look.getPropertyValue(`border-${side.toLowerCase()}-width`)) > 0
          && !isSeeThrough(look.getPropertyValue(`border-${side.toLowerCase()}-color`)));
        return outlinedAllRound && parseFloat(look.borderTopLeftRadius) > 0;
      })
      .map((element) => `${element.className || element.tagName.toLowerCase()} "${(element.textContent ?? "").trim().slice(0, 30)}"`);
  });
}

export function raisedBoxesWithoutAShadow(page: Page): Promise<string[]> {
  return page.evaluate(() =>
    [...document.querySelectorAll<HTMLElement>("main :is(.tile, .panel, .card, .row, .button, .form, .table-box, .week, .day-card)")]
      .filter((box) => box.getBoundingClientRect().width > 0 && getComputedStyle(box).boxShadow === "none")
      .map((box) => `${box.className} "${(box.textContent ?? "").trim().slice(0, 30)}"`),
  );
}

export function typingBoxesNotPressedIn(page: Page): Promise<string[]> {
  return page.evaluate(() =>
    [...document.querySelectorAll<HTMLElement>("main :is(input.input, textarea, select)")]
      .filter((field) => field.getBoundingClientRect().width > 0 && !getComputedStyle(field).boxShadow.includes("inset"))
      .map((field) => field.getAttribute("aria-label") ?? field.id ?? field.className),
  );
}
