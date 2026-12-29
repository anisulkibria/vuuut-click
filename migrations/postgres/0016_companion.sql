-- A hosting platform that proves domain ownership itself (Vuuut Pro does this
-- before a domain can serve a site) need not ask its customers to prove it a
-- second time. Off by default: it lets the platform vouch for any origin.
ALTER TABLE native_platforms ADD COLUMN trusts_domains boolean NOT NULL DEFAULT false;

-- Counting without storing anything in the browser. A visitor is a keyed hash
-- of website, address and browser name under a random key that exists for one
-- UTC day. Yesterday's key is deleted, so yesterday's hashes cannot be
-- recomputed from anything the server still holds.
CREATE TABLE visitor_salts (
 day date PRIMARY KEY,
 salt bytea NOT NULL CHECK(length(salt)=32)
);
-- The visit a cookieless visitor is in: a random identifier, kept for
-- 30 minutes after the last page. No address or browser name is stored.
CREATE TABLE cookieless_visits (
 website_id uuid NOT NULL REFERENCES websites ON DELETE CASCADE,
 visitor text NOT NULL CHECK(length(visitor)=64),
 session_id uuid NOT NULL,
 last_seen timestamptz NOT NULL DEFAULT now(),
 PRIMARY KEY(website_id,visitor)
);
CREATE INDEX cookieless_visits_expiry ON cookieless_visits(last_seen);

-- The country file's own updates were recorded under a name this list did not
-- allow, so every record was refused and the owner console never showed them.
ALTER TABLE maintenance_checks DROP CONSTRAINT maintenance_checks_name_check;
ALTER TABLE maintenance_checks ADD CONSTRAINT maintenance_checks_name_check
 CHECK(name IN ('deletion','exports','mail','retention','countries'));

-- A Vuuut site keeps its own visitor history for good, so handing its counting
-- to a service that forgets after 90 days would quietly shorten its reports.
-- The larger plan keeps two years. A website's own choice stays as it is; the
-- maintenance worker applies whichever of the two is shorter.
ALTER TABLE websites DROP CONSTRAINT websites_retention_days_check;
ALTER TABLE websites ADD CONSTRAINT websites_retention_days_check
 CHECK(retention_days BETWEEN 7 AND 730);
UPDATE plans SET retention_days=730 WHERE id='pro';
UPDATE websites w SET retention_days=p.retention_days
 FROM integration_mappings m, subscriptions s JOIN plans p ON p.id=s.plan_id
 WHERE m.website_id=w.id AND s.organization_id=w.organization_id;
