import { replyEmailProblem } from "../../src/feedback/replyEmail";
import { savedStatusFor, sharingLabel, sharingAction, deleteLabel } from "../../src/feedback/sharingWording";
import { inboxQuery, tagsFromText, triageStatusLabel, spreadsheetButtonLabel } from "../../src/teamFeedback/teamFeedbackWording";

describe("how sharing with the Coordinate team reads", () => {
  it("says where each piece of feedback went", () => {
    expect(["only_here", "sent_to_team", "could_not_reach_team"].map((state) => sharingLabel(state as never))).toEqual([
      "Only in this home",
      "Sent to the team",
      "Couldn’t reach the team",
    ]);
  });

  it("offers to send kept feedback, to try again after a miss, and nothing once it is sent", () => {
    expect(["only_here", "could_not_reach_team", "sent_to_team"].map((state) => sharingAction(state as never))).toEqual([
      "Send to the team",
      "Try again",
      null,
    ]);
  });

  it("thanks you differently for feedback kept here, sent, and not sent yet", () => {
    expect(["only_here", "sent_to_team", "could_not_reach_team"].map((state) => savedStatusFor(state as never))).toEqual([
      "Thanks, your feedback is saved.",
      "Thanks, saved here and sent to the Coordinate team.",
      "Saved here. We couldn’t reach the Coordinate team, so it’s marked Try again below.",
    ]);
  });

  it("names the feedback on its delete button, and warns when the team's copy goes too", () => {
    expect([deleteLabel("Dark mode", "only_here"), deleteLabel("Dark mode", "sent_to_team")]).toEqual([
      "Delete “Dark mode”",
      "Delete “Dark mode” here and from the team",
    ]);
  });

  it("shortens long feedback in its delete button", () => {
    expect(deleteLabel("Could the fridge page sort everything by use-by date please", "only_here")).toBe("Delete “Could the fridge page sort everything…”");
  });
});

describe("how the team inbox reads", () => {
  it("names each status in plain words", () => {
    expect(["new", "looking", "planned", "done", "not_doing"].map((status) => triageStatusLabel(status as never))).toEqual([
      "New",
      "Looking at it",
      "Planned",
      "Done",
      "Not doing",
    ]);
  });

  it("splits typed tags on commas and drops blanks", () => {
    expect(tagsFromText(" fridge, sorting ,, ")).toEqual(["fridge", "sorting"]);
  });

  it("only puts chosen filters in the address", () => {
    expect([inboxQuery({ search: "", kind: null, status: "open", tag: "", board: null }), inboxQuery({ search: "dark mode", kind: "idea", status: "done", tag: "look", board: null })]).toEqual([
      "?status=open",
      "?status=done&search=dark+mode&kind=idea&tag=look",
    ]);
  });

  it("says how many rows the spreadsheet will hold", () => {
    expect([spreadsheetButtonLabel(1), spreadsheetButtonLabel(3)]).toEqual([
      "Download this 1 as a spreadsheet (CSV)",
      "Download these 3 as a spreadsheet (CSV)",
    ]);
  });
});

describe("checking a reply email before it is sent", () => {
  it.each([
    ["", null],
    ["  ", null],
    ["alex@example.com", null],
    ["tim@", "That email doesn’t look right. Fix it, or leave the box empty."],
    ["no-at-sign.com", "That email doesn’t look right. Fix it, or leave the box empty."],
    ["two@@example.com", "That email doesn’t look right. Fix it, or leave the box empty."],
  ])("%j gives %j", (typed, problem) => {
    expect(replyEmailProblem(typed)).toBe(problem);
  });
});
