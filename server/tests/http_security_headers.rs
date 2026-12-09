mod support;

use axum::http::StatusCode;
use support::*;

const NO_FRAMING_AND_NO_PLUGINS: &str =
    "frame-ancestors 'none'; object-src 'none'; base-uri 'self'; form-action 'self'";

async fn the_dashboard_page(app: &axum::Router) -> Reply {
    Visit::new(app).send("GET", "/", None).await
}

#[tokio::test]
async fn every_page_tells_the_browser_not_to_guess_file_types() {
    let app = fresh_app().await;

    let page = the_dashboard_page(&app).await;

    assert_eq!(
        page.header("x-content-type-options"),
        Some("nosniff".into())
    );
}

#[tokio::test]
async fn no_other_site_may_show_coordinate_inside_a_frame() {
    let app = fresh_app().await;

    let page = the_dashboard_page(&app).await;

    assert_eq!(
        (
            page.header("x-frame-options"),
            page.header("content-security-policy")
        ),
        (Some("DENY".into()), Some(NO_FRAMING_AND_NO_PLUGINS.into()))
    );
}

#[tokio::test]
async fn links_out_of_coordinate_never_say_which_page_they_came_from() {
    let app = fresh_app().await;

    let page = the_dashboard_page(&app).await;

    assert_eq!(page.header("referrer-policy"), Some("no-referrer".into()));
}

#[tokio::test]
async fn refused_api_calls_carry_the_same_protections_as_pages() {
    let app = fresh_app().await;

    let refused = Visit::new(&app).send("GET", "/api/account", None).await;

    assert_eq!(
        (refused.status, refused.header("x-content-type-options")),
        (StatusCode::UNAUTHORIZED, Some("nosniff".into()))
    );
}

#[tokio::test]
async fn a_home_copy_on_plain_http_does_not_promise_https() {
    let app = fresh_app().await;

    let page = the_dashboard_page(&app).await;

    assert_eq!(page.header("strict-transport-security"), None);
}
