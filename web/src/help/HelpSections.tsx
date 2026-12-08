import type { HelpSectionsProps } from "./helpPage.types";
import { TopicButton } from "./TopicButton";

export function HelpSections({ sections, onOpen }: HelpSectionsProps) {
  return (
    <div className="help-sections">
      {sections.map((section) => (
        <section key={section.id} aria-label={section.title} className={`help-section help-section-${section.id}`}>
          <h2 className="panel-title">{section.title}</h2>
          {section.topics.map((topic) => <TopicButton key={topic.id} topic={topic} onOpen={onOpen} />)}
        </section>
      ))}
    </div>
  );
}
