import type { ComponentType, ReactNode } from "react";
import type { HelpSection } from "../help/helpGuide.types";
import type { MainPlace } from "../navigation/places.types";

export interface ExtraPage {
  place: MainPlace;
  page: ComponentType;
}

export interface AccountMenuItemProps {
  onFollow: () => void;
}

export interface SignInOptionProps {
  isMakingAnAccount: boolean;
  onSignedIn: () => void;
  onRecoveryCode: (recoveryCode: string) => void;
  onCodeNeeded: (signInToken: string) => void;
  onShowScreen: (screen: ReactNode) => void;
}

export interface SignedInGateProps {
  name: string;
  email: string;
  onSignOut: () => void;
  children: ReactNode;
}

export interface Extensions {
  pages: ExtraPage[];
  accountMenuItems: ComponentType<AccountMenuItemProps>[];
  todayNotices: ComponentType[];
  panelsOn: Record<string, ComponentType[]>;
  brandBadge?: ComponentType;
  frame?: ComponentType;
  helpSections?: HelpSection[];
  signInOptions?: ComponentType<SignInOptionProps>[];
  signedInGate?: ComponentType<SignedInGateProps>;
  signedOutFooter?: ComponentType;
}
