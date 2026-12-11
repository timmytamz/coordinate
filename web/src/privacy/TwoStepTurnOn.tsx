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

function ConfirmItsYou({ onStarted, onCancel }: { onStarted: (setUp: AuthenticatorSetUp) => void; onCancel?: () => void }) {
  const { submit, problem, isBusy } = useSubmit(async (form) => onStarted(await twoStep.start(String(form.get("password")))));
  return (
    <form className="form form-stack" onSubmit={submit}>
      <div className="mono muted">Step 1 of 3</div>
      <h2 className="sheet-title">Confirm it’s you</h2>
      <p>Before changing how you sign in, type your password.</p>
      <Field label="Your password" name="password" type="password" autoComplete="current-password" required />
      <div className="form-actions">
        <Button type="submit" isStrong disabled={isBusy}>Continue</Button>
        {onCancel && <Button onClick={onCancel} disabled={isBusy}>Cancel</Button>}
      </div>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}

function ScanAndType({ setUp, onTurnedOn, onCancel }: { setUp: AuthenticatorSetUp; onTurnedOn: (codes: string[]) => void; onCancel?: () => void }) {
  const { submit, problem, isBusy } = useSubmit(async (form) => onTurnedOn((await twoStep.confirm(String(form.get("code")))).backup_codes));
  return (
    <form className="form form-stack" onSubmit={submit}>
      <div className="mono muted">Step 2 of 3</div>
      <h2 className="sheet-title">Add Coordinate to your authenticator app</h2>
      <p>Scan this QR code with your authenticator app.</p>
      <QrPicture picture={setUp.picture} />
      <div className="row">
        <span>On this phone? Open the app, or type this key: <strong className="mono" aria-label="Key for your authenticator app">{groupedKey(setUp.key)}</strong></span>
        <span className="row-end"><CopyButton label="Copy" text={setUp.key} /><a className="button" href={setUp.address}>Open app</a></span>
      </div>
      <Field label="6-digit code from the app" name="code" {...CODE_FIELD} required />
      <p className="muted">Enter the 6-digit code currently shown in your app.</p>
      <div className="form-actions">
        <Button type="submit" isStrong disabled={isBusy}>Turn on</Button>
        {onCancel && <Button onClick={onCancel} disabled={isBusy}>Cancel</Button>}
      </div>
      {problem && <ProblemNote>{problem} Two-step sign-in is still off.</ProblemNote>}
    </form>
  );
}

export function TwoStepTurnOn({ onFinished, onCancel }: { onFinished: () => void; onCancel?: () => void }) {
  const [setUp, setSetUp] = useState<AuthenticatorSetUp | null>(null);
  const [codes, setCodes] = useState<string[] | null>(null);
  if (codes) return <BackupCodesSaver codes={codes} onDone={onFinished} />;
  if (setUp) return <ScanAndType setUp={setUp} onTurnedOn={setCodes} onCancel={onCancel} />;
  return <ConfirmItsYou onStarted={setSetUp} onCancel={onCancel} />;
}
