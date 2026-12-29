//! Counting visitors without a cookie, storage or a lasting identifier.
//!
//! The browser sends no usable identifier in this mode, so counting its page
//! loads would make every page a new visitor and every visit a bounce. The
//! server instead derives one from the website, the address and the browser
//! name, keyed with a random value that lasts one UTC day and is then deleted.
//!
//! That makes the count right within a day and deliberately blind across days:
//! the same reader tomorrow is a different number, on another website is a
//! different number, and after midnight nothing left on the server can link a
//! number back to an address. The address and the browser name are never
//! written anywhere.
use crate::{ApiError, AppResult};
use click_core::CleanEvent;
use click_store::{Store, Website};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::{
    net::IpAddr,
    sync::{Arc, Mutex},
};
use uuid::Uuid;

type Day = (chrono::NaiveDate, [u8; 32]);
/// Today's key, kept in memory so that it is one read a day, not one a page.
#[derive(Clone, Default)]
pub struct Salt(Arc<Mutex<Option<Day>>>);

impl Salt {
    async fn today(&self, store: &Store) -> AppResult<[u8; 32]> {
        let day = chrono::Utc::now().date_naive();
        if let Some((held, salt)) = *self.0.lock().expect("salt lock") {
            if held == day {
                return Ok(salt);
            }
        }
        let fresh = hex::decode(crate::auth::secret()).map_err(ApiError::internal)?;
        let mut tx = store.pg.begin().await?;
        // Every replica has to agree, so the first insert of the day wins.
        sqlx::query("INSERT INTO visitor_salts(day,salt) VALUES($1,$2) ON CONFLICT DO NOTHING")
            .bind(day)
            .bind(&fresh)
            .execute(&mut *tx)
            .await?;
        let salt: Vec<u8> = sqlx::query_scalar("SELECT salt FROM visitor_salts WHERE day=$1")
            .bind(day)
            .fetch_one(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM visitor_salts WHERE day<$1")
            .bind(day)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        let salt: [u8; 32] = salt
            .try_into()
            .map_err(|_| ApiError::internal("visitor salt has the wrong length"))?;
        *self.0.lock().expect("salt lock") = Some((day, salt));
        Ok(salt)
    }
}

/// One day's number for a reader of one website.
fn visitor(salt: &[u8; 32], website: Uuid, ip: IpAddr, agent: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(salt).expect("HMAC key");
    mac.update(website.as_bytes());
    mac.update(ip.to_string().as_bytes());
    // An address never contains a line break, so the two cannot run together.
    mac.update(b"\n");
    mac.update(agent.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// Give a batch its visitor and its visit, replacing what the browser sent.
pub async fn identify(
    salt: &Salt,
    store: &Store,
    site: &Website,
    ip: IpAddr,
    agent: &str,
    events: &mut [CleanEvent],
) -> AppResult<()> {
    let visitor = visitor(&salt.today(store).await?, site.id, ip, agent);
    let session: Uuid = sqlx::query_scalar(
        "INSERT INTO cookieless_visits(website_id,visitor,session_id) VALUES($1,$2,$3)
         ON CONFLICT(website_id,visitor) DO UPDATE SET
           session_id=CASE WHEN cookieless_visits.last_seen<now()-interval '30 minutes'
                           THEN EXCLUDED.session_id ELSE cookieless_visits.session_id END,
           last_seen=now()
         RETURNING session_id",
    )
    .bind(site.id)
    .bind(&visitor)
    .bind(Uuid::new_v4())
    .fetch_one(&store.pg)
    .await?;
    let session = click_core::digest(&format!("{}:{session}", site.id));
    for event in events {
        event.visitor_id.clone_from(&visitor);
        event.session_id.clone_from(&session);
        // Not a lasting identifier, so it stays out of the returning-visitor
        // and weekly reports, which need one.
        event.visitor_mode = "session".into();
    }
    Ok(())
}

/// Forget finished visits and any key that has outlived its day.
pub async fn prune(store: &Store) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM cookieless_visits WHERE last_seen<now()-interval '1 hour'")
        .execute(&store.pg)
        .await?;
    sqlx::query("DELETE FROM visitor_salts WHERE day<(now() AT TIME ZONE 'UTC')::date")
        .execute(&store.pg)
        .await?;
    Ok(())
}

/// Search engines, link previews and monitors announce themselves. They are
/// not readers, and a site's own search indexing should not look like an
/// audience.
pub fn automated(agent: &str) -> bool {
    // Cubot makes telephones, and their readers are people.
    let agent = agent.to_ascii_lowercase().replace("cubot", "");
    ["bot", "crawler", "spider", "preview"]
        .iter()
        .any(|word| agent.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_visitor_is_one_reader_of_one_site_on_one_day() {
        let (site, ip) = (Uuid::new_v4(), "203.0.113.7".parse().unwrap());
        let today = visitor(&[1; 32], site, ip, "Firefox/140");
        assert_eq!(today.len(), 64);
        assert_eq!(today, visitor(&[1; 32], site, ip, "Firefox/140"));
        assert_ne!(today, visitor(&[2; 32], site, ip, "Firefox/140"));
        assert_ne!(today, visitor(&[1; 32], Uuid::new_v4(), ip, "Firefox/140"));
        assert_ne!(today, visitor(&[1; 32], site, ip, "Chrome/140"));
        assert_ne!(
            today,
            visitor(
                &[1; 32],
                site,
                "203.0.113.8".parse().unwrap(),
                "Firefox/140"
            )
        );
    }
    #[test]
    fn machines_that_name_themselves_are_not_readers() {
        for agent in [
            "Mozilla/5.0 (compatible; Googlebot/2.1)",
            "AhrefsSiteAudit/6.1 (crawler)",
            "Baiduspider",
            "WhatsApp LinkPreview",
        ] {
            assert!(automated(agent), "{agent}");
        }
        for agent in [
            "Mozilla/5.0 (iPhone; CPU iPhone OS 19_0 like Mac OS X) Safari/605.1.15",
            "Mozilla/5.0 (X11; Linux x86_64) HeadlessChrome/141.0",
            "Mozilla/5.0 (Linux; Android 14; CUBOT KINGKONG) Chrome/141.0 Mobile",
            "",
        ] {
            assert!(!automated(agent), "{agent}");
        }
    }
}
