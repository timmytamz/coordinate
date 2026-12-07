use coordinate::releases::notes::{changes_in, product_releases_from};
use coordinate::releases::version_number::is_newer;

const TRIPS_RELEASE: &str = "## What's Changed\n* Plan trips and events together, with guests and their own AIs by @timmytamz in https://github.com/timmytamz/coordinate/pull/13\n\n\n**Full Changelog**: https://github.com/timmytamz/coordinate/compare/v1.5.0...v1.6.0";

const FIRST_TIME_HELPER_RELEASE: &str = "## What's Changed\n* Fix the shopping list on small phones by @sam in https://github.com/timmytamz/coordinate/pull/20\n- Show the version in the app by @timmytamz in https://github.com/timmytamz/coordinate/pull/21\n\n## New Contributors\n* @sam made their first contribution in https://github.com/timmytamz/coordinate/pull/20\n\n**Full Changelog**: https://github.com/timmytamz/coordinate/compare/v1.6.0...v1.7.0";

const RELEASE_NOTES_FILE: &str = r###"{
  "product": "Coordinate",
  "version": "v1.6.0",
  "releases": [
    { "version": "v1.6.0", "released_at": "2026-12-06T23:32:36Z", "notes": "## What's Changed\n* Plan trips and events together, with guests and their own AIs by @timmytamz in https://github.com/timmytamz/coordinate/pull/13\n" },
    { "version": "v1.5.0", "released_at": "2026-12-06T23:23:22Z", "notes": "## What's Changed\n* Public ideas board with upvotes by @timmytamz in https://github.com/timmytamz/coordinate/pull/12\n" }
  ]
}"###;

#[test]
fn a_release_lists_each_merged_change_in_plain_words() {
    let changes = changes_in(TRIPS_RELEASE);

    assert_eq!(
        changes,
        vec!["Plan trips and events together, with guests and their own AIs"]
    );
}

#[test]
fn first_time_helper_thanks_and_the_full_changelog_link_are_left_out() {
    let changes = changes_in(FIRST_TIME_HELPER_RELEASE);

    assert_eq!(
        changes,
        vec![
            "Fix the shopping list on small phones",
            "Show the version in the app"
        ]
    );
}

#[test]
fn a_release_with_no_notes_has_no_changes() {
    assert!(changes_in("").is_empty());
}

#[test]
fn the_release_notes_file_gives_the_version_and_each_release_newest_first() {
    let coordinate = product_releases_from(Some(RELEASE_NOTES_FILE));

    let versions: Vec<&str> = coordinate
        .releases
        .iter()
        .map(|release| release.version.as_str())
        .collect();
    assert_eq!(
        (
            coordinate.product.as_str(),
            coordinate.version.as_str(),
            versions
        ),
        ("Coordinate", "v1.6.0", vec!["v1.6.0", "v1.5.0"])
    );
}

#[test]
fn each_release_in_the_file_carries_its_changes_and_date() {
    let coordinate = product_releases_from(Some(RELEASE_NOTES_FILE));

    let newest = &coordinate.releases[0];
    assert_eq!(
        (
            newest.changes.clone(),
            newest.released_at.map(|moment| moment.to_rfc3339())
        ),
        (
            vec!["Plan trips and events together, with guests and their own AIs".to_string()],
            Some("2026-12-06T23:32:36+00:00".to_string())
        )
    );
}

#[test]
fn a_copy_built_without_release_notes_is_a_development_copy_with_no_releases() {
    let coordinate = product_releases_from(None);

    assert_eq!(
        (coordinate.version.as_str(), coordinate.releases.len()),
        ("development", 0)
    );
}

#[test]
fn an_unreadable_release_notes_file_counts_as_a_development_copy() {
    let coordinate = product_releases_from(Some("not json"));

    assert_eq!(coordinate.version, "development");
}

#[test]
fn a_bigger_minor_number_is_newer_even_with_more_digits() {
    assert!(is_newer("v1.10.0", "v1.9.3"));
}

#[test]
fn the_same_version_is_not_newer() {
    assert!(!is_newer("v1.7.0", "v1.7.0"));
}

#[test]
fn an_older_version_is_not_newer() {
    assert!(!is_newer("v1.6.2", "v1.7.0"));
}

#[test]
fn a_development_copy_is_never_newer_or_older() {
    assert!(!is_newer("development", "v1.7.0"));
    assert!(!is_newer("v1.7.0", "development"));
}
