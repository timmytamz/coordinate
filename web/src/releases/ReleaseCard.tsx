import type { Release } from "../api/releases.types";
import { releaseDay } from "./whatsNewWording";

interface ReleaseCardProps {
  product: string;
  release: Release;
  isYours: boolean;
}

export function ReleaseCard({ product, release, isYours }: ReleaseCardProps) {
  return (
    <article aria-label={`${product} ${release.version}`} className="release-card">
      <div className="release-card-head">
        <h3 className="release-card-title">{product} <span className="mono">{release.version}</span></h3>
        {isYours && <span className="chip tone-sky">Your version</span>}
      </div>
      <div className="muted">{releaseDay(release.released_at)}</div>
      <ul className="release-card-changes">
        {release.changes.map((change) => <li key={change}>{change}</li>)}
      </ul>
    </article>
  );
}
