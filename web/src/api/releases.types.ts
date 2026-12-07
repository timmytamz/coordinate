export interface ProductVersion {
  product: string;
  version: string;
}

export interface VersionSummary {
  build: string;
  products: ProductVersion[];
}

export interface Release {
  version: string;
  released_at: string | null;
  changes: string[];
}

export interface ProductReleases extends ProductVersion {
  releases: Release[];
}

export interface WhatsNew {
  products: ProductReleases[];
}
