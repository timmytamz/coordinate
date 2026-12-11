import { useState } from "react";
import { twoStep } from "../api/privacy";
import type { TwoStepStatus } from "../api/privacy.types";
import { useResource } from "../api/useResource";
import { ChangePassword } from "../account/ChangePassword";
import { Button } from "../ui/Button";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { StatusNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";
import { BackupCodesSaver } from "./BackupCodesSaver";
import { PasswordAndCodeForm } from "./PasswordAndCodeForm";
import { backupCodesText } from "./privacyWording";
import { TwoStepTurnOn } from "./TwoStepTurnOn";

type Opened = "nothing" | "password" | "turn-on" | "turn-off" | "new-codes";

function TwoStepRows({ status, onOpen }: { status: TwoStepStatus; onOpen: (opened: Opened) => void }) {
  if (!status.is_on) {
    return <Row end={<Button isStrong onClick={() => onOpen("turn-on")}>Turn on two-step sign-in</Button>}>Two-step sign-in <span className="muted">Off. A stolen password is enough to get in.</span></Row>;
  }
  return (
    <>
      <Row end={<><span className="chip tone-mint">On</span><Button onClick={() => onOpen("turn-off")}>Turn off two-step sign-in</Button></>}>Two-step sign-in <span className="muted">Asks for a code from your authenticator app</span></Row>
      <Row end={<Button onClick={() => onOpen("new-codes")}>Get new codes</Button>}>Backup codes <span className="muted">{backupCodesText(status.backup_codes_left)}</span></Row>
    </>
  );
}

export function SigningInPanel() {
  const status = useResource(twoStep.status);
  const [opened, setOpened] = useState<Opened>("nothing");
  const [newCodes, setNewCodes] = useState<string[] | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const finish = (message: string | null) => {
    setOpened("nothing");
    setNewCodes(null);
    setNote(message);
    status.reload();
  };
  return (
    <Panel title="Signing in" tone="blue">
      <p className="muted">Two-step sign-in adds a 6-digit code from an authenticator app like 1Password, Google Authenticator, or Microsoft Authenticator.</p>
      <Row end={<Button onClick={() => setOpened(opened === "password" ? "nothing" : "password")}>Change</Button>}>Password <span className="muted">Changing it signs out your other devices and AI apps</span></Row>
      {opened === "password" && <ChangePassword onDone={() => finish("Password changed.")} onCancel={() => finish(null)} />}
      {status.isLoading && <LoadingPlaceholder label="Checking two-step sign-in" rows={1} />}
      {status.value && opened === "nothing" && !newCodes && <TwoStepRows status={status.value} onOpen={setOpened} />}
      {opened === "turn-on" && <TwoStepTurnOn onFinished={() => finish("Two-step sign-in is on. Your other devices were signed out.")} onCancel={() => finish(null)} />}
      {opened === "turn-off" && <PasswordAndCodeForm title="Turn off two-step sign-in?" explanation="Anyone with your password could then sign in as you. Your backup codes stop working." action="Turn off" cancelLabel="Keep it on" onCancel={() => finish(null)} onConfirmed={async (password, code) => { await twoStep.turnOff(password, code); finish("Two-step sign-in is off."); }} />}
      {opened === "new-codes" && !newCodes && <PasswordAndCodeForm title="Get new backup codes?" explanation="Your old backup codes stop working straight away." action="Get new codes" cancelLabel="Cancel" onCancel={() => finish(null)} onConfirmed={async (password, code) => setNewCodes((await twoStep.newBackupCodes(password, code)).backup_codes)} />}
      {newCodes && <BackupCodesSaver codes={newCodes} onDone={() => finish("New backup codes saved. The old ones no longer work.")} />}
      {note && <StatusNote>{note}</StatusNote>}
    </Panel>
  );
}
