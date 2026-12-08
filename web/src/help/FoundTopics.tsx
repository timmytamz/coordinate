import { FEEDBACK_PLACE } from "../navigation/places";
import { PlaceLink } from "../navigation/PlaceLink";
import { findHelpTopics } from "./helpGuide";
import type { FoundTopicsProps } from "./helpPage.types";
import { TopicButton } from "./TopicButton";

export function FoundTopics({ sections, question, onOpen }: FoundTopicsProps) {
  const found = findHelpTopics(sections, question);
  if (found.length === 0) {
    return (
      <div role="status" className="note">
        <strong>No help topic matches “{question}”</strong>
        <p>Try another word, or <PlaceLink path={FEEDBACK_PLACE.path}>send feedback</PlaceLink> and tell us what you were looking for.</p>
      </div>
    );
  }
  return (
    <section aria-label="Help topics found" className="help-section">
      {found.map((topic) => <TopicButton key={topic.id} topic={topic} onOpen={onOpen} />)}
    </section>
  );
}
