use anyhow::{bail, Context, Result};
use ipnet::IpNet;
use std::{env, path::PathBuf};
use url::Url;

#[derive(Clone)]
pub struct Config {
    pub bind: String,
    pub public_url: String,
    pub database_url: String,
    pub clickhouse_url: String,
    pub clickhouse_user: String,
    pub clickhouse_password: String,
    pub clickhouse_database: String,
    pub geoip_path: Option<PathBuf>,
    pub trusted_proxies: Vec<IpNet>,
    pub allow_localhost: bool,
    pub secure_cookie: bool,
    pub require_geoip: bool,
    /// Fetch DB-IP's free country file, which needs no account, unless MaxMind
    /// credentials are saved in the owner console.
    pub free_countries: bool,
    /// Whether a stranger may open an account. Off for an installation that
    /// only serves the sites of one hosting platform, and wherever no mail
    /// service exists to verify an address with.
    pub signups: bool,
    /// Servers of our own hosting. Every CMS on such a machine reaches us from
    /// one address, so the per-visitor request budget does not fit them.
    pub platform_addresses: Vec<IpNet>,
}
fn networks(name: &'static str) -> Result<Vec<IpNet>> {
    env::var(name)
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            // One address on its own is a network of one.
            s.parse::<IpNet>()
                .or_else(|_| s.parse::<std::net::IpAddr>().map(IpNet::from))
        })
        .collect::<std::result::Result<_, _>>()
        .with_context(|| format!("{name} takes addresses and CIDR networks"))
}
impl Config {
    pub fn from_env() -> Result<Self> {
        let public_url = env::var("PUBLIC_URL").unwrap_or_else(|_| "http://localhost:8082".into());
        let url = Url::parse(&public_url).context("PUBLIC_URL")?;
        if !matches!(url.scheme(), "https" | "http")
            || url.path() != "/"
            || url.query().is_some()
            || url.fragment().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            bail!("PUBLIC_URL must be an HTTP(S) origin");
        }
        let production = env::var("APP_ENV").is_ok_and(|s| s == "production");
        let allow_localhost = env::var("ALLOW_LOCALHOST").is_ok_and(|s| s == "true");
        if production && (url.scheme() != "https" || allow_localhost) {
            bail!("Production requires HTTPS and ALLOW_LOCALHOST=false");
        }
        let config = Self {
            bind: env::var("BIND").unwrap_or_else(|_| "127.0.0.1:8082".into()),
            public_url: url.origin().ascii_serialization(),
            database_url: env::var("DATABASE_URL").context("DATABASE_URL is required")?,
            clickhouse_url: env::var("CLICKHOUSE_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:8123".into()),
            clickhouse_user: env::var("CLICKHOUSE_USER").unwrap_or_else(|_| "click".into()),
            clickhouse_password: env::var("CLICKHOUSE_PASSWORD")
                .context("CLICKHOUSE_PASSWORD is required")?,
            clickhouse_database: env::var("CLICKHOUSE_DATABASE").unwrap_or_else(|_| "click".into()),
            geoip_path: env::var_os("GEOIP_PATH")
                .filter(|s| !s.is_empty())
                .map(PathBuf::from),
            trusted_proxies: networks("TRUSTED_PROXIES")?,
            allow_localhost,
            secure_cookie: url.scheme() == "https",
            require_geoip: production || env::var("REQUIRE_GEOIP").is_ok_and(|s| s == "true"),
            free_countries: match env::var("GEOIP_SOURCE").as_deref() {
                Ok("dbip") => true,
                Ok("") | Err(_) => false,
                _ => bail!("GEOIP_SOURCE must be dbip or unset"),
            },
            signups: match env::var("SIGNUPS").as_deref() {
                Ok("open") | Err(_) => true,
                Ok("closed") => false,
                _ => bail!("SIGNUPS must be open or closed"),
            },
            platform_addresses: networks("PLATFORM_ADDRESSES")?,
        };
        if config
            .platform_addresses
            .iter()
            .any(|net| net.prefix_len() == 0)
        {
            bail!("PLATFORM_ADDRESSES must name your own servers, never /0");
        }
        if production
            && (config.trusted_proxies.is_empty()
                || config
                    .trusted_proxies
                    .iter()
                    .any(|net| net.prefix_len() == 0))
        {
            bail!("Production requires exact trusted reverse-proxy CIDRs, never /0");
        }

        Ok(config)
    }
}
