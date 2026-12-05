import { useState } from "react";
import { account } from "../api/account";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { TextLink } from "../ui/TextLink";
import { useSubmit } from "../ui/useSubmit";
import { InvitedNote } from "../households/invite/InvitedNote";
import { AuthLayout } from "./AuthLayout";
import { TwoStepSignInPage } from "./TwoStepSignInPage";
import type { AuthScreen } from "./authScreens.types";

interface SignInPageProps {
  onSignedIn: () => void;
  onOpen: (screen: AuthScreen) => void;
}

export function SignInPage({ onSignedIn, onOpen }: SignInPageProps) {
  const [signInToken, setSignInToken] = useState<string | null>(null);
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    const reply = await account.signIn(String(form.get("email")), String(form.get("password")));
    if (reply?.sign_in_token) setSignInToken(reply.sign_in_token);
    else onSignedIn();
  });
  if (signInToken) return <TwoStepSignInPage signInToken={signInToken} onSignedIn={onSignedIn} onStartAgain={() => setSignInToken(null)} />;
  return (
    <AuthLayout title="Welcome back">
      <InvitedNote preview={null} />
      <form className="form" onSubmit={submit}>
        <Field label="Email" name="email" type="email" autoComplete="email" required />
        <Field label="Password" name="password" type="password" autoComplete="current-password" required />
        <Button type="submit" isStrong disabled={isBusy}>{isBusy ? "Signing in…" : "Sign in"}</Button>
        {problem && <ProblemNote>{problem}</ProblemNote>}
      </form>
      <p className="muted">
        <TextLink onOpen={() => onOpen("reset")}>Forgot password?</TextLink> · New here? <TextLink onOpen={() => onOpen("sign-up")}>Make an account</TextLink>
      </p>
    </AuthLayout>
  );
}
