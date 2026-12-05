import { useState } from "react";
import { twoStep } from "../api/privacy";
import type { AuthenticatorSetUp } from "../api/privacy.types";
import { Button } from "../ui/Button";
import { CopyButton } from "../ui/CopyButton";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import { BackupCodesSaver } from "./BackupCodesSaver";
import { CODE_FIELD } from "./codeField";
import { groupedKey } from "./privacyWording";
import { QrPicture } from "./QrPicture";

function ConfirmItsYou({ onStarted }: { onStarted: (setUp: AuthenticatorSetUp) => void }) {
  const { submit, problem, isBusy } = useSubmit(async (form) => onStarted(await twoStep.start(String(form.get("password")))));
  return (
    <form className="form" onSubmit={submit}>
      <div className="mono muted">Step 1 of 3</div>
      <h2 className="sheet-title">Confirm it’s you</h2>
      <p>Before changing how you sign in, type your password.</p>
      <Field label="Your password" name="password" type="password" autoComplete="current-password" required />
      <Button type="submit" isStrong disabled={isBusy}>Continue</Button>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}

function ScanAndType({ setUp, onTurnedOn }: { setUp: AuthenticatorSetUp; onTurnedOn: (codes: string[]) => void }) {
  const { submit, problem, isBusy } = useSubmit(async (form) => onTurnedOn((await twoStep.confirm(String(form.get("code")))).backup_codes));
  return (
    <form className="form" onSubmit={submit}>
      <div className="mono muted">Step 2 of 3</div>
      <h2 className="sheet-title">Add Coordinate to your authenticator app</h2>
      <p>Open an app like Google Authenticator, 1Password or Microsoft Authenticator and scan this.</p>
      <QrPicture picture={setUp.picture} />
      <div className="row">
        <span>On this phone? Open the app, or type this key: <strong className="mono" aria-label="Key for your authenticator app">{groupedKey(setUp.key)}</strong></span>
        <span className="row-end"><CopyButton label="Copy" text={setUp.key} /><a className="button" href={setUp.address}>Open app</a></span>
      </div>
      <Field label="6-digit code from the app" name="code" {...CODE_FIELD} required />
      <p className="muted">The code changes every 30 seconds. Type the one showing now.</p>
      <Button type="submit" isStrong disabled={isBusy}>Turn on</Button>
      {problem && <ProblemNote>{problem} Nothing has changed yet: two-step sign-in is still off.</ProblemNote>}
    </form>
  );
}

export function TwoStepTurnOn({ onFinished }: { onFinished: () => void }) {
  const [setUp, setSetUp] = useState<AuthenticatorSetUp | null>(null);
  const [codes, setCodes] = useState<string[] | null>(null);
  if (codes) return <BackupCodesSaver codes={codes} onDone={onFinished} />;
  if (setUp) return <ScanAndType setUp={setUp} onTurnedOn={setCodes} />;
  return <ConfirmItsYou onStarted={setSetUp} />;
}
