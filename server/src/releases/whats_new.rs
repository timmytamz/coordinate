use super::release::{ProductReleases, ProductVersion, VersionSummary, WhatsNew};
use crate::coordinate::Coordinate;

const BETWEEN_PRODUCTS: &str = ", ";

pub fn product_version(product: &ProductReleases) -> ProductVersion {
    ProductVersion {
        product: product.product.clone(),
        version: product.version.clone(),
    }
}

pub fn named_version(product: &ProductVersion) -> String {
    format!("{} {}", product.product, product.version)
}

pub fn named_versions(products: &[ProductVersion]) -> String {
    products
        .iter()
        .map(named_version)
        .collect::<Vec<_>>()
        .join(BETWEEN_PRODUCTS)
}

impl Coordinate {
    pub fn products(&self) -> Vec<ProductReleases> {
        let mut products = vec![(*self.releases).clone()];
        products.extend(self.add_ons.releases());
        products
    }

    pub fn whats_new(&self) -> WhatsNew {
        WhatsNew {
            products: self.products(),
        }
    }

    pub fn version_summary(&self) -> VersionSummary {
        let products: Vec<ProductVersion> = self.products().iter().map(product_version).collect();
        VersionSummary {
            build: named_versions(&products),
            products,
        }
    }
}
