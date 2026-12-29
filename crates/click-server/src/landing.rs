//! The public page. Rendered here, with no authentication or database lookup.
use crate::{dashboard::document, AppState};
use axum::{
    extract::State,
    http::{header, HeaderMap},
    response::{Html, IntoResponse},
};

pub async fn home(State(state): State<AppState>, headers: HeaderMap) -> Html<String> {
    // Without open sign-ups there is no account to make here: Click comes with
    // a site on Vuuut Pro, so that is where the buttons lead.
    let (nav, action, closing) = if state.config.signups {
        (
            r#"<a class="lp-login" href="/signin">Sign in</a><a class="lp-btn lp-btn-sm" href="/signup">Create a workspace</a>"#,
            r#"<a class="lp-btn lp-btn-lg" href="/signup">Create a workspace</a>"#,
            "Add your <em>first website.</em>",
        )
    } else {
        (
            r#"<a class="lp-btn lp-btn-sm" href="https://pro.vuuut.com/">Vuuut Pro</a>"#,
            r#"<a class="lp-btn lp-btn-lg" href="https://pro.vuuut.com/">Go to Vuuut Pro</a>"#,
            "It comes with <em>your site.</em>",
        )
    };
    let body = include_str!("../../../dashboard/landing/index.html")
        .replace("{{nav}}", nav)
        .replace("{{action}}", action)
        .replace("{{closing}}", closing);
    let Html(page) = document("Analytics for your Vuuut site", &headers, &body);
    Html(page.replacen("</head>",concat!(
        "<meta name=\"description\" content=\"Visitors, pages, sources, countries, newsletters and members for sites on Vuuut, counted without cookies and shown in the dashboard you already use.\">",
        "<link rel=\"stylesheet\" href=\"/assets/landing.css\"></head>"
    ),1))
}

pub async fn stylesheet() -> impl IntoResponse {
    file(
        "text/css; charset=utf-8",
        include_bytes!("../../../dashboard/landing/landing.css"),
    )
}
pub async fn screenshot() -> impl IntoResponse {
    file(
        "image/webp",
        include_bytes!("../../../dashboard/landing/dashboard.webp"),
    )
}
pub async fn fraunces() -> impl IntoResponse {
    file(
        "font/woff2",
        include_bytes!("../../../dashboard/landing/fonts/fraunces.woff2"),
    )
}
pub async fn fraunces_italic() -> impl IntoResponse {
    file(
        "font/woff2",
        include_bytes!("../../../dashboard/landing/fonts/fraunces-italic.woff2"),
    )
}
pub async fn outfit() -> impl IntoResponse {
    file(
        "font/woff2",
        include_bytes!("../../../dashboard/landing/fonts/outfit.woff2"),
    )
}
fn file(kind: &'static str, bytes: &'static [u8]) -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, kind),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        bytes,
    )
}
