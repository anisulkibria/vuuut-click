#!/usr/bin/env bash
# Install or update Click on this machine. See README.md beside this file.
set -euo pipefail
umask 022
[[ $EUID -eq 0 ]] || { echo 'Run this as root.' >&2; exit 1; }
origin=${1:-}; platforms=${2:-}
here=$(cd "$(dirname "$0")" && pwd); repo=$(cd "$here/../.." && pwd)
random() { head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n'; }

if [[ ! -f /etc/vuuut-click/click.env ]]; then
  [[ $origin =~ ^https://[a-z0-9.-]+$ ]] || { echo 'Usage: install.sh https://click.example.com [platform-address[,address]]' >&2; exit 1; }
fi

# -- PostgreSQL ---------------------------------------------------------------
if ! command -v psql >/dev/null; then
  apt-get update -q
  DEBIAN_FRONTEND=noninteractive apt-get install -yq --no-install-recommends postgresql
fi
systemctl enable --now postgresql >/dev/null 2>&1
version=$(runuser -u postgres -- psql -Atc 'SHOW server_version_num')
(( version >= 170000 )) || { echo "Click needs PostgreSQL 17 or newer; this is $version." >&2; exit 1; }

# -- ClickHouse, pinned and ours alone ------------------------------------------
. "$here/clickhouse.version"
id vuuut-click-events >/dev/null 2>&1 || useradd --system --home-dir /var/lib/vuuut-click-events --shell /usr/sbin/nologin vuuut-click-events
install -d -o vuuut-click-events -g vuuut-click-events -m 700 /var/lib/vuuut-click-events /var/lib/vuuut-click-events/backups
install -d -m 755 /opt/vuuut-click /opt/vuuut-click/bin
if [[ ! -x /opt/vuuut-click/bin/clickhouse-$CLICKHOUSE_VERSION ]]; then
  case $(uname -m) in
    x86_64) asset=amd64; sum=$CLICKHOUSE_SHA512_AMD64 ;;
    aarch64) asset=arm64; sum=$CLICKHOUSE_SHA512_ARM64 ;;
    *) echo "No pinned ClickHouse for $(uname -m)." >&2; exit 1 ;;
  esac
  name=clickhouse-common-static-$CLICKHOUSE_VERSION
  curl -fsSL --retry 3 -o /opt/vuuut-click/clickhouse.tgz "https://packages.clickhouse.com/tgz/lts/$name-$asset.tgz"
  echo "$sum  /opt/vuuut-click/clickhouse.tgz" | sha512sum -c --quiet
  tar -xzf /opt/vuuut-click/clickhouse.tgz -O "$name/usr/bin/clickhouse" > /opt/vuuut-click/bin/clickhouse.part
  chmod 755 /opt/vuuut-click/bin/clickhouse.part
  mv /opt/vuuut-click/bin/clickhouse.part "/opt/vuuut-click/bin/clickhouse-$CLICKHOUSE_VERSION"
  rm -f /opt/vuuut-click/clickhouse.tgz
fi
ln -sfn "clickhouse-$CLICKHOUSE_VERSION" /opt/vuuut-click/bin/clickhouse

# -- settings, once ---------------------------------------------------------------
id vuuut-click >/dev/null 2>&1 || useradd --system --home-dir /var/lib/vuuut-click --shell /usr/sbin/nologin vuuut-click
install -d -o vuuut-click -g vuuut-click -m 700 /var/lib/vuuut-click /var/lib/vuuut-click/connections
install -d -m 755 /etc/vuuut-click
if [[ ! -f /etc/vuuut-click/click.env ]]; then
  control=$(random); analytics=$(random)
  runuser -u postgres -- psql -q -v ON_ERROR_STOP=1 <<SQL
