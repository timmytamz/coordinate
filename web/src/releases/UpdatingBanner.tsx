import { RefreshIcon } from "../ui/Icons";
import { useUpdateWatch } from "./useUpdateWatch";
import { versionLine } from "./whatsNewWording";

export function UpdatingBanner() {
  const updatingTo = useUpdateWatch();
  if (!updatingTo) return null;
  return (
    <div role="status" className="note update-banner">
      <RefreshIcon />
      <span>
        <strong>Updating to the latest version</strong>
        <span className="update-banner-line">{versionLine(updatingTo.products)} is ready. This page reloads in a moment. Anything saved is kept.</span>
      </span>
    </div>
  );
}
