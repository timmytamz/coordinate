import { useExtensions } from "./extensionsContext";

export function ExtraPanels({ path }: { path: string }) {
  const panels = useExtensions().panelsOn[path] ?? [];
  return (
    <>
      {panels.map((Panel, index) => <Panel key={index} />)}
    </>
  );
}
