export interface MessagePart {
  kind: "words" | "code";
  text: string;
}

export interface MessageListProps {
  onOpen: (postId: string) => void;
  onInvite: () => void;
  isSettingUp: boolean;
}
