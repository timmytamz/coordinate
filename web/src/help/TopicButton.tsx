import { ChevronRightIcon } from "../ui/Icons";
import type { TopicButtonProps } from "./helpPage.types";

export function TopicButton({ topic, onOpen }: TopicButtonProps) {
  return (
    <button type="button" className="help-topic" onClick={() => onOpen(topic.id)}>
      <span><strong>{topic.title}</strong><span className="muted">{topic.summary}</span></span>
      <ChevronRightIcon />
    </button>
  );
}
