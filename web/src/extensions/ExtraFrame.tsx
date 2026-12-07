import { useExtensions } from "./extensionsContext";

export function ExtraFrame() {
  const Frame = useExtensions().frame;
  return Frame ? <Frame /> : null;
}
