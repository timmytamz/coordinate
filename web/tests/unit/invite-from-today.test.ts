import { invitePromptOnToday } from "../../src/home/invitePromptOnToday";
import { hideInviteCard, isInviteCardHidden } from "../../src/home/inviteCardMemory";

describe("how Today offers to invite people", () => {
  it("shows the invite card first to an owner who lives alone", () => {
    expect(invitePromptOnToday({ isOwner: true, peopleCount: 1, isCardHidden: false })).toBe("card");
  });

  it("shows just the Invite someone button once the owner has said Not now", () => {
    expect(invitePromptOnToday({ isOwner: true, peopleCount: 1, isCardHidden: true })).toBe("button");
  });

  it("shows just the Invite someone button once other people have joined", () => {
    expect(invitePromptOnToday({ isOwner: true, peopleCount: 2, isCardHidden: false })).toBe("button");
  });

  it("offers nothing to someone who isn't an owner, because only owners can make invite links", () => {
    expect(invitePromptOnToday({ isOwner: false, peopleCount: 2, isCardHidden: false })).toBe("nothing");
  });
});

describe("remembering Not now on the invite card", () => {
  beforeEach(() => localStorage.clear());

  it("shows the card in a home where Not now was never tapped", () => {
    expect(isInviteCardHidden("home-1")).toBe(false);
  });

  it("keeps the card hidden in that home after Not now", () => {
    hideInviteCard("home-1");

    expect(isInviteCardHidden("home-1")).toBe(true);
  });

  it("still shows the card in a different home", () => {
    hideInviteCard("home-1");

    expect(isInviteCardHidden("home-2")).toBe(false);
  });
});
