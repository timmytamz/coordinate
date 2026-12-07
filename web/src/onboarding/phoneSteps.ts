import type { PhoneKind } from "./tourSteps.types";

export const PHONE_STEPS: Record<Exclude<PhoneKind, "computer">, string[]> = {
  iphone: [
    "Open this page in Safari.",
    "Tap Share: the square with an arrow, at the bottom.",
    "Tap Add to Home Screen, then Add. Open it from there next time. It remembers you.",
  ],
  android: [
    "Open this page in Chrome.",
    "Tap the ⋮ menu at the top.",
    "Tap Add to Home screen, then Add. Open it from there next time. It remembers you.",
  ],
};

export const PHONE_CHOICES = [
  { value: "iphone", label: "iPhone" },
  { value: "android", label: "Android" },
];
