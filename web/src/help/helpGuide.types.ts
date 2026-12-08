export interface HelpTopic {
  id: string;
  title: string;
  summary: string;
  steps: string[];
  ask_your_ai: string[];
  place: string;
}

export interface HelpSection {
  id: string;
  title: string;
  topics: HelpTopic[];
}
