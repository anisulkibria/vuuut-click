# Changelog

## 2026-12-30

- Countries are shown by their full name instead of a two-letter code: in Click's own reports, in sessions, in revenue by country, and in the reports inside a site's dashboard. The breakdown API gives the name as `label` and the code as `code`.

## 2026-12-29 — Companion of Vuuut Pro

Fixed

- No current CMS could connect: Click only accepted staff assertions issued by `/ghost/api/admin/`, and the CMS signs as `/vuuut/api/admin/` since its rename. Both are accepted, also below a folder (`https://example.com/blog/…`).
- Without a cookie, every page counted as a new visitor and every visit as a bounce. The server now recognises a visitor within one day, with a random key that is deleted when the day ends. Nothing is stored in the browser.
- Custom domains already proved at the hosting platform needed a second DNS record at Click. A platform can be registered with `--trust-domains`.
- All sites of one server shared the request budget of a single visitor. `PLATFORM_ADDRESSES` lists such servers.
- The reports inside a site's dashboard were refused with "not found" for every CMS signing under its new address, because one query still asked for the old one.
- Pages with an address in Bangla, Arabic or another script had two entries, one of them unreadable (`/%E0%A6%…/`). They have one, written as people read it, and filters, funnels and page reports find it.
- The bounce rate in a site's dashboard is rounded to one decimal.
- Country-file updates could not be recorded, because the database refused the name of the check.
- Pages asked for a favicon that did not exist, and owner directories had the same heading twice.

Changed

- Countries work without an account: `GEOIP_SOURCE=dbip` fetches DB-IP's free file weekly and shows its credit, also in the reports inside a site's dashboard. MaxMind remains the alternative.
- `SIGNUPS=closed` for an installation that only serves one platform, and `click-server owner-link <email>` to make its owner without a mail service.
- The `pro` plan keeps two years of reports instead of 90 days, and sites of a platform get the full period of their plan.
- Crawlers and link previews that say what they are are no longer counted.
- The homepage and the wording of the dashboards are plainer; the homepage leads to Vuuut Pro while sign-ups are closed.
- `deploy/server` installs and updates Click on one Linux server without containers, with a nightly local backup.
- The suite that runs Click, the CMS and Vuuut Pro together works again with today's names of both.

## Priority 6 — release packaging (2026-11-10)

- Versioned npm/Rust SDK packages, TypeScript declarations and verified package consumers; browser/vitals license notices and install guides.
- Checksummed release/operator bundles, source/migration hashes, script SRI and optional pinned-key signatures with tamper rejection.
- Complete OpenAPI response contracts and route/live-response validation; restored API/security references plus customer/owner, migration and release runbooks.
- Fixed CI runner/toolchain configuration and added package/contract checks; prepared same-commit CI-gated, GitHub-attested draft releases and separate registry publish jobs.
- Remote rerun/publication and production acceptance still require the owner's commit/push and external configuration.

## 0.1.0 — unreleased

- Establish independent Rust workspace, durable analytics pipeline and Material 3 dashboard.
- Document architecture, inspected Ghost integration points and production release gates.
- Deliver `run.sh` with generated local secrets and automatic database startup/migrations.
- Add Rust-rendered authentication, setup, overview/audience/acquisition/content/events dashboards, theme switching and basic event-match goals.
- Add verified-origin browser collection, consent-aware 3.8 KiB tracker, MMDB enrichment, transactional outbox/usage and replay-safe ClickHouse aggregates.
- Verify real-stack outage/replay/isolation and browser consent/SPA/mobile workflows.
- Separate platform owner `/owner/signin` from customer `/signin`, with independent cookies, database-bound session audiences, owner grants and logout isolation.
- Add owner console with real platform totals and customer workspace listing; owner access requires an operator CLI grant.
- Share the Material 3 sidebar between customer and owner dashboards, including accessible navigation, profile, theme controls and separate logout actions.
- Add owner directories for workspaces, users, websites, subscriptions, event delivery and audit records with bounded pagination and current-page navigation.
- Add a public Rust-served homepage with responsive editorial design, product illustrations, features, setup steps, privacy information, FAQs and user login/signup links.
- Keep `/` accessible without redirects for anonymous visitors and authenticated user/owner sessions.
- Add isolated labeled demo data and distinct highlights for every customer report, including funnels, journeys, revenue and Web Vitals.
- Add multi-workspace/team/invitation/role and credential lifecycle, account verification/reset, privacy settings, exports and deletion workers.
- Add provider-neutral billing with Stripe signed webhooks and explicit local test mode; optional SMTP/private local mail delivery.
- Add ordered funnels, latest-instance Web Vitals, authoritative backend conversion events and multi-model net revenue attribution with typed Rust/TypeScript clients.
- Add owner workspace status, manual allowance and dead-letter controls with auditing.
- Preserve the full original brief and portable continuation instructions for a deliberate development pause.

