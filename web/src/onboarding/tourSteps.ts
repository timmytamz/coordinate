import type { DeviceClues, PhoneKind, TourStepName } from "./tourSteps.types";

export function tourStepsFor({ canInvite }: { canInvite: boolean }): TourStepName[] {
  const steps: TourStepName[] = ["welcome", "phone", "invite", "your-ai", "photos"];
  return canInvite ? steps : steps.filter((step) => step !== "invite");
}

export function phoneKindOf({ userAgent, maxTouchPoints }: DeviceClues): PhoneKind {
  const isTouchMac = userAgent.includes("Macintosh") && maxTouchPoints > 1;
  if (/iPhone|iPad|iPod/.test(userAgent) || isTouchMac) return "iphone";
  if (/Android/.test(userAgent)) return "android";
  return "computer";
}

export function thisDevice(): PhoneKind {
  return phoneKindOf({ userAgent: navigator.userAgent, maxTouchPoints: navigator.maxTouchPoints });
}
