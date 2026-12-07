use super::notes::product_releases_from;
use super::release::ProductReleases;

const BUILT_IN_RELEASE_NOTES: &str = include_str!(concat!(env!("OUT_DIR"), "/release-notes.json"));

pub fn built_in_releases() -> ProductReleases {
    product_releases_from(Some(BUILT_IN_RELEASE_NOTES))
}
