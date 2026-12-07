export type TourStepName = "welcome" | "phone" | "invite" | "your-ai" | "photos";

export type PhoneKind = "iphone" | "android" | "computer";

export interface DeviceClues {
  userAgent: string;
  maxTouchPoints: number;
}
