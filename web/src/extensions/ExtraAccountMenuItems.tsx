import type { AccountMenuItemProps } from "./extension.types";
import { useExtensions } from "./extensionsContext";

export function ExtraAccountMenuItems({ onFollow }: AccountMenuItemProps) {
  return (
    <>
      {useExtensions().accountMenuItems.map((Item, index) => <Item key={index} onFollow={onFollow} />)}
    </>
  );
}
