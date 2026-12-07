const STORED_SIZE = "coordinate.tell-coordinate-size";

export function isTellCoordinateSmall(): boolean {
  return window.localStorage.getItem(STORED_SIZE) === "small";
}

export function rememberTellCoordinateSmall(isSmall: boolean): void {
  if (isSmall) window.localStorage.setItem(STORED_SIZE, "small");
  else window.localStorage.removeItem(STORED_SIZE);
}
