import { boardPlaceLabel, ideasOfKind, ideasBoardQuery, sharedMonthLabel, voteButtonLabel, votedOnce, votesLabel } from "../../src/ideasBoard/ideasBoardWording";
import { inboxQuery, EMPTY_FILTER } from "../../src/teamFeedback/teamFeedbackWording";
import type { BoardIdea } from "../../src/ideasBoard/ideasBoard.types";

function idea(overrides: Partial<BoardIdea> = {}): BoardIdea {
  return { id: "idea-1", kind: "idea", message: "Dark mode for late-night checks", status: "new", votes: 3, has_my_vote: false, shared_month: "2026-12", ...overrides };
}

describe("how the ideas board reads", () => {
  it("counts votes in plain words", () => {
    expect([0, 1, 42].map(votesLabel)).toEqual(["0 votes", "1 vote", "42 votes"]);
  });

  it("names the idea and the count on the vote button, and offers to take a vote back", () => {
    expect([voteButtonLabel(idea()), voteButtonLabel(idea({ has_my_vote: true, votes: 4 }))]).toEqual([
      "Vote for “Dark mode for late-night checks”, 3 votes",
      "Remove your vote for “Dark mode for late-night checks”, 4 votes",
    ]);
  });

  it("shows only the month an idea was shared", () => {
    expect(sharedMonthLabel("2026-12")).toBe("Shared Dec 2026");
  });

  it("asks the team for the chosen order", () => {
    expect(["votes", "newest", "finished"].map((sort) => ideasBoardQuery(sort as never))).toEqual(["?sort=votes", "?sort=newest", "?sort=finished"]);
  });

  it("keeps only the chosen kind, or everything when no kind is chosen", () => {
    const ideas = [idea({ id: "a" }), idea({ id: "b", kind: "broken" })];
    expect([ideasOfKind(ideas, null).length, ideasOfKind(ideas, "broken").map((kept) => kept.id)]).toEqual([2, ["b"]]);
  });

  it("adds your vote at once, and takes it away again on a second press", () => {
    expect([votedOnce(idea()), votedOnce(idea({ has_my_vote: true, votes: 4 }))]).toEqual([
      { votes: 4, has_my_vote: true },
      { votes: 3, has_my_vote: false },
    ]);
  });

  it("tells Tim whether feedback is waiting for the board or already on it", () => {
    expect([
      boardPlaceLabel({ wants_board: false, on_board: false, votes: 0 }),
      boardPlaceLabel({ wants_board: true, on_board: false, votes: 0 }),
      boardPlaceLabel({ wants_board: true, on_board: true, votes: 42 }),
    ]).toEqual([null, "Asks to be on the board", "On the board · 42 votes"]);
  });

  it("lets Tim list only feedback waiting for the board", () => {
    expect(inboxQuery({ ...EMPTY_FILTER, board: "waiting" })).toBe("?status=open&board=waiting");
  });
});

describe("taking your own feedback off the board", () => {
  it("names the feedback on the button", async () => {
    const { takeOffBoardLabel } = await import("../../src/feedback/sharingWording");
    expect(takeOffBoardLabel("Dark mode for late-night checks please")).toBe("Take “Dark mode for late-night checks please” off the ideas board");
  });
});