## 2026-11-09 — Native integration (Priority 2)

- Add operator-scoped versioned native provisioning, verified domain/lifecycle/
  entitlement sync, replay-safe credential derivation and terminal erasure.
- Add pinned-key dedicated staff assertions and 60-second website-only read
  access; signed native event bodies, persistent source queues and revocation
  checks inside acceptance transactions.
- Wire sibling CMS private connection/settings, consent-aware tracker injection,
  native Admin reports, transactional facts and deduplicated invoice/refund
  handling; wire hosting reconciliation/status/controls and fresh restoration
  mappings with old-queue isolation and authoritative hosting disable policy.
- Add selected-post traffic, exact member/subscription/newsletter summaries and
  current CMS membership counts to native reports, with desktop/phone checks.
- Add Click migration 0010 and sibling additive migrations 0038–0039/0004–0005,
  typed Rust native SDK methods, OpenAPI/setup/security documentation and real
  cross-application/database/browser verification. See CONTINUE.md for evidence
  and the separate production release gates.


## 2026-11-09 — Analytics breadth (Priority 3)

- Add period/vital comparisons, rich content/acquisition/event/OS reports,
  provided-identity retention/cohorts and visitor/page-prefix funnels.
- Add opt-in visible-time/scroll telemetry with consent, visibility, SPA,
  bounded UTF-8 labels, retry ownership and beacon/batch coverage.
- Capture newsletter editions transactionally in CMS SQLite/MySQL and report
  send cohorts using scoped hashes; resolve titles locally in native Admin.
- Add revisioned campaign-cost records, provenance/coverage and currency-safe
  ROI/ROAS, additional revenue dimensions and typed SDK/OpenAPI contracts.
- Extend native reports, Owner cost entry and optional measurement preferences;
  refresh isolated demo data and document exact metric limits.
- Avoid redundant retention mutations across workers and redirect completed
  export submissions so refresh cannot enqueue another export.


## 2026-11-09 — Customer dashboard design

- Fix Events filter placement, use full-width details and keep goals above
  the long event list; add a bounded keyboard-scrollable table with sticky headers.
- Slightly increase customer panel/table/form typography across reports,
  advanced analytics, setup and workspace settings; correct goal action-cell layout.


## 2026-11-10 — Commercial validation (Priority 4)

- Persist exact checkout retries, provider-confirmed cancellation and safe
  entitlement/portal transitions; permit trusted Stripe billing redirects.
- Bound mail retry/expiry to its source link and add owner-only durable
  fulfillment status and audited valid dead-mail recovery.
- Add pinned catalog/mail/DNS preflight and isolated provider validation tools,
  including an independent owner recovery run and development recipient guard.
- Verify 47 backend checks, 11 browser scenarios, real Stripe test-clock
  failure/recovery/replay/cancellation and controlled-inbox account/owner mail.
  Record remaining portal/public deployment evidence in the commercial runbook.


## 2026-11-10 — Local operational gates (Priority 5)

- Add cluster-wide request budgets, report leases and coordinated backup barriers.
- Add private bounded metrics, OTLP and local dashboards/alert delivery.
- Add encrypted cross-store snapshots, isolated restore/replay and recovery timers.
- Add verified operator-tool pins, dependency/license/secret/runtime scans,
  non-root minimal runtime and Linux/private-CA checks.
- Add isolated1M resident and1M/10M/100M monthly-arrival validation profiles;
  preserve exact metering and report counts. Record external deployment gates.
