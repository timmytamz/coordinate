import { useState } from "react";
import { twoStep } from "../api/privacy";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import { AuthLayout } from "./AuthLayout";
import { CODE_FIELD } from "../privacy/codeField";

interface TwoStepSignInPageProps {
  signInToken: string;
  onSignedIn: () => void;
  onStartAgain: () => void;
}

export function TwoStepSignInPage({ signInToken, onSignedIn, onStartAgain }: TwoStepSignInPageProps) {
  const [usesBackupCode, setUsesBackupCode] = useState(false);
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    await twoStep.finishSignIn(signInToken, String(form.get("code")));
    onSignedIn();
  });
  return (
    <AuthLayout title={usesBackupCode ? "Use a backup code" : "Enter your code"}>
      <p>{usesBackupCode ? "Enter a saved backup code. Each works once." : "Enter the 6-digit code from your authenticator app."}</p>
      <form className="form" onSubmit={submit} key={String(usesBackupCode)}>
        {usesBackupCode ? <Field label="Backup code" name="code" autoComplete="off" required /> : <Field label="6-digit code" name="code" {...CODE_FIELD} required />}
        <Button type="submit" isStrong disabled={isBusy}>{isBusy ? "Signing in…" : "Sign in"}</Button>
        {problem && <ProblemNote>{problem}</ProblemNote>}
      </form>
      <div className="toolbar">
        <Button onClick={() => setUsesBackupCode(!usesBackupCode)}>{usesBackupCode ? "Use authenticator app" : "Use a backup code"}</Button>
        <Button onClick={onStartAgain}>Start again</Button>
      </div>
      {usesBackupCode && <p className="muted">Lost both your phone and backup codes? Ask your Coordinate admin to turn off two-step sign-in.</p>}
    </AuthLayout>
  );
}
