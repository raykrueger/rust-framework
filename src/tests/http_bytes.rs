//! Tests of raw binary response bodies in HTTP tests: `bytes` and `assert_body`.

use crate::Application;
use crate::http::Response;
use crate::routing::Router;
use crate::testing::MakesHttpRequests;

fn app(routes: impl FnOnce(&mut Router) + Send + Sync + 'static) -> Application {
    Application::configure()
        .replace_env(crate::config::Env::from_iter([("APP_KEY", "")]))
        .with_routing(move |routing, _| {
            routing.api(routes);
        })
        .create()
}

/// A body that is not valid UTF-8: `0xff` has no character of its own, so a
/// round trip through `text` cannot reconstruct these bytes.
const BLOB: &[u8] = &[0x30, 0x82, 0x01, 0x0a, 0xff, 0x00, 0x42];

fn blob_app(routes_body: &'static [u8]) -> Application {
    app(move |route| {
        route.get("/blob", move || async move { Response::new(routes_body.to_vec()) });
    })
}

#[tokio::test]
async fn bytes_returns_the_body_untouched_while_text_mangles_it() {
    let app = blob_app(BLOB);

    let response = app.get("/api/blob").await;
    response.assert_ok();
    assert_eq!(response.bytes(), BLOB);
    // The reason `bytes` exists: `text` replaces the 0xff byte, so comparing
    // through it can never match a binary body.
    assert_ne!(response.text().as_bytes(), BLOB);
}

#[tokio::test]
async fn assert_body_passes_byte_for_byte() {
    let app = blob_app(BLOB);

    app.get("/api/blob").await.assert_ok().assert_body(BLOB);
}

#[tokio::test]
#[should_panic(expected = "first difference at byte 3: expected byte 0b, actual byte 0a")]
async fn assert_body_reports_the_first_differing_byte() {
    let app = blob_app(BLOB);

    let mut expected = BLOB.to_vec();
    expected[3] = 0x0b;
    app.get("/api/blob").await.assert_ok().assert_body(&expected);
}

#[tokio::test]
#[should_panic(expected = "expected a body of 6 bytes, got 7")]
async fn assert_body_reports_a_length_mismatch() {
    let app = blob_app(BLOB);

    app.get("/api/blob").await.assert_ok().assert_body(&BLOB[..6]);
}
