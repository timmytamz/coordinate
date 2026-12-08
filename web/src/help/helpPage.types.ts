import type { HelpSection, HelpTopic } from "./helpGuide.types";

export interface TopicChoiceProps {
  onOpen: (topicId: string) => void;
}

export interface TopicButtonProps extends TopicChoiceProps {
  topic: HelpTopic;
}

export interface HelpSectionsProps extends TopicChoiceProps {
  sections: HelpSection[];
}

export interface FoundTopicsProps extends HelpSectionsProps {
  question: string;
}

export interface HelpTopicViewProps {
  topic: HelpTopic;
  onBack: () => void;
}
