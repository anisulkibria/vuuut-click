//! What Vuuut Pro and the sites it hosts rely on.
mod support;
use reqwest::{Client, StatusCode};
use serde_json::{json, Value};
use support::Harness;
use uuid::Uuid;

const KEY: &str = "platform-key-for-the-companion-tests-0001";

async fn platform(h: &Harness, vouches: bool) {
    let mut tx = h.store.pg.begin().await.unwrap();
    click_server::native::register_platform(
        &mut tx,
        "vuuut-pro",
        "sites.example.com",
        KEY,
        vouches,
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
}
async fn provision(
    h: &Harness,
    c: &Client,
    tenant: &str,
    revision: i64,
    origin: &str,
    plan: &str,
) -> Value {
    c.put(format!("{}/native/v1/tenants/{tenant}", h.base))
        .bearer_auth(KEY)
        .json(&json!({"revision":revision,"state":"active","origin":origin,"name":"Hosted site","plan_id":plan}))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap()
}
/// A public signing key made for this test, as a CMS publishes it.
fn jwks() -> Value {
    use base64::Engine;
    let mut modulus = [0xc3u8; 256];
    modulus[255] = 1;
    let b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    json!({"keys":[{"kid":"cms","kty":"RSA","alg":"RS256","use":"sig","n":b64.encode(modulus),"e":b64.encode([1,0,1])}]})
}

#[tokio::test]
#[ignore = "requires development PostgreSQL and ClickHouse"]
async fn a_site_connects_with_the_address_its_admin_really_has() {
    let h = Harness::new().await;
    let c = h.client();
    platform(&h, false).await;
    let site = provision(&h, &c, "one", 1, "https://one.sites.example.com", "pro").await;
    assert_eq!(site["verified"], true);
    let url = format!(
        "{}/native/v1/websites/{}/connect",
        h.base,
        site["website_id"].as_str().unwrap()
    );
    let origin = "https://one.sites.example.com";
    for (issuer, expected) in [
        // Today's CMS, a site inside another website, and one not yet renamed.
        (format!("{origin}/vuuut/api/admin/"), StatusCode::OK),
        (format!("{origin}/blog/vuuut/api/admin/"), StatusCode::OK),
        (format!("{origin}/en/news/vuuut/api/admin/"), StatusCode::OK),
        (format!("{origin}/ghost/api/admin/"), StatusCode::OK),
        // Anything that only looks like it.
        (
            format!("{origin}.attacker.test/vuuut/api/admin/"),
            StatusCode::FORBIDDEN,
        ),
        (
            format!("{origin}@attacker.test/vuuut/api/admin/"),
            StatusCode::FORBIDDEN,
        ),
        (
            format!("{origin}/../vuuut/api/admin/"),
            StatusCode::FORBIDDEN,
        ),
        (
            format!("{origin}//attacker.test/vuuut/api/admin/"),
            StatusCode::FORBIDDEN,
        ),
        (
            format!("{origin}/a?b=/vuuut/api/admin/"),
            StatusCode::FORBIDDEN,
        ),
        (format!("{origin}/vuuut/api/admin"), StatusCode::FORBIDDEN),
        (format!("{origin}/"), StatusCode::FORBIDDEN),
        (
            "https://two.sites.example.com/vuuut/api/admin/".into(),
            StatusCode::FORBIDDEN,
        ),
    ] {
        let status = c
            .post(&url)
            .bearer_auth(site["integration_key"].as_str().unwrap())
            .json(&json!({"issuer":issuer,"jwks":jwks()}))
            .send()
            .await
            .unwrap()
            .status();
        assert_eq!(status, expected, "{issuer}");
        // Connecting is half of it: a staff member then has to see a report.
        if expected == StatusCode::OK {
            assert_eq!(read_report(&h, &c, &site).await, StatusCode::OK, "{issuer}");
        }
    }
    // What was granted for one address is worth nothing at the next.
    sqlx::query("UPDATE websites SET origin='https://one.sites.example.co' WHERE id=$1::uuid")
        .bind(site["website_id"].as_str().unwrap())
        .execute(&h.store.pg)
        .await
        .unwrap();
    assert_eq!(read_report(&h, &c, &site).await, StatusCode::NOT_FOUND);
    h.finish().await;
}

/// Ask for a report the way a CMS does, once Click has exchanged its staff
/// assertion for a read token of the present connection.
async fn read_report(h: &Harness, c: &reqwest::Client, site: &Value) -> StatusCode {
    let id = site["website_id"].as_str().unwrap();
    let token = click_server::auth::secret();
    sqlx::query("INSERT INTO native_sessions(token_hash,website_id,generation,expires_at) SELECT $1,website_id,generation,now()+interval '1 minute' FROM native_connections WHERE website_id=$2::uuid")
        .bind(click_core::digest(&token))
        .bind(id)
        .execute(&h.store.pg)
        .await
        .unwrap();
    c.get(format!("{}/v1/websites/{id}/native-report?days=30", h.base))
        .bearer_auth(token)
        .send()
        .await
        .unwrap()
        .status()
}

#[tokio::test]
#[ignore = "requires development PostgreSQL and ClickHouse"]
async fn a_platform_that_proves_domains_brings_custom_domains_verified() {
    let h = Harness::new().await;
    let c = h.client();
    platform(&h, false).await;
    // Someone else's domain has to be proven here, by a DNS record.
    let site = provision(&h, &c, "shop", 1, "https://shop.example.org", "pro").await;
    assert_eq!(site["verified"], false);
    // The same platform once its operator has said that it checks them itself.
    platform(&h, true).await;
    let site = provision(&h, &c, "shop", 2, "https://shop.example.org", "pro").await;
    assert_eq!(site["verified"], true);
    let moved = provision(&h, &c, "shop", 3, "https://www.example.net", "pro").await;
    assert_eq!(moved["verified"], true);
    assert_eq!(moved["collection_id"], site["collection_id"]);
    assert_ne!(moved["integration_key"], site["integration_key"]);

    // How long events are kept follows the plan the platform chose.
    let id = Uuid::parse_str(site["website_id"].as_str().unwrap()).unwrap();
    let kept = || {
        sqlx::query_scalar::<_, i32>("SELECT retention_days FROM websites WHERE id=$1")
            .bind(id)
            .fetch_one(&h.store.pg)
    };
    assert_eq!(kept().await.unwrap(), 730);
    provision(&h, &c, "shop", 4, "https://www.example.net", "free").await;
    assert_eq!(kept().await.unwrap(), 90);
    h.finish().await;
}

#[tokio::test]
#[ignore = "requires development PostgreSQL and ClickHouse"]
async fn cookieless_pages_belong_to_one_visitor_and_one_visit() {
    let h = Harness::configured(|config| {
        config.trusted_proxies = vec!["127.0.0.1/32".parse().unwrap()];
    })
    .await;
    let c = h.client();
    h.register(&c, "cookieless@test.example").await;
    let org = h.org(&c).await;
    let site = h.site(&c, org).await;
    let id = Uuid::parse_str(site["id"].as_str().unwrap()).unwrap();
    let collect = format!(
        "{}/v1/collect/{}",
        h.base,
        site["collection_id"].as_str().unwrap()
    );
    let page = |address: &'static str, agent: &'static str, cookieless: bool| {
        let mut batch = json!({"events":[{"event_id":Uuid::new_v4(),"session_id":Uuid::new_v4(),"name":"pageview","url":format!("{}/page",h.base)}]});
        if cookieless {
            batch["cookieless"] = json!(true);
        }
        let request = c
            .post(&collect)
            .header("Origin", &h.base)
            .header("X-Forwarded-For", address)
            .header("User-Agent", agent)
            .body(batch.to_string());
        async move {
            request
                .send()
                .await
                .unwrap()
                .error_for_status()
                .unwrap()
                .json::<Value>()
                .await
                .unwrap()
        }
    };
    let stored = || async {
        sqlx::query_as::<_, (String, String, String)>("SELECT payload->>'visitor_id',payload->>'session_id',payload->>'visitor_mode' FROM event_outbox WHERE website_id=$1 ORDER BY accepted_at,event_id")
            .bind(id)
            .fetch_all(&h.store.pg)
            .await
            .unwrap()
    };
    let distinct = |rows: &[(String, String, String)]| {
        let visitors: std::collections::HashSet<_> = rows.iter().map(|r| &r.0).collect();
        let sessions: std::collections::HashSet<_> = rows.iter().map(|r| &r.1).collect();
        (visitors.len(), sessions.len())
    };
    // Each page load arrives with identifiers of its own.
    for _ in 0..3 {
        assert_eq!(
            page("203.0.113.7", "Firefox/140", true).await["accepted"],
            1
        );
    }
    let rows = stored().await;
    assert_eq!(distinct(&rows), (1, 1));
    assert!(rows.iter().all(|r| r.2 == "session"));
    // Another address or another browser is another reader.
    page("203.0.113.8", "Firefox/140", true).await;
    page("203.0.113.7", "Chrome/141", true).await;
    assert_eq!(distinct(&stored().await), (3, 3));
    // Half an hour without a page ends the visit, not the visitor.
    sqlx::query("UPDATE cookieless_visits SET last_seen=now()-interval '31 minutes'")
        .execute(&h.store.pg)
        .await
        .unwrap();
    page("203.0.113.7", "Firefox/140", true).await;
    assert_eq!(distinct(&stored().await), (3, 4));
    // Pages counted with consent keep the identifiers they came with.
    page("203.0.113.7", "Firefox/140", false).await;
    page("203.0.113.7", "Firefox/140", false).await;
    assert_eq!(distinct(&stored().await), (5, 6));
    // Search engines are answered politely and not counted.
    let robot = page("203.0.113.9", "Googlebot/2.1", true).await;
    assert_eq!(robot["ignored"], true);
    assert_eq!(stored().await.len(), 8);

    // Nothing kept can be turned back into an address: only today's key exists,
    // and neither the address nor the browser name is written down.
    let salts: i64 = sqlx::query_scalar("SELECT count(*) FROM visitor_salts")
        .fetch_one(&h.store.pg)
        .await
        .unwrap();
    assert_eq!(salts, 1);
    let kept: String = sqlx::query_scalar("SELECT (SELECT string_agg(v::text,' ') FROM cookieless_visits v)||(SELECT string_agg(payload::text,' ') FROM event_outbox)")
        .fetch_one(&h.store.pg)
        .await
        .unwrap();
    assert!(!kept.contains("203.0.113") && !kept.contains("Firefox/140"));
    sqlx::query("UPDATE visitor_salts SET day=day-1")
        .execute(&h.store.pg)
        .await
        .unwrap();
    sqlx::query("UPDATE cookieless_visits SET last_seen=now()-interval '2 hours'")
        .execute(&h.store.pg)
        .await
        .unwrap();
    click_server::cookieless::prune(&h.store).await.unwrap();
    let left: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM visitor_salts)+(SELECT count(*) FROM cookieless_visits)",
    )
    .fetch_one(&h.store.pg)
    .await
    .unwrap();
    assert_eq!(left, 0);
    h.finish().await;
}