SELECT 'CREATE ROLE vuuut_click LOGIN' WHERE NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname='vuuut_click') \gexec
ALTER ROLE vuuut_click PASSWORD '$control';
SELECT 'CREATE DATABASE vuuut_click OWNER vuuut_click' WHERE NOT EXISTS (SELECT 1 FROM pg_database WHERE datname='vuuut_click') \gexec
SQL
  (umask 077; cat > /etc/vuuut-click/click.env <<ENV
APP_ENV=production
BIND=127.0.0.1:8082
PUBLIC_URL=$origin
ALLOW_LOCALHOST=false
TRUSTED_PROXIES=127.0.0.1/32
PLATFORM_ADDRESSES=$platforms
SIGNUPS=closed
DATABASE_URL=postgres://vuuut_click:$control@127.0.0.1:5432/vuuut_click
CLICKHOUSE_URL=http://127.0.0.1:8123
CLICKHOUSE_USER=click
CLICKHOUSE_PASSWORD=$analytics
CLICKHOUSE_DATABASE=click
GEOIP_SOURCE=dbip
DISTRIBUTED_LIMITS=true
ABUSE_HASH_KEY=$(random)
CONNECTIONS_KEY=$(random)
METRICS_BEARER_TOKEN=$(random)
CONNECTIONS_DATA_DIR=/var/lib/vuuut-click/connections
RUST_LOG=click_server=info,tower_http=info
ENV
  )
fi
password=$(sed -n 's/^CLICKHOUSE_PASSWORD=//p' /etc/vuuut-click/click.env)
digest=$(printf %s "$password" | sha256sum | cut -d' ' -f1)
install -o root -g vuuut-click-events -m 640 /dev/null /etc/vuuut-click/events.xml
sed "s/@PASSWORD_SHA256@/$digest/" "$here/clickhouse.xml" > /etc/vuuut-click/events.xml

# -- the program ---------------------------------------------------------------------
if [[ -n ${CLICK_BINARY:-} ]]; then
  built=$CLICK_BINARY
else
  export PATH="$HOME/.cargo/bin:$PATH"
  command -v cargo >/dev/null || { echo 'Install Rust (https://rustup.rs) or pass CLICK_BINARY=/path/to/click-server.' >&2; exit 1; }
  (cd "$repo" && CARGO_TARGET_DIR=/opt/vuuut-click/build cargo build --release --locked -p click-server)
  built=/opt/vuuut-click/build/release/click-server
fi
new=/opt/vuuut-click/bin/click-server-$(sha256sum "$built" | cut -c1-16)
[[ -x $new ]] || install -m 755 "$built" "$new"
# `-e`: on the first install there is no program before this one.
previous=$(readlink -e /opt/vuuut-click/bin/click-server || true)

# -- services -------------------------------------------------------------------------
install -m 755 "$here/vuuut-click" "$here/vuuut-click-events" /usr/local/sbin/
install -m 755 "$here/backup.sh" /opt/vuuut-click/bin/backup.sh
install -d -m 700 /var/backups/vuuut-click
install -m 644 "$here"/*.service "$here"/*.timer /etc/systemd/system/
systemctl daemon-reload
systemctl enable vuuut-click-events >/dev/null 2>&1
systemctl restart vuuut-click-events
for _ in $(seq 60); do vuuut-click-events 'SELECT 1' >/dev/null 2>&1 && break; sleep 1; done
vuuut-click-events 'CREATE DATABASE IF NOT EXISTS click'
if [[ -n $previous && $previous != "$new" ]]; then /opt/vuuut-click/bin/backup.sh; fi
ln -sfn "$(basename "$new")" /opt/vuuut-click/bin/click-server
systemctl enable vuuut-click vuuut-click-backup.timer >/dev/null 2>&1
systemctl start vuuut-click-backup.timer
systemctl restart vuuut-click
host=$(sed -n 's#^PUBLIC_URL=https://##p' /etc/vuuut-click/click.env)
for _ in $(seq 90); do
  if curl -fsS -H "Host: $host" http://127.0.0.1:8082/readyz >/dev/null 2>&1; then
    echo 'Click is running.'
    # The program before this one stays, to go back to.
    [[ -z $previous || $previous == "$new" ]] || echo "Before it: $previous"
    exit 0
  fi
  sleep 1
done
journalctl -u vuuut-click -n 30 --no-pager >&2
[[ -z $previous || $previous == "$new" ]] || echo "It did not become ready. The program before it is $previous; changes to the databases are not undone." >&2
exit 1
