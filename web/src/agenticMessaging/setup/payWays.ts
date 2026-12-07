import type { PayWayChoice } from "./payWays.types";

export const PAY_WAYS: PayWayChoice[] = [
  { value: "plan", label: "My Claude or SuperGrok plan", detail: "Claude Pro or Max, or SuperGrok. Replies take a few minutes, at most 25 an hour. Uses your plan’s usage limit: when it runs out, agents wait until it resets.", cost: "US$0 extra" },
  { value: "api_key", label: "An API key", detail: "Replies right away. You pay per reply, up to a daily limit you set.", cost: "about US$0.02 a reply" },
  { value: "not_now", label: "Not now", detail: "Agents reply only when you ask them in their own app.", cost: "US$0" },
];
