import { useCallback, useEffect, useState } from "react";
import { households } from "../../api/account";
import type { InviteLinkState } from "./useInviteLink.types";

export function useInviteLink() {
  const [state, setState] = useState<InviteLinkState>({ status: "making" });
  const fetchLink = useCallback(() => {
    households.inviteLink().then((link) => setState({ status: "ready", link }), () => setState({ status: "failed" }));
  }, []);
  useEffect(fetchLink, [fetchLink]);
  const retry = () => {
    setState({ status: "making" });
    fetchLink();
  };
  const stop = async () => {
    setState({ status: "making" });
    await households.stopInviteLink();
    fetchLink();
  };
  return { state, retry, stop };
}
