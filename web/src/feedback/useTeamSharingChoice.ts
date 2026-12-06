import { useState } from "react";
import { replyEmailProblem } from "./replyEmail";

export function useTeamSharingChoice() {
  const [isSharing, setIsSharing] = useState(false);
  const [isOnBoard, setIsOnBoard] = useState(false);
  const [replyEmail, setReplyEmail] = useState("");
  const [emailProblem, setEmailProblem] = useState<string | null>(null);
  const checkReplyEmail = () => {
    const problem = replyEmailProblem(replyEmail);
    setEmailProblem(problem);
    return problem === null;
  };
  const draftFields = () => ({
    share_with_team: isSharing,
    ...(isSharing && isOnBoard ? { show_on_board: true } : {}),
    ...(isSharing && replyEmail.trim() ? { reply_email: replyEmail.trim() } : {}),
  });
  const reset = () => {
    setIsSharing(false);
    setIsOnBoard(false);
    setReplyEmail("");
    setEmailProblem(null);
  };
  return {
    isSharing,
    replyEmail,
    emailProblem,
    isOnBoard,
    onBoardChange: setIsOnBoard,
    onSharingChange: setIsSharing,
    onReplyEmailChange: setReplyEmail,
    checkReplyEmail,
    draftFields,
    reset,
  };
}
