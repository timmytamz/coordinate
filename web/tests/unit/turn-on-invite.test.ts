import { invitesToTurnOn } from "../../src/notifications/inviteToTurnOn";
import type { TurnOnInviteFacts } from "../../src/notifications/inviteToTurnOn.types";

function facts(overrides: Partial<TurnOnInviteFacts> = {}): TurnOnInviteFacts {
  return { deviceState: "off", wasDismissed: false, alreadyGetsBannersSomewhere: false, ...overrides };
}

describe("when Today invites you to turn on notifications", () => {
  it("invites you when this device is off and you have no notifications anywhere", () => {
    expect(invitesToTurnOn(facts())).toBe(true);
  });

  it("keeps the invite up while your device is asking you to allow", () => {
    expect(invitesToTurnOn(facts({ deviceState: "asking" }))).toBe(true);
  });

  it("stays hidden once notifications are on for this device", () => {
    expect(invitesToTurnOn(facts({ deviceState: "on" }))).toBe(false);
  });

  it("stays hidden while this device is still being checked", () => {
    expect(invitesToTurnOn(facts({ deviceState: "checking" }))).toBe(false);
  });

  it("stays hidden after you chose Not now", () => {
    expect(invitesToTurnOn(facts({ wasDismissed: true }))).toBe(false);
  });

  it("stays hidden when you already get notifications on your phone or another computer", () => {
    expect(invitesToTurnOn(facts({ alreadyGetsBannersSomewhere: true }))).toBe(false);
  });
});
