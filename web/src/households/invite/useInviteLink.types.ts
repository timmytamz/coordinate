import type { InviteLink } from "../../api/account.types";

export type InviteLinkState =
  | { status: "making" }
  | { status: "ready"; link: InviteLink }
  | { status: "failed" };
