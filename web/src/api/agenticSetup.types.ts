export type SetupStepName = "connect_your_ai" | "add_a_second_ai" | "how_agents_reply" | "send_a_test_message";

export interface SetupStepView {
  step: SetupStepName;
  title: string;
  is_done: boolean;
  is_skipped: boolean;
  detail: string | null;
  how_an_agent_helps: string;
}

export interface SetupProgress {
  steps: SetupStepView[];
  done_count: number;
  step_count: number;
  next_step: SetupStepName | null;
  is_finished: boolean;
  is_hidden: boolean;
}
