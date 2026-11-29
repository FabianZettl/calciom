// Receiver for CalcioM's opt-in statistics (draft, NOT deployed). Cloudflare Worker + D1.
// Stores only daily counters, never the request itself: no IP, no headers, no raw rows, no cookies.
// Schema (once): CREATE TABLE zaehler (tag TEXT, schluessel TEXT, wert TEXT, anzahl INTEGER, PRIMARY KEY (tag, schluessel, wert));
const ERLAUBT = new Set(["privat", "sponsoren", "medien", "feiern", "skilltree", "gespraeche", "manager"]);
const kurz = (s) => String(s).slice(0, 24).replace(/[^\w.\-]/g, "");

export default {
  async fetch(req, env) {
    if (req.method !== "POST") return new Response("CalcioM statistics", { status: 200 });
    let d;
    try { d = await req.json(); } catch { return new Response("bad", { status: 400 }); }
    const tag = new Date().toISOString().slice(0, 10);
    const paare = [["version", kurz(d.version)], ["os", kurz(d.os)], ["fl27", d.fl27 === true ? "ja" : "nein"]];
    for (const f of Array.isArray(d.features) ? d.features : []) if (ERLAUBT.has(f)) paare.push(["feature", f]);
    const st = env.DB.prepare("INSERT INTO zaehler VALUES (?1, ?2, ?3, 1) ON CONFLICT DO UPDATE SET anzahl = anzahl + 1");
    await env.DB.batch(paare.map(([k, w]) => st.bind(tag, k, w)));
    return new Response(null, { status: 204 });
  },
};
