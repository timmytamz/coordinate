use axum::extract::{Request, State};
use axum::http::HeaderValue;
use axum::http::header::{
    CONTENT_SECURITY_POLICY, HeaderName, REFERRER_POLICY, STRICT_TRANSPORT_SECURITY,
    X_CONTENT_TYPE_OPTIONS, X_FRAME_OPTIONS,
};
use axum::middleware::Next;
use axum::response::Response;

use crate::coordinate::Coordinate;
use crate::households::model::Hosting;

const ON_EVERY_ANSWER: [(HeaderName, &str); 4] = [
    (X_CONTENT_TYPE_OPTIONS, "nosniff"),
    (X_FRAME_OPTIONS, "DENY"),
    (REFERRER_POLICY, "no-referrer"),
    (
        CONTENT_SECURITY_POLICY,
        "frame-ancestors 'none'; object-src 'none'; base-uri 'self'; form-action 'self'",
    ),
];
const ALWAYS_HTTPS_FOR_A_YEAR: &str = "max-age=31536000; includeSubDomains";

fn protections_for(hosting: Hosting) -> Vec<(HeaderName, &'static str)> {
    let mut protections = ON_EVERY_ANSWER.to_vec();
    // why: a home copy is often opened over plain http, where promising https would lock people out.
    if hosting == Hosting::Cloud {
        protections.push((STRICT_TRANSPORT_SECURITY, ALWAYS_HTTPS_FOR_A_YEAR));
    }
    protections
}

pub async fn protect_every_answer(
    State(coordinate): State<Coordinate>,
    request: Request,
    next: Next,
) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    for (name, value) in protections_for(coordinate.hosting()) {
        headers
            .entry(name)
            .or_insert(HeaderValue::from_static(value));
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn always_https_promise(hosting: Hosting) -> Option<&'static str> {
        protections_for(hosting)
            .into_iter()
            .find(|(name, _)| *name == STRICT_TRANSPORT_SECURITY)
            .map(|(_, value)| value)
    }

    #[test]
    fn a_cloud_copy_tells_browsers_to_always_use_https_for_a_year() {
        assert_eq!(
            always_https_promise(Hosting::Cloud),
            Some("max-age=31536000; includeSubDomains")
        );
    }

    #[test]
    fn a_home_copy_makes_no_https_promise() {
        assert_eq!(always_https_promise(Hosting::Home), None);
    }
}
