export type PayWay = "plan" | "api_key" | "not_now";

export interface PayWayChoice {
  value: PayWay;
  label: string;
  detail: string;
  cost: string;
}
