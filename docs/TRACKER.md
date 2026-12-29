# Browser tracker

The server and dashboard are Rust. Only the browser SDK uses TypeScript/JavaScript. Checked-in bundles mean running the app requires no Node server or frontend compilation. Rebuild with `npm ci && npm run check && npm run build`. CDN/IIFE bundle is served at `/tracker.js`; ESM bundle is `tracker/dist/index.js`. Npm publishing/package signing remains a release task.

```html
<script defer src="https://analytics.example/tracker.js"
  data-website="vc_PUBLIC_COLLECTION_ID" data-consent="required"></script>
```

Call `window.vuuutClick.consent(true)` after your consent manager approves analytics. Call `.consent(false)` to clear the in-memory queue and SDK storage. Events recorded before withdrawal cannot be recalled by this call. `.track('newsletter_signup')` records a custom event. Never put personal data in event names or campaign labels. `.flush()` submits pending batches; `.destroy()` removes listeners. Explicit anonymous mode (`data-consent="anonymous"`) stores nothing in the browser and needs no approval: see [Counting without a cookie](#counting-without-a-cookie). Required-consent mode keeps session IDs in sessionStorage with 30-minute inactivity timeout. Optional `data-identity="persistent"` after consent uses first-party localStorage with 90-day expiry. Cross-tab shared-session/returning-user interpretation is limited and must be explained to customers.

SPA pushState/replaceState/popstate navigation is tracked when pathname changes. Hash/query-only changes are intentionally ignored. Only UTM source, medium, campaign labels are collected; no arbitrary query/form values. Referrers become origins before sending and hosts in storage. SDK respects Do Not Track and GPC, including after initialization. 2-second batching, stable UUID event IDs, 5 bounded retries, 100-event memory queue and best-effort beacon support. Terminal failures warn without logging payloads; navigation/beacon delivery is best effort and cannot guarantee browser/network delivery before durable acceptance. Backend acceptance is durable.

HTML, Ghost themes, WordPress, Shopify and Webflow can paste the script before `</head>` using their HTML/code injection mechanism. React/Next, Vue/Nuxt can load it once in the root layout with their script mechanism; do not remount a tracker on every component render. Consent must still be wired explicitly. For module clients, import `createTracker` from the ESM build and pass `{endpoint:'https://analytics.example/v1/collect/vc_...',consent:'required'}`. Native Vuuut/Vuuut-pro setup is documented separately in GHOST_INTEGRATION.md.

A first-party proxy must forward the exact collection route, preserve the site's Origin and only set forwarding headers at an explicitly trusted proxy. Never reflect arbitrary collection origins or forward account cookies. Country lookup uses the actual peer unless the proxy network is allowlisted.

## Counting without a cookie

With `data-consent="anonymous"` the tracker writes no cookie and no browser
storage, and each batch says so with `"cookieless": true`. The server then
decides which visitor and which visit a page belongs to, and ignores the
session and visitor IDs in the batch:

- A visitor is an HMAC of the website, the address and the browser name, keyed
  with a random value that is made for one UTC day and deleted when it ends.
- A visit is a random ID that lasts until 30 minutes pass without a page.
- The address and the browser name are used for this and for the country, and
  are not written to either database.

So visitors, visits and bounces are right within a day, and nobody can be
followed to the next day or to another website. Two people behind one address
with the same browser count as one. Returning-visitor and cohort reports need
the consent mode with `data-identity="persistent"` and stay empty for these
visitors. Do Not Track and Global Privacy Control are respected in both modes.

Browsers that announce themselves as a bot, crawler, spider or link preview are
answered normally and not counted, in either mode.

## Optional Web Vitals and backend conversion identity

Load `/vitals.js` with defer immediately after the base tracker. The optional MIT-licensed web-vitals addon measures LCP, INP, CLS, FCP and TTFB when supported; the base tracker remains dependency-free. Consent/DNT/GPC settings apply. Reports use the latest value per metric instance, so CLS/INP updates do not inflate sample counts. The addon captures the path at measurement initialization. Metric occurrence times use milliseconds with a monotonic per-page event clock for ordered funnels.

`window.vuuutClick.identity()` returns the consented random session_id/visitor_id (null when disallowed, and always null in anonymous mode, where the browser holds no identity). If needed, carry them through your own server transaction to correlate authorized backend conversion events. Never include an integration key in browser scripts. Server TypeScript API client: `tracker/src/api.ts`, bundled ESM `tracker/dist/api.js`; Rust client: `crates/click-sdk`. Call backendEvent with a stable external_id for retries. Publishing versioned SDK packages is still pending.

## Optional engagement

Add `data-engagement="true"` to the script, or `engagement: true` to
`createTracker`. It is off by default. After consent, the tracker records
`web_engagement` with visible-document milliseconds and maximum scroll percent;
it never reads page text or form values. Visible time is emitted about every
15 seconds and at page transitions/visibility changes, bounded to 30 seconds
per event. Hidden time is excluded; SPA time belongs to the path being left.
These events consume the normal event allowance. Reports show observed time
and measured-session coverage, with unavailable values for unmeasured pages.

For returning-browser/cohort reports, use `data-identity="persistent"` only
with required consent. Without it, session-only and legacy identity coverage
are shown separately. Persistent identifiers are random browser identifiers,
never CMS member IDs. Consent withdrawal clears SDK storage and pending events;
it cannot undo a request already sent. UTM labels are limited to 120 UTF-8
bytes and stripped of control characters. Batches remain below 60 KB, retain
IDs/timestamps on retry and keep in-flight events separate from pagehide beacons.
The base IIFE is currently 5,480 bytes uncompressed.
