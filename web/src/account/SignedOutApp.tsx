import { useState, type ReactNode } from "react";
import { ExtraSignInOptions } from "../extensions/ExtraSignInOptions";
import { pendingInvite } from "../households/invite/pendingInvite";
import type { AuthScreen } from "./authScreens.types";
import { RecoveryCodePage } from "./RecoveryCodePage";
import { ResetPasswordPage } from "./ResetPasswordPage";
import { SignInPage } from "./SignInPage";
import { SignUpPage } from "./SignUpPage";
import { TwoStepSignInPage } from "./TwoStepSignInPage";

interface ShownCode {
  recoveryCode: string;
  isNew: boolean;
}

export function SignedOutApp({ onSignedIn }: { onSignedIn: () => void }) {
  const [screen, setScreen] = useState<AuthScreen>(() => (pendingInvite() ? "sign-up" : "sign-in"));
  const [shownCode, setShownCode] = useState<ShownCode | null>(null);
  const [signInToken, setSignInToken] = useState<string | null>(null);
  const [extraScreen, setExtraScreen] = useState<ReactNode>(null);
  const showRecoveryCode = (recoveryCode: string) => setShownCode({ recoveryCode, isNew: false });
  const extraOptions = (isMakingAnAccount: boolean) => <ExtraSignInOptions isMakingAnAccount={isMakingAnAccount} onSignedIn={onSignedIn} onRecoveryCode={showRecoveryCode} onCodeNeeded={setSignInToken} onShowScreen={setExtraScreen} />;
  if (shownCode) return <RecoveryCodePage {...shownCode} onSaved={onSignedIn} />;
  if (signInToken) return <TwoStepSignInPage signInToken={signInToken} onSignedIn={onSignedIn} onStartAgain={() => setSignInToken(null)} />;
  if (extraScreen) return <>{extraScreen}</>;
  switch (screen) {
    case "sign-up":
      return <SignUpPage onOpen={setScreen} onRecoveryCode={showRecoveryCode} extraOptions={extraOptions(true)} />;
    case "reset":
      return <ResetPasswordPage onOpen={setScreen} onRecoveryCode={(recoveryCode) => setShownCode({ recoveryCode, isNew: true })} />;
    default:
      return <SignInPage onOpen={setScreen} onSignedIn={onSignedIn} onCodeNeeded={setSignInToken} extraOptions={extraOptions(false)} />;
  }
}
