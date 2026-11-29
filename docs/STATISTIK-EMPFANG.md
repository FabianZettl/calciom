# Receiver for the opt-in statistics (draft, not live)

CalcioM sends statistics only when the player switches them on (Settings › Save & career, off by default) and only
while `STATISTIK_ZIEL` in `src/bericht.rs` holds an address. It is empty, so nothing leaves any computer today.

## What a client sends (once a day at most)

```json
{"version": "v0.7.1", "os": "windows", "fl27": true, "features": ["medien", "manager"]}
```

No id, no name, no career, no club. `fl27` = FL27 was started from CalcioM since the last send.

## Proposal: Cloudflare Worker + D1 (`tools/statistik-empfang/worker.js`)

- Cost: free tier (100,000 requests a day, 5 GB D1), no server to maintain.
- Stores only counters per day (`2026-11-29 | os | windows | 412`), never the request: no IP, no headers, no raw rows.
  Worker logs stay off (Observability not enabled).
- Unknown feature names and long strings are dropped, so nobody can write free text into the table.
- GDPR: no personal data is stored. The IP address is processed only in transit to answer the request (Art. 6(1)(f),
  legitimate interest, opt-in on top). Cloudflare is certified under the EU-US Data Privacy Framework; their DPA is
  part of the terms. A short privacy note goes into the README (done) and the release notes.
- Alternative fully in the EU: the same 20 lines as a small script on a Hetzner VPS (from ~4 € a month, Germany),
  web server access log switched off.

## Going live (only after Fabian's yes)

1. `npx wrangler d1 create calciom-statistik`, run the schema line from the top of `worker.js`.
2. `npx wrangler deploy` with the D1 binding `DB`.
3. Put the Worker's URL into `STATISTIK_ZIEL`, adjust the test `statistik_nur_das_genannte`, release.
4. Reading: `npx wrangler d1 execute calciom-statistik --command "SELECT * FROM zaehler ORDER BY tag DESC"`.
