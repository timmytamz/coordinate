import { boardPlaceLabel } from "../ideasBoard/ideasBoardWording";
import { Button } from "../ui/Button";
import { Chip } from "../ui/Chip";
import type { BoardChoiceProps } from "./teamFeedback.types";
import { BOARD_CHECK_NOTE, CONTACT_DETAILS_WARNING } from "./teamFeedbackWording";

export function BoardChoice({ feedback, onSave }: BoardChoiceProps) {
  const label = boardPlaceLabel(feedback);
  if (!label) return null;
  const isWaiting = !feedback.on_board;
  return (
    <div className="board-choice">
      <Chip text={label} tone="butter" />
      {isWaiting && feedback.may_contain_contact_details
        ? <p role="note" className="note note-problem board-warning">{CONTACT_DETAILS_WARNING}</p>
        : isWaiting && <p className="muted board-warning">{BOARD_CHECK_NOTE}</p>}
      <span className="toolbar">
        {isWaiting
          ? <Button isPill isStrong onClick={() => onSave({ on_board: true })}>Show on the board</Button>
          : <Button isPill onClick={() => onSave({ on_board: false })}>Take off the board</Button>}
      </span>
    </div>
  );
}
