import type { ProductVersion } from "../api/releases.types";

const DEVELOPMENT_VERSION = "development";
const BETWEEN_PRODUCTS = " · ";
const NO_VERSION_INFO = "No version info in this copy";

export const isDevelopmentCopy = (products: ProductVersion[]): boolean =>
  products.some((product) => product.version === DEVELOPMENT_VERSION);

export const versionLine = (products: ProductVersion[]): string =>
  isDevelopmentCopy(products) ? NO_VERSION_INFO : products.map((product) => `${product.product} ${product.version}`).join(BETWEEN_PRODUCTS);

export const releaseDay = (releasedAt: string | null): string =>
  releasedAt ? new Date(releasedAt).toLocaleDateString("en-AU", { day: "numeric", month: "short", year: "numeric" }) : "";
