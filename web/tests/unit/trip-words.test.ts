import { countdownWords, dollars, centsFromTyped, packedWords, planTime, tripDates } from "../../src/trips/tripWords";

describe("money on a trip", () => {
  it("shows cents as dollars with the thousands marked", () => {
    expect(dollars(162_000)).toBe("$1,620.00");
  });

  it("shows a single cent", () => {
    expect(dollars(1)).toBe("$0.01");
  });

  it("turns a typed amount into cents, ignoring the dollar sign and commas", () => {
    expect(centsFromTyped("$1,200.50")).toBe(120_050);
  });

  it("refuses an amount that isn't a number", () => {
    expect(centsFromTyped("lots")).toBeNull();
  });
});

describe("the countdown on a trip", () => {
  it.each([
    [40, "in 40 days"],
    [1, "tomorrow"],
    [0, "today"],
  ])("%i days to go reads %s", (daysToGo, words) => {
    expect(countdownWords(daysToGo, false)).toBe(words);
  });

  it("says a trip that has started is on now", () => {
    expect(countdownWords(-1, false)).toBe("on now");
  });

  it("says a trip that has ended has been and gone", () => {
    expect(countdownWords(-30, true)).toBe("been and gone");
  });
});

describe("the dates of a trip", () => {
  it("shows a long weekend from the first day to the last", () => {
    expect(tripDates("2027-01-15", "2027-01-18")).toBe("Fri 15 – Mon 18 Jan");
  });

  it("shows a one-day event as just its day", () => {
    expect(tripDates("2027-02-13", null)).toBe("Sat 13 Feb");
  });
});

describe("times and packing", () => {
  it("shows a 24-hour plan time the Australian way", () => {
    expect(planTime("19:00")).toBe("7:00 pm");
  });

  it("shows a morning time", () => {
    expect(planTime("06:00")).toBe("6:00 am");
  });

  it("counts what's packed", () => {
    expect(packedWords(5, 9)).toBe("5 of 9 packed");
  });
});
