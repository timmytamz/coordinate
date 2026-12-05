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
      <p>{usesBackupCode ? "Type one of the backup codes you saved when you turned on two-step sign-in. Each works once." : "Open your authenticator app and type the 6-digit code for Coordinate."}</p>
      <form className="form" onSubmit={submit} key={String(usesBackupCode)}>
        {usesBackupCode ? <Field label="Backup code" name="code" autoComplete="off" required /> : <Field label="6-digit code" name="code" {...CODE_FIELD} required />}
        <Button type="submit" isStrong disabled={isBusy}>{isBusy ? "Signing in…" : "Sign in"}</Button>
        {problem && <ProblemNote>{problem}</ProblemNote>}
      </form>
      <div className="toolbar">
        <Button onClick={() => setUsesBackupCode(!usesBackupCode)}>{usesBackupCode ? "Use the authenticator app instead" : "Use a backup code instead"}</Button>
        <Button onClick={onStartAgain}>Start again</Button>
      </div>
      {usesBackupCode && <p className="muted">Lost your phone and your codes? Reset your password with your recovery code and a backup code, or ask whoever runs your Coordinate to turn two-step sign-in off for you.</p>}
    </AuthLayout>
  );
}
