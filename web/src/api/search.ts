import { request } from "./client";
import type { SearchResult } from "./search.types";

export const searchApi = {
  find: (query: string) => request<SearchResult[]>("GET", `/api/search?q=${encodeURIComponent(query)}`),
};
