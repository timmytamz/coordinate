import { phoneKindOf, tourStepsFor } from "../../src/onboarding/tourSteps";
import { finishTour, hideTourCard, isTourOffered } from "../../src/onboarding/tourMemory";

describe("the beginner tour's steps", () => {
  it("has five steps for someone who can invite people", () => {
    expect(tourStepsFor({ canInvite: true })).toEqual(["welcome", "phone", "invite", "your-ai", "photos"]);
  });

  it("leaves out inviting for someone who joined another person's home", () => {
    expect(tourStepsFor({ canInvite: false })).toEqual(["welcome", "phone", "your-ai", "photos"]);
  });
});

describe("knowing which phone steps to show first", () => {
  it("shows iPhone steps on an iPhone", () => {
    expect(phoneKindOf({ userAgent: "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)", maxTouchPoints: 5 })).toBe("iphone");
  });

  it("shows iPhone steps on an iPad, which says it is a Mac", () => {
    expect(phoneKindOf({ userAgent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)", maxTouchPoints: 5 })).toBe("iphone");
  });

  it("shows Android steps on an Android phone", () => {
    expect(phoneKindOf({ userAgent: "Mozilla/5.0 (Linux; Android 15; Pixel 9)", maxTouchPoints: 5 })).toBe("android");
  });

  it("treats a desktop browser as a computer", () => {
    expect(phoneKindOf({ userAgent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64)", maxTouchPoints: 0 })).toBe("computer");
  });
});

describe("offering the tour on Today", () => {
  beforeEach(() => localStorage.clear());

  it("offers the tour to someone who hasn't taken it", () => {
    expect(isTourOffered()).toBe(true);
  });

  it("stops offering it once the tour is finished", () => {
    finishTour();

    expect(isTourOffered()).toBe(false);
  });

  it("stops offering it once the person taps Not now", () => {
    hideTourCard();

    expect(isTourOffered()).toBe(false);
  });
});
