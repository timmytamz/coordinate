import type { ReactNode } from "react";
import { account } from "../api/account";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { TextLink } from "../ui/TextLink";
import { useSubmit } from "../ui/useSubmit";
import { InvitedNote } from "../households/invite/InvitedNote";
import { AuthLayout } from "./AuthLayout";
import type { AuthScreen } from "./authScreens.types";

interface SignInPageProps {
  onSignedIn: () => void;
  onOpen: (screen: AuthScreen) => void;
  onCodeNeeded: (signInToken: string) => void;
  extraOptions: ReactNode;
}

export function SignInPage({ onSignedIn, onOpen, onCodeNeeded, extraOptions }: SignInPageProps) {
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    const reply = await account.signIn(String(form.get("email")), String(form.get("password")));
    if (reply?.sign_in_token) onCodeNeeded(reply.sign_in_token);
    else onSignedIn();
  });
  return (
    <AuthLayout title="Welcome back">
      <InvitedNote preview={null} />
      {extraOptions}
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