#[tokio::test]
#[ignore = "requires development PostgreSQL and ClickHouse"]
async fn closed_sign_ups_leave_only_the_operator_a_way_in() {
    let h = Harness::configured(|config| config.signups = false).await;
    let c = h.client();
    let refused = h
        .post(&c, "/v1/auth/register")
        .json(&json!({"email":"stranger@test.example","password":"correct-horse-battery-staple","organization":"Studio"}))
        .send()
        .await
        .unwrap();
    assert_eq!(refused.status(), StatusCode::FORBIDDEN);
    let users: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&h.store.pg)
        .await
        .unwrap();
    assert_eq!(users, 0);
    let text = |path: &'static str| {
        let request = c.get(format!("{}{path}", h.base));
        async move { request.send().await.unwrap().text().await.unwrap() }
    };
    assert!(text("/signup").await.contains("Sign-ups are closed"));
    for path in ["/", "/signin"] {
        assert!(!text(path).await.contains("/signup"), "{path}");
    }
    assert!(text("/").await.contains("https://pro.vuuut.com/"));

    let link = click_server::owner_security::access_link(&h.store, &h.base, "Owner@Test.Example")
        .await
        .unwrap();
    let token = link
        .strip_prefix(&format!("{}/owner/account/reset#", h.base))
        .unwrap();
    let sign_in = |password: &'static str| {
        h.post(&c, "/owner/auth/login")
            .form(&[("email", "owner@test.example"), ("password", password)])
            .send()
    };
    // The account exists but has no password until the link is used.
    assert_ne!(sign_in("!").await.unwrap().status(), StatusCode::SEE_OTHER);
    let set = |password: &'static str| {
        h.post(&c, "/owner/account/reset")
            .form(&[("token", token), ("password", password)])
            .send()
    };
    assert_eq!(
        set("a-password-chosen-by-the-owner")
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    assert_eq!(
        set("a-second-use-of-the-same-link").await.unwrap().status(),
        StatusCode::BAD_REQUEST
    );
    let signed = sign_in("a-password-chosen-by-the-owner").await.unwrap();
    assert_eq!(signed.status(), StatusCode::SEE_OTHER);
    assert_eq!(signed.headers()["location"], "/owner/dashboard");
    // A newer link cancels the one before it.
    let first = click_server::owner_security::access_link(&h.store, &h.base, "owner@test.example")
        .await
        .unwrap();
    click_server::owner_security::access_link(&h.store, &h.base, "owner@test.example")
        .await
        .unwrap();
    let old = first.rsplit('#').next().unwrap().to_owned();
    assert_eq!(
        h.post(&c, "/owner/account/reset")
            .form(&[
                ("token", old.as_str()),
                ("password", "never-accepted-password")
            ])
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::BAD_REQUEST
    );
    h.finish().await;
}

