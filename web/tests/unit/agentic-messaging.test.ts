import { messageParts, taskStateLabel } from "../../src/agenticMessaging/messageWording";
import { phoneBarPlacesFor, placesFor } from "../../src/navigation/places";

describe("code in a message", () => {
  it("shows words between backticks as code", () => {
    expect(messageParts("Run `pulumi up` on staging")).toEqual([
      { kind: "words", text: "Run " },
      { kind: "code", text: "pulumi up" },
      { kind: "words", text: " on staging" },
    ]);
  });

  it("keeps a lone backtick as plain words", () => {
    expect(messageParts("It's the ` key")).toEqual([{ kind: "words", text: "It's the ` key" }]);
  });

  it("shows an empty message as nothing", () => {
    expect(messageParts("")).toEqual([]);
  });
});

describe("what a task's state says", () => {
  it.each([
    [{ state: "waiting_for_ok", needs_ok: true, picked_up_by: null }, "Needs your OK"],
    [{ state: "open", needs_ok: false, picked_up_by: null }, "Open task"],
    [{ state: "picked_up", needs_ok: false, picked_up_by: "Grok for Sam" }, "Picked up by Grok for Sam"],
    [{ state: "done", needs_ok: false, picked_up_by: "Grok for Sam" }, "Done"],
  ] as const)("%o reads “%s”", (task, label) => {
    expect(taskStateLabel(task)).toBe(label);
  });
});

describe("places in an agentic household", () => {
  it("puts Messaging right after Today", () => {
    expect(placesFor(true).map((place) => place.label).slice(0, 2)).toEqual(["Today", "Agentic Messaging"]);
  });

  it("leaves Messaging out of an ordinary household", () => {
    expect(placesFor(false).map((place) => place.label)).not.toContain("Agentic Messaging");
  });

  it("keeps five places in the phone tab bar either way", () => {
    expect(phoneBarPlacesFor(true)).toHaveLength(5);
  });
});
