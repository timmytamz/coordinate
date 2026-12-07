import type { ProductVersion } from "../../src/api/releases.types";
import { hasNewBuild, shouldSayUpToDate } from "../../src/releases/updateWatch";
import { isDevelopmentCopy, releaseDay, versionLine } from "../../src/releases/whatsNewWording";

const coordinate: ProductVersion = { product: "Coordinate", version: "v1.7.0" };
const plus: ProductVersion = { product: "Plus", version: "v0.1.0" };
const developmentCopy: ProductVersion = { product: "Coordinate", version: "development" };

describe("saying which version this home runs", () => {
  it("names Coordinate's version", () => {
    expect(versionLine([coordinate])).toBe("Coordinate v1.7.0");
  });

  it("names both versions on a home with an add-on", () => {
    expect(versionLine([coordinate, plus])).toBe("Coordinate v1.7.0 · Plus v0.1.0");
  });

  it("says plainly when a copy has no version info", () => {
    expect(versionLine([developmentCopy])).toBe("No version info in this copy");
  });

  it("knows a copy with no version info when it sees one", () => {
    expect([isDevelopmentCopy([developmentCopy]), isDevelopmentCopy([coordinate])]).toEqual([true, false]);
  });

  it("gives the day a version came out in words", () => {
    expect(releaseDay("2026-12-06T02:00:00Z")).toBe("6 Dec 2026");
  });

  it("leaves the day out when a version has none", () => {
    expect(releaseDay(null)).toBe("");
  });
});

describe("noticing a new version while the page is open", () => {
  it.each([
    ["the server now runs a different version", "Coordinate v1.6.0", "Coordinate v1.7.0", true],
    ["nothing changed", "Coordinate v1.7.0", "Coordinate v1.7.0", false],
    ["the page hasn't heard its first version yet", null, "Coordinate v1.7.0", false],
    ["the server couldn't be reached", "Coordinate v1.7.0", null, false],
  ])("updates when %s: %s", (_case, startedWith, latest, expected) => {
    expect(hasNewBuild(startedWith, latest)).toBe(expected);
  });
});

describe("saying you're on the latest version after the page reloads", () => {
  it.each([
    ["once, when this browser last saw an older version", "Coordinate v1.6.0", "Coordinate v1.7.0", true],
    ["not again once you've seen it", "Coordinate v1.7.0", "Coordinate v1.7.0", false],
    ["not on the very first visit, when there's nothing to compare", null, "Coordinate v1.7.0", false],
  ])("shows %s", (_case, lastSeen, current, expected) => {
    expect(shouldSayUpToDate(lastSeen, current)).toBe(expected);
  });
});
