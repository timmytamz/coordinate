import helpGuide from "../../../server/src/help/help_guide.json";
import type { HelpSection, HelpTopic } from "./helpGuide.types";

const SHORTEST_USEFUL_WORD = 3;
const WORDS_THAT_MATCH_EVERYTHING = new Set(["how", "the", "and", "can", "what", "with", "for", "you", "use", "coordinate", "does", "into"]);

export function helpSections(extraSections: HelpSection[] = []): HelpSection[] {
  return [...helpGuide.sections, ...extraSections];
}

function usefulWords(question: string): string[] {
  return question
    .toLowerCase()
    .split(/[^\p{L}\p{N}]+/u)
    .filter((word) => word.length >= SHORTEST_USEFUL_WORD && !WORDS_THAT_MATCH_EVERYTHING.has(word))
    .map((word) => word.replace(/s$/, ""));
}

function mentions(topic: HelpTopic, word: string): boolean {
  return [topic.title, topic.summary, ...topic.steps].some((text) => text.toLowerCase().includes(word));
}

export function findHelpTopics(sections: HelpSection[], question: string): HelpTopic[] {
  const words = usefulWords(question);
  if (words.length === 0) return [];
  return sections.flatMap((section) => section.topics).filter((topic) => words.some((word) => mentions(topic, word)));
}

export function topicCalled(sections: HelpSection[], topicId: string): HelpTopic | undefined {
  return sections.flatMap((section) => section.topics).find((topic) => topic.id === topicId);
}
