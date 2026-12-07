import { request } from "./client";
import type { VersionSummary, WhatsNew } from "./releases.types";

export const releases = {
  version: () => request<VersionSummary>("GET", "/api/version"),
  whatsNew: () => request<WhatsNew>("GET", "/api/whats-new"),
};
