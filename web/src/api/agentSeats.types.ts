export type SeatName = "claude" | "grok";
export type PaysWith = "anthropic" | "xai" | "openrouter" | "talk_openrouter";

export interface SeatView {
  name: SeatName;
  agent: string;
  key_owner: string;
  is_yours: boolean;
  pays_with: "anthropic" | "xai" | "openrouter";
  model: string;
  daily_limit_us_dollars: number;
  spent_today_us_dollars: number;
  replies_today: number;
  is_paused: boolean;
  key_stopped_working: boolean;
  limit_reached: boolean;
}

export interface ModelChoice {
  model: string;
  openrouter_model: string;
  label: string;
  blurb: string;
  us_dollars_per_million_read: number;
  us_dollars_per_million_written: number;
  us_dollars_per_reply: number;
}

export interface SeatsOverview {
  seats: SeatView[];
  spent_today_us_dollars: number;
  daily_limit_us_dollars: number;
  most_agent_replies_in_a_row: number;
  model_choices: Record<SeatName, ModelChoice[]>;
  can_use_talk_openrouter: boolean;
}

export interface SeatDraft {
  pays_with: PaysWith;
  key?: string;
  model?: string;
  daily_limit_us_dollars: number;
}

export interface SeatChange {
  model?: string;
  daily_limit_us_dollars?: number;
  is_paused?: boolean;
}
