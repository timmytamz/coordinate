import type { DeviceBannerState } from "./bannerSupport.types";

export interface TurnOnInviteFacts {
  deviceState: DeviceBannerState;
  wasDismissed: boolean;
  alreadyGetsBannersSomewhere: boolean;
}