#[tokio::test]
#[ignore = "requires development PostgreSQL and ClickHouse"]
async fn our_own_servers_have_room_for_every_site_they_host() {
    let h = Harness::configured(|config| {
        config.trusted_proxies = vec!["127.0.0.1/32".parse().unwrap()];
        config.platform_addresses = vec!["198.51.100.20/32".parse().unwrap()];
    })
    .await;
    let c = h.client();
    let ask = |address: &'static str| {
        let request = c
            .get(format!("{}/tracker.js", h.base))
            .header("X-Forwarded-For", address);
        async move { request.send().await.unwrap().status() }
    };
    for _ in 0..600 {
        assert_eq!(ask("203.0.113.40").await, StatusCode::OK);
        assert_eq!(ask("198.51.100.20").await, StatusCode::OK);
    }
    assert_eq!(ask("203.0.113.40").await, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(ask("198.51.100.20").await, StatusCode::OK);
    h.finish().await;
}

#[tokio::test]
#[ignore = "requires development PostgreSQL and ClickHouse"]
async fn a_page_with_a_bangla_address_has_one_readable_report() {
    let h = Harness::new().await;
    let c = h.client();
    platform(&h, false).await;
    let origin = "https://khobor.sites.example.com";
    let site = provision(&h, &c, "khobor", 1, origin, "pro").await;
    let id = site["website_id"].as_str().unwrap();
    let status = c
        .post(format!("{}/native/v1/websites/{id}/connect", h.base))
        .bearer_auth(site["integration_key"].as_str().unwrap())
        .json(&json!({"issuer":format!("{origin}/vuuut/api/admin/"),"jwks":jwks()}))
        .send()
        .await
        .unwrap()
        .status();
    assert_eq!(status, StatusCode::OK);
    // A browser reports the address encoded, with and without the last slash.
    let events: Vec<Value> = [
        "%E0%A6%96%E0%A6%AC%E0%A6%B0/",
        "%e0%a6%96%e0%a6%ac%e0%a6%b0",
    ]
    .iter()
    .map(|page| {
        json!({"event_id":uuid::Uuid::new_v4(),"session_id":uuid::Uuid::new_v4(),
                   "name":"pageview","url":format!("{origin}/{page}")})
    })
    .collect();
    let status = c
        .post(format!(
            "{}/v1/collect/{}",
            h.base,
            site["collection_id"].as_str().unwrap()
        ))
        .header("origin", origin)
        .json(&json!({"cookieless":true,"events":events}))
        .send()
        .await
        .unwrap()
        .status();
    assert_eq!(status, StatusCode::ACCEPTED);
    h.store.drain_once().await.unwrap();

    let token = click_server::auth::secret();
    sqlx::query("INSERT INTO native_sessions(token_hash,website_id,generation,expires_at) SELECT $1,website_id,generation,now()+interval '1 minute' FROM native_connections WHERE website_id=$2::uuid")
        .bind(click_core::digest(&token))
        .bind(id)
        .execute(&h.store.pg)
        .await
        .unwrap();
    for asked in ["/খবর/", "/%E0%A6%96%E0%A6%AC%E0%A6%B0/"] {
        let report: Value = c
            .get(format!("{}/v1/websites/{id}/native-report", h.base))
            .query(&[("days", "7"), ("metric", "content"), ("path", asked)])
            .bearer_auth(&token)
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(report["page"]["pageviews"], 2, "{asked}");
        assert_eq!(report["page"]["visitors"], 1, "{asked}");
        assert_eq!(report["stats"][0]["label"], "/খবর/", "{asked}");
        assert_eq!(report["stats"].as_array().unwrap().len(), 1, "{asked}");
    }
    h.finish().await;
}
