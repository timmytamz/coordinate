import { useExtensions } from "./extensionsContext";

export function ExtraNotices() {
  return (
    <>
      {useExtensions().todayNotices.map((Notice, index) => <Notice key={index} />)}
    </>
  );
}
