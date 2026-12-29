#!/usr/bin/env bash
# One directory a night, the last seven kept. PostgreSQL before the events: see
# README.md for why the order matters.
set -euo pipefail
umask 077
day=$(date -u +%Y-%m-%dT%H%M%S)
# What an interrupted run left behind.
rm -rf /var/backups/vuuut-click/.unfinished /var/lib/vuuut-click-events/backups/nightly
install -d -m 700 /var/backups/vuuut-click/.unfinished
runuser -u postgres -- pg_dump -Fc vuuut_click > /var/backups/vuuut-click/.unfinished/control.dump
/usr/local/sbin/vuuut-click-events "BACKUP DATABASE click TO Disk('backups','nightly')" >/dev/null
mv /var/lib/vuuut-click-events/backups/nightly /var/backups/vuuut-click/.unfinished/events
cp /etc/vuuut-click/click.env /var/backups/vuuut-click/.unfinished/
mv /var/backups/vuuut-click/.unfinished "/var/backups/vuuut-click/$day"
# Only directories this script named, and never the seven newest.
find /var/backups/vuuut-click -mindepth 1 -maxdepth 1 -type d -name '20??-??-??T??????' | sort | head -n -7 |
  while read -r old; do find "$old" -delete; done
echo "Saved /var/backups/vuuut-click/$day"
