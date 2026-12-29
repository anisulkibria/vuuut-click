# Click on a Linux server, without containers

How click.vuuut.com runs: one Ubuntu or Debian machine that may already serve
other sites, a reverse proxy that terminates TLS, and three services of our own.

| Service | What it is | Listens on |
| --- | --- | --- |
| `postgresql` | The distribution's PostgreSQL 17 or newer: accounts, websites, the durable event queue | loopback |
| `vuuut-click-events` | A pinned ClickHouse, for this service alone: the events that reports read | loopback 8123, 9009 |
| `vuuut-click` | Click itself, web and workers in one process | loopback 8082 |

```sh
sudo deploy/server/install.sh https://click.example.com 203.0.113.10
```

The first argument is the public origin. The second is the address of the
hosting server whose sites report here (more than one: separate with commas);
it only raises the request budget of that address. Running it again is safe: it
keeps the data and `/etc/vuuut-click/click.env`, and builds and restarts what
changed. That also makes it the update command, after `git pull`.

Then:

1. Point the proxy at `127.0.0.1:8082`. It has to set `X-Forwarded-For` itself,
   replacing whatever the visitor sent. With Vuuut Pro on the same machine, add
   the host to `passthrough` in its `pro.json`:
   `"passthrough": {"click.example.com": 8082}`.
2. `sudo vuuut-click owner-link you@example.com` prints a link for choosing the
   owner password. It works once, for a day, and needs no mail service.
3. Register the hosting platform: see "Managed provisioning" in
   [docs/GHOST_INTEGRATION.md](../../docs/GHOST_INTEGRATION.md).

`sudo vuuut-click <command>` runs any command of the program with the
settings of the service. `journalctl -u vuuut-click` has the log.

## What the settings mean

`/etc/vuuut-click/click.env` is written once and readable by root only.

- `SIGNUPS=closed`: strangers cannot open an account. The sites of the hosting
  platform do not need one. Before opening it, configure mail in the owner
  console: a new account has to confirm its address.
- `GEOIP_SOURCE=dbip`: countries come from DB-IP's free file, fetched every week.
  Saving MaxMind credentials in the owner console replaces it.
- `ABUSE_HASH_KEY`, `CONNECTIONS_KEY`: random, made on this machine. Without the
  second, credentials saved in the owner console cannot be read again.
- `METRICS_BEARER_TOKEN`: random too, for a monitoring tool that wants to read
  `/internal/metrics`. Nobody gets in without it.

## Backups

`vuuut-click-backup.timer` writes one directory a night to
`/var/backups/vuuut-click` and keeps the last seven: PostgreSQL first, then the
events, then the settings. That order matters. An event that was still waiting
in the copy of the queue is delivered again after a restore and recognised as
the same event; the other way round it would be missing.

These copies are on the same disk. They help against a mistake, not against
losing the machine. For that, set up the encrypted off-machine backup in
[docs/OPERATIONS.md](../../docs/OPERATIONS.md) as well.

To restore the copy of one day, with `DAY` as the name of its directory:

```sh
sudo systemctl stop vuuut-click
sudo cat /var/backups/vuuut-click/DAY/control.dump | sudo -u postgres pg_restore --clean --if-exists -d vuuut_click
sudo cp -a /var/backups/vuuut-click/DAY/events /var/lib/vuuut-click-events/backups/restore
sudo chown -R vuuut-click-events: /var/lib/vuuut-click-events/backups/restore
sudo vuuut-click-events "DROP DATABASE click SYNC"
sudo vuuut-click-events "RESTORE DATABASE click FROM Disk('backups','restore')"
sudo systemctl start vuuut-click
```
