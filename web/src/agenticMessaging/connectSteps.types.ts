import type connectSteps from "../../../server/src/agents/connect_apps.json";

export type ConnectApp = (typeof connectSteps.apps)[number];

export interface SomeoneElsesAiInvite {
  householdName: string;
  invitedBy: string;
  link: string;
}

export interface SomeoneElsesAiProps {
  householdName: string;
  invitedBy: string;
}
