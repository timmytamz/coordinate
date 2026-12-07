import { useState } from "react";
import { useHousehold } from "../app/householdContext";
import { BeginnerTour } from "../onboarding/BeginnerTour";
import { TourCard } from "../onboarding/TourCard";
import { Field } from "../ui/Field";
import { PageHeader } from "../ui/PageHeader";
import { FoundTopics } from "./FoundTopics";
import { topicCalled } from "./helpGuide";
import { HelpSections } from "./HelpSections";
import { HelpTopicView } from "./HelpTopicView";
import { useHelpSections } from "./useHelpSections";

export const TOUR_LINK = "/help#tour";

export function HelpPage() {
  const { current } = useHousehold();
  const sections = useHelpSections();
  const [question, setQuestion] = useState("");
  const [openTopicId, setOpenTopicId] = useState<string | null>(null);
  const [isTouring, setIsTouring] = useState(window.location.hash === "#tour");
  const openTopic = openTopicId ? topicCalled(sections, openTopicId) : undefined;
  if (isTouring) {
    return <BeginnerTour householdName={current.name} canInvite={current.role === "owner"} onDone={() => setIsTouring(false)} />;
  }
  if (openTopic) return <HelpTopicView topic={openTopic} onBack={() => setOpenTopicId(null)} />;
  return (
    <>
      <PageHeader kicker="Help" title="How to use Coordinate" />
      <p className="muted">Short answers in plain English. Or just ask your AI: “How do I … in Coordinate?”</p>
      <Field label="Find a help topic" type="search" value={question} placeholder="Try “invite” or “photo”" onChange={(event) => setQuestion(event.target.value)} />
      {question.trim() ? <FoundTopics sections={sections} question={question} onOpen={setOpenTopicId} /> : (
        <>
          <TourCard onStart={() => setIsTouring(true)} />
          <HelpSections sections={sections} onOpen={setOpenTopicId} />
        </>
      )}
    </>
  );
}
