use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::release::{ProductReleases, Release};

pub const DEVELOPMENT_VERSION: &str = "development";
pub const COORDINATE_PRODUCT: &str = "Coordinate";
const LIST_MARKERS: [&str; 2] = ["* ", "- "];
const NEW_CONTRIBUTORS_HEADING: &str = "## New Contributors";
const AUTHOR_SEPARATOR: &str = " by @";

#[derive(Deserialize)]
struct ReleaseNotesFile {
    product: String,
    version: String,
    releases: Vec<ReleaseInFile>,
}

#[derive(Deserialize)]
struct ReleaseInFile {
    version: String,
    released_at: Option<DateTime<Utc>>,
    #[serde(default)]
    notes: String,
}

pub fn changes_in(notes: &str) -> Vec<String> {
    notes
        .lines()
        .map(str::trim)
        .take_while(|line| *line != NEW_CONTRIBUTORS_HEADING)
        .filter_map(|line| {
            LIST_MARKERS
                .iter()
                .find_map(|marker| line.strip_prefix(marker))
        })
        .map(without_author_and_link)
        .filter(|change| !change.is_empty())
        .collect()
}

fn without_author_and_link(change: &str) -> String {
    let words = change
        .rfind(AUTHOR_SEPARATOR)
        .map_or(change, |author_starts| &change[..author_starts]);
    words.trim().to_string()
}

pub fn product_releases_from(file: Option<&str>) -> ProductReleases {
    file.and_then(|text| serde_json::from_str::<ReleaseNotesFile>(text).ok())
        .map_or_else(development_copy, |notes| ProductReleases {
            product: notes.product,
            version: notes.version,
            releases: notes.releases.into_iter().map(release_from).collect(),
        })
}

fn release_from(release: ReleaseInFile) -> Release {
    Release {
        changes: changes_in(&release.notes),
        version: release.version,
        released_at: release.released_at,
    }
}

fn development_copy() -> ProductReleases {
    ProductReleases {
        product: COORDINATE_PRODUCT.to_string(),
        version: DEVELOPMENT_VERSION.to_string(),
        releases: Vec::new(),
    }
}
