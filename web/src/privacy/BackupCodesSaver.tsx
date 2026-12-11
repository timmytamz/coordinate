import { useState } from "react";
import { Button } from "../ui/Button";
import { CopyButton } from "../ui/CopyButton";

const SAVED_FILE_NAME = "coordinate-backup-codes.txt";

function downloadCodes(codes: string[]) {
  const address = URL.createObjectURL(new Blob([codes.join("\n")], { type: "text/plain" }));
  const link = document.createElement("a");
  link.href = address;
  link.download = SAVED_FILE_NAME;
  link.click();
  URL.revokeObjectURL(address);
}

export function BackupCodesSaver({ codes, onDone }: { codes: string[]; onDone: () => void }) {
  const [isSaved, setIsSaved] = useState(false);
  return (
    <div className="form form-stack">
      <h2 className="sheet-title">Save your backup codes</h2>
      <p>Each code works once if you lose your phone. Save them somewhere safe now—they won’t be shown again.</p>
      <ol className="backup-codes mono" aria-label="Backup codes">
        {codes.map((code) => <li key={code}>{code}</li>)}
      </ol>
      <div className="toolbar">
        <CopyButton label="Copy all" text={codes.join("\n")} />
        <Button onClick={() => downloadCodes(codes)}>Download</Button>
      </div>
      <label className="check">
        <input type="checkbox" checked={isSaved} onChange={(event) => setIsSaved(event.target.checked)} /> I’ve saved these codes
      </label>
      <Button isStrong disabled={!isSaved} onClick={onDone}>Done</Button>
      {!isSaved && <p className="muted">Tick the box above to finish.</p>}
    </div>
  );
}
