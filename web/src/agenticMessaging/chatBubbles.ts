import { drawingFor } from "../avatars/avatarChoices";
import { actorLooks } from "../avatars/avatarLooks";
import type { Actor, AvatarBook } from "../avatars/avatar.types";
import type { BubbleSide } from "./chatBubbles.types";

export function bubbleSide(actor: Actor, myId: string | undefined): BubbleSide {
  return actor.agent === null && actor.member_id === myId ? "mine" : "theirs";
}

export function bubbleTone(book: AvatarBook, actor: Actor): string {
  return drawingFor(actorLooks(book, actor).main).tone;
}

export function foldedSummary(title: string, count: number, thing: string): string {
  if (count === 0) return `${title} · nothing yet`;
  return `${title} · ${count} ${count === 1 ? thing : `${thing}s`}`;
}
