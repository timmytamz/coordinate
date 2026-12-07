import type { ListOrder } from "./shopping.types";

const LIST_ORDER_KEY = "coordinate.shopping.order";

export function listOrderOnThisDevice(): ListOrder {
  return localStorage.getItem(LIST_ORDER_KEY) === "as_added" ? "as_added" : "by_aisle";
}

export function chooseListOrder(order: ListOrder): void {
  localStorage.setItem(LIST_ORDER_KEY, order);
}
