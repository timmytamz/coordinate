const CODE = "code";

export function openRouterCodeIn(search: string): string | null {
  return new URLSearchParams(search).get(CODE);
}

export function withoutOpenRouterCode(pathAndSearch: string): string {
  const address = new URL(pathAndSearch, "http://coordinate.local");
  address.searchParams.delete(CODE);
  return `${address.pathname}${address.search}`;
}
