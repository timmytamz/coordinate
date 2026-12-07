import { messageParts } from "./messageWording";

export function MessageText({ text }: { text: string }) {
  return (
    <p className="message-text">
      {messageParts(text).map((part, position) =>
        part.kind === "code" ? <code key={position}>{part.text}</code> : <span key={position}>{part.text}</span>,
      )}
    </p>
  );
}
