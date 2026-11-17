use axum::{
    extract::{Request, State},
    http::{header, uri::Authority, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use url::Url;

#[derive(Clone)]
pub(crate) struct PublicHost {
    host: String,
    port: u16,
    default_port: u16,
}

impl PublicHost {
    pub(crate) fn new(origin: &str) -> Self {
        let url = Url::parse(origin).expect("validated PUBLIC_URL");
        Self {
            host: url.host_str().expect("PUBLIC_URL host").to_owned(),
            port: url.port_or_known_default().expect("HTTP(S) port"),
            default_port: if url.scheme() == "https" { 443 } else { 80 },
        }
    }

    fn matches(&self, authority: &Authority) -> bool {
        if !authority.host().eq_ignore_ascii_case(&self.host) || authority.as_str().contains('@') {
            return false;
        }
        let suffix = &authority.as_str()[authority.host().len()..];
        let port = if suffix.is_empty() {
            Some(self.default_port)
        } else {
            suffix
                .strip_prefix(':')
                .and_then(|value| value.parse::<u16>().ok())
        };
        port == Some(self.port)
    }

    fn accepts(&self, req: &Request) -> bool {
        let mut hosts = req.headers().get_all(header::HOST).iter();
        let host = hosts.next();
        if hosts.next().is_some() {
            return false;
        }
        let host = match host {
            Some(value) => match value
                .to_str()
                .ok()
                .and_then(|s| s.parse::<Authority>().ok())
            {
                Some(authority) if self.matches(&authority) => Some(authority),
                _ => return false,
            },
            None => None,
        };
        // HTTP/2 can carry the authority in the URI instead of a Host header.
        // If both exist, both must match. Forwarded host headers never authorize it.
        match req.uri().authority() {
            Some(authority) => self.matches(authority),
            None => host.is_some(),
        }
    }
}

pub(crate) async fn enforce(State(host): State<PublicHost>, req: Request, next: Next) -> Response {
    // Private probes and authenticated metrics use the listener's internal
    // address behind a proxy. They expose no application pages or user actions.
    let operational = matches!(
        req.uri().path(),
        "/healthz" | "/readyz" | "/internal/metrics"
    ) && matches!(
        *req.method(),
        axum::http::Method::GET | axum::http::Method::HEAD
    );
    if !operational && !host.accepts(&req) {
        return (
            StatusCode::MISDIRECTED_REQUEST,
            "Unrecognized application host",
        )
            .into_response();
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, middleware, routing::get, Router};
    use tower::ServiceExt;

    #[tokio::test]
    async fn rejects_other_hosts_before_application_routes() {
        let app = Router::new()
            .route(
                "/",
                get(|| async { "application" }).post(|| async { "mutation" }),
            )
            .fallback(|| async { "fallback" })
            .layer(middleware::from_fn_with_state(
                PublicHost::new("http://localhost:8082"),
                enforce,
            ));
        for path in ["/", "/signin", "/assets/app.css", "/v1/collect/test"] {
            for method in ["GET", "POST", "OPTIONS"] {
                for host in [
                    None,
                    Some("pro.localhost:8082"),
                    Some("127.0.0.1:8082"),
                    Some("localhost:8083"),
                    Some("localhost"),
                    Some("localhost:8082@evil.test"),
                    Some("localhost:bad"),
                ] {
                    let mut request = Request::builder()
                        .method(method)
                        .uri(path)
                        .header("x-forwarded-host", "localhost:8082")
                        .header("forwarded", "host=localhost:8082");
                    if let Some(host) = host {
                        request = request.header(header::HOST, host);
                    }
                    let response = app
                        .clone()
                        .oneshot(request.body(Body::empty()).unwrap())
                        .await
                        .unwrap();
                    assert_eq!(
                        response.status(),
                        StatusCode::MISDIRECTED_REQUEST,
                        "{method} {path} {host:?}"
                    );
                }
            }
        }
        for host in ["localhost:8082", "LOCALHOST:8082"] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .uri("/")
                        .header(header::HOST, host)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
        }
    }

    #[test]
    fn handles_authorities_default_ports_and_duplicate_headers() {
        for (origin, authority) in [
            ("https://click.example", "click.example:443"),
            ("https://click.example", "click.example"),
            ("http://click.example", "click.example:80"),
            ("http://[::1]:8082", "[::1]:8082"),
        ] {
            let host = PublicHost::new(origin);
            let request = Request::builder()
                .uri(format!("{origin}/"))
                .body(Body::empty())
                .unwrap();
            assert!(host.accepts(&request));
            let request = Request::builder()
                .uri("/")
                .header(header::HOST, authority)
                .body(Body::empty())
                .unwrap();
            assert!(host.accepts(&request));
        }
        let host = PublicHost::new("http://localhost:8082");
        for request in [
            Request::builder()
                .uri("http://pro.localhost:8082/")
                .header(header::HOST, "localhost:8082")
                .body(Body::empty())
                .unwrap(),
            Request::builder()
                .uri("http://localhost:8082/")
                .header(header::HOST, "pro.localhost:8082")
                .body(Body::empty())
                .unwrap(),
            Request::builder()
                .uri("/")
                .header(header::HOST, "localhost:8082")
                .header(header::HOST, "localhost:8082")
                .body(Body::empty())
                .unwrap(),
        ] {
            assert!(!host.accepts(&request));
        }
        let host = PublicHost::new("https://click.example");
        for authority in [
            "click.example:bad",
            "click.example:",
            "click.example:65536",
            "user@click.example",
        ] {
            let request = Request::builder()
                .uri("/")
                .header(header::HOST, authority)
                .body(Body::empty())
                .unwrap();
            assert!(!host.accepts(&request));
        }
    }
}
