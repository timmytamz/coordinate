import type { Page, Route } from "@playwright/test";
import type { PlanDraft, PlanView, SeatDraft, SeatsOverview, SeatView } from "../../src/api/agentSeats.types";

const CHOICES = {
  claude: [
    { model: "claude-haiku-5-5", openrouter_model: "anthropic/claude-haiku-5.5", label: "Haiku 5.5", blurb: "Cheapest, fine for short replies", us_dollars_per_million_read: 0.1, us_dollars_per_million_written: 0.5, us_dollars_per_reply: 0.001 },
    { model: "claude-sonnet-5-5", openrouter_model: "anthropic/claude-sonnet-5.5", label: "Sonnet 5.5", blurb: "Good balance", us_dollars_per_million_read: 2, us_dollars_per_million_written: 10, us_dollars_per_reply: 0.021 },
  ],
  grok: [
    { model: "grok-4.3", openrouter_model: "x-ai/grok-4.3", label: "Grok 4.3", blurb: "Fast, good with tools", us_dollars_per_million_read: 1.25, us_dollars_per_million_written: 2.5, us_dollars_per_reply: 0.0113 },
  ],
};

export class SeatsFake {
  seats: SeatView[] = [];
  subscriptions: PlanView[] = [];
  readonly drafts: SeatDraft[] = [];
  readonly planDrafts: PlanDraft[] = [];

  static async on(page: Page): Promise<SeatsFake> {
    const fake = new SeatsFake();
    await page.route("**/api/agent-seats**", (route) => fake.answer(route));
    return fake;
  }

  private overview(): SeatsOverview {
    return {
      seats: this.seats,
      subscriptions: this.subscriptions,
      spent_today_us_dollars: this.seats.reduce((total, seat) => total + seat.spent_today_us_dollars, 0),
      daily_limit_us_dollars: this.seats.reduce((total, seat) => total + seat.daily_limit_us_dollars, 0),
      most_agent_replies_in_a_row: 6,
      model_choices: CHOICES,
      can_use_talk_openrouter: false,
    };
  }

  private async answer(route: Route): Promise<void> {
    const request = route.request();
    if (request.url().endsWith("/subscription")) return this.answerPlan(route);
    if (request.method() === "PUT") {
      const draft = request.postDataJSON() as SeatDraft;
      this.drafts.push(draft);
      this.seats = [{ name: "claude", agent: "Claude", key_owner: "Alex", is_yours: true, pays_with: "anthropic", model: draft.model ?? "", daily_limit_us_dollars: draft.daily_limit_us_dollars, spent_today_us_dollars: 0.42, replies_today: 17, is_paused: false, key_stopped_working: false, limit_reached: false }];
    }
    if (request.method() === "PATCH") {
      const change = request.postDataJSON() as Partial<SeatView>;
      this.seats = this.seats.map((seat) => ({ ...seat, ...change }));
    }
    return route.fulfill({ json: this.overview() });
  }

  private async answerPlan(route: Route): Promise<void> {
    const request = route.request();
    if (request.method() === "PUT") {
      this.planDrafts.push(request.postDataJSON() as PlanDraft);
      this.subscriptions = [{ name: "claude", agent: "Claude", way: "claude_plan", owner: "Alex", is_yours: true, wakes: "Claude scheduled task trig_01Alex", stopped_working: false, wakes_this_hour: 0, most_wakes_an_hour: 25 }];
    }
    return route.fulfill({ json: this.overview() });
  }
}
