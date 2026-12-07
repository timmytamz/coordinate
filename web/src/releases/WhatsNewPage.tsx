import type { ProductReleases } from "../api/releases.types";
import { releases } from "../api/releases";
import { useResource } from "../api/useResource";
import { Button } from "../ui/Button";
import { EmptyNote, StatusNote } from "../ui/Note";
import { PageHeader } from "../ui/PageHeader";
import { Panel } from "../ui/Panel";
import { ReleaseCard } from "./ReleaseCard";
import { isDevelopmentCopy, versionLine } from "./whatsNewWording";

const ALL_VERSIONS = "https://github.com/timmytamz/coordinate/releases";

function ProductHistory({ product }: { product: ProductReleases }) {
  return (
    <section aria-label={product.product} className="release-history">
      <h2 className="panel-title">{product.product}</h2>
      {product.releases.map((release) => (
        <ReleaseCard key={release.version} product={product.product} release={release} isYours={release.version === product.version} />
      ))}
    </section>
  );
}

function WhatsNewBody() {
  const whatsNew = useResource(releases.whatsNew);
  if (whatsNew.isLoading) return <StatusNote>Loading what’s new…</StatusNote>;
  if (!whatsNew.value) {
    return (
      <Panel title="Couldn’t load what’s new." tone="pink">
        <EmptyNote>Check your connection and try again.</EmptyNote>
        <div><Button isStrong onClick={whatsNew.reload}>Try again</Button></div>
      </Panel>
    );
  }
  const products = whatsNew.value.products;
  if (isDevelopmentCopy(products)) return <EmptyNote>{versionLine(products)}. Copies that update by themselves always have it.</EmptyNote>;
  return (
    <>
      <p className="muted">You’re on {versionLine(products)}. It updates by itself.</p>
      <div className="release-histories">
        {products.map((product) => <ProductHistory key={product.product} product={product} />)}
      </div>
      <a href={ALL_VERSIONS} target="_blank" rel="noreferrer">All versions on GitHub</a>
    </>
  );
}

export function WhatsNewPage() {
  return (
    <>
      <PageHeader kicker="Your account" title="What’s new" />
      <WhatsNewBody />
    </>
  );
}
