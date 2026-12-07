use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Release {
    pub version: String,
    pub released_at: Option<DateTime<Utc>>,
    pub changes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProductReleases {
    pub product: String,
    pub version: String,
    pub releases: Vec<Release>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProductVersion {
    pub product: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VersionSummary {
    pub build: String,
    pub products: Vec<ProductVersion>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WhatsNew {
    pub products: Vec<ProductReleases>,
}
