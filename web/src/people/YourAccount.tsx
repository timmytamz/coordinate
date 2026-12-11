import { YOUR_ACCOUNT_SECTION } from "../navigation/places";
import { useState } from "react";
import { account } from "../api/account";
import { ChangePassword } from "../account/ChangePassword";
import { DeleteAccount } from "../account/DeleteAccount";
import { useHousehold } from "../app/householdContext";
import { Button } from "../ui/Button";
import { StatusNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";

type Opened = "nothing" | "password" | "delete";

export function YourAccount() {
  const { overview, onSignOut } = useHousehold();
  const [opened, setOpened] = useState<Opened>("nothing");
  const [saved, setSaved] = useState(false);
  const signOutEverywhere = async () => {
    await account.signOutEverywhere();
    onSignOut();
  };
  return (
    <Panel id={YOUR_ACCOUNT_SECTION} title="Your account" tone="plain">
      <Row end={<Button onClick={onSignOut}>Sign out</Button>}>{overview.name} · {overview.email}</Row>
      <Row end={<Button onClick={() => { setSaved(false); setOpened(opened === "password" ? "nothing" : "password"); }}>Change password</Button>}>Password</Row>
      {opened === "password" && <ChangePassword onDone={() => { setOpened("nothing"); setSaved(true); }} onCancel={() => setOpened("nothing")} />}
      {saved && <StatusNote>Password changed.</StatusNote>}
      <Row end={<Button onClick={signOutEverywhere}>Sign out everywhere</Button>}>Signed in on {overview.signed_in_devices} {overview.signed_in_devices === 1 ? "device" : "devices"}</Row>
      <Row end={<Button onClick={() => setOpened(opened === "delete" ? "nothing" : "delete")}>Delete…</Button>}>Delete my account</Row>
      {opened === "delete" && <DeleteAccount onDeleted={onSignOut} onCancel={() => setOpened("nothing")} />}
    </Panel>
  );
}
