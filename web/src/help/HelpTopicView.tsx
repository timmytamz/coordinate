import { useExtensions } from "../extensions/extensionsContext";
import { PlaceLink } from "../navigation/PlaceLink";
import { placeForPath } from "../navigation/places";
import { Button } from "../ui/Button";
import type { HelpTopicViewProps } from "./helpPage.types";

export function HelpTopicView({ topic, onBack }: HelpTopicViewProps) {
  const { pages } = useExtensions();
  const place = topic.place ? placeForPath(topic.place, pages.map((extra) => extra.place)) : null;
  return (
    <article className="help-topic-view" aria-labelledby="help-topic-title">
      <Button isPill className="help-back" onClick={onBack}>← Back to Help</Button>
      <h1 id="help-topic-title" className="page-title">{topic.title}</h1>
      <p>{topic.summary}</p>
      <ol className="invite-steps" aria-label="Steps">
        {topic.steps.map((step) => <li key={step}>{step}</li>)}
      </ol>
      {topic.ask_your_ai.length > 0 && (
        <section aria-label="Ask your AI" className="help-ask">
          <h2 className="panel-title">Ask your AI</h2>
          {topic.ask_your_ai.map((saying) => <p key={saying} className="help-saying">“{saying}”</p>)}
        </section>
      )}
      {place && <PlaceLink path={place.path} className="button button-strong button-pill">Open {place.label}</PlaceLink>}
    </article>
  );
}
