import { useState } from "react";
import { clearing } from "../api/clearing";
import type { ConversationNote } from "../api/household.types";
import { useQuickAdd } from "../quickAdd/QuickAddProvider";
import { clockTime } from "../time/formatting";
import { ActorAvatar } from "../avatars/ActorAvatar";
import { Button } from "../ui/Button";
import { ConfirmSheet } from "../ui/ConfirmSheet";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { clearNotesQuestion } from "../undo/clearingWords";
import { useUndoableChange } from "../undo/useUndoableChange";

const NOTES_SHOWN = 3;

function NoteCard({ note, onClear }: { note: ConversationNote; onClear: () => void }) {
  const when = clockTime(note.posted_at);
  return (
    <article className="card agent-note">
      <div className="row-end">
        <ActorAvatar actor={note} /> {note.agent}, for {note.member_name} · {when}
        <Button className="round-button take-off-button" aria-label={`Clear the note from ${note.agent} at ${when}`} onClick={onClear}>×</Button>
      </div>
      <p className="quote">“{note.transcript}”</p>
      {note.summary && <div className="muted">{note.summary}</div>}
    </article>
  );
}

export function AgentInbox({ notes }: { notes: ConversationNote[] }) {
  const [isAsking, setIsAsking] = useState(false);
  const runUndoable = useUndoableChange(useQuickAdd().noteChange);
  const clearOne = (note: ConversationNote) => runUndoable({ act: () => clearing.clearNote(note.id), doneWords: `Cleared the note from ${note.agent}.`, failedWords: "Couldn’t clear that note. It’s still there." });
  const clearAll = () => {
    setIsAsking(false);
    void runUndoable({ act: clearing.clearNotes, doneWords: `Cleared ${notes.length === 1 ? "the note" : `${notes.length} notes`} from your agents.`, failedWords: "Couldn’t clear the notes. They’re all still there." });
  };
  const action = notes.length > 0 ? <Button isPill isDanger onClick={() => setIsAsking(true)}>Clear all…</Button> : undefined;
  return (
    <Panel title="From your agents" tone="pink" count={notes.length} action={action}>
      {notes.length === 0 && <EmptyNote>When an agent hears you plan something, its note lands here. Connect one on People &amp; agents.</EmptyNote>}
      {notes.slice(0, NOTES_SHOWN).map((note) => <NoteCard key={note.id} note={note} onClear={() => void clearOne(note)} />)}
      {isAsking && <ConfirmSheet {...clearNotesQuestion(notes.length)} keepLabel="Keep them" onConfirm={clearAll} onKeep={() => setIsAsking(false)} />}
    </Panel>
  );
}
