export interface MessagePart {
  kind: "words" | "code";
  text: string;
}
