import { BOARD_TICK_HINT } from "../ideasBoard/ideasBoardWording";
import { WHAT_IS_NOT_SENT, WHAT_IS_SENT } from "./sharingWording";
import type { ShareWithTeamProps } from "./feedback.types";

const EMAIL_PROBLEM_ID = "reply-email-problem";

function WhatIsSent() {
  return (
    <div className="share-details">
      <strong>What’s sent</strong>
      <ul className="share-list">
        {WHAT_IS_SENT.map((line) => <li key={line}>{line}</li>)}
      </ul>
      <p className="muted share-not-sent">{WHAT_IS_NOT_SENT}</p>
    </div>
  );
}

export function ShareWithTeam({ isSharing, onSharingChange, replyEmail, onReplyEmailChange, emailProblem, isOnBoard, onBoardChange }: ShareWithTeamProps) {
  return (
    <section className="panel panel-blue share-with-team" aria-label="Send to the Coordinate team">
      <label className="share-tick">
        <input type="checkbox" checked={isSharing} onChange={(event) => onSharingChange(event.target.checked)} />
        <span>
          Also send to the Coordinate team
          <span className="muted share-hint">Helps make Coordinate better. Off unless you tick it, each time.</span>
        </span>
      </label>
      {isSharing && (
        <label className="share-tick">
          <input type="checkbox" checked={isOnBoard} onChange={(event) => onBoardChange(event.target.checked)} />
          <span>
            Also show it on the public ideas board
            <span className="muted share-hint">{BOARD_TICK_HINT}</span>
          </span>
        </label>
      )}
      {isSharing && <WhatIsSent />}
      {isSharing && (
        <label className="field">
          Email for a reply (optional)
          <input
            className="input"
            type="email"
            autoComplete="off"
            placeholder="you@example.com"
            value={replyEmail}
            onChange={(event) => onReplyEmailChange(event.target.value)}
            aria-invalid={emailProblem ? "true" : "false"}
            aria-describedby={emailProblem ? EMAIL_PROBLEM_ID : undefined}
          />
        </label>
      )}
      {emailProblem && <p id={EMAIL_PROBLEM_ID} role="alert" className="note note-problem">{emailProblem}</p>}
    </section>
  );
}
