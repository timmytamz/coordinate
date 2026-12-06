import { Button } from "../ui/Button";
import type { ListOrder } from "./shopping.types";

const ORDER_NAMES: Record<ListOrder, string> = { by_aisle: "By aisle", as_added: "As added" };
const ORDERS: ListOrder[] = ["by_aisle", "as_added"];

interface ListOrderSwitchProps {
  order: ListOrder;
  onChoose: (order: ListOrder) => void;
}

export function ListOrderSwitch({ order, onChoose }: ListOrderSwitchProps) {
  return (
    <div role="group" aria-label="Order" className="toolbar list-order">
      <span className="muted">Order</span>
      {ORDERS.map((option) => (
        <Button key={option} isPill isStrong={option === order} aria-pressed={option === order} onClick={() => onChoose(option)}>
          {ORDER_NAMES[option]}
        </Button>
      ))}
    </div>
  );
}
