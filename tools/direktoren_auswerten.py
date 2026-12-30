#!/usr/bin/env python3
"""Reads the output of identitaet_messen::direktoren_messen: python3 -I tools/direktoren_auswerten.py <run.txt>…
Runs without directors take them from the first run that has them, so the same clubs are compared."""
import json, statistics as st, sys

codes = nat = None
def lade(p): return [json.loads(z[z.index("MESS ") + 5:]) for z in open(p, encoding="utf8") if "MESS {" in z]
laeufe = {p: lade(p) for p in sys.argv[1:]}
amt = next(([c["director"] for c in z["clubs"]] for r in laeufe.values() for z in r[:1] if any(c["director"] for c in z["clubs"])), None)
import pathlib, tomllib
R = pathlib.Path(__file__).resolve().parent.parent / "assets/regeln"
codes = tomllib.loads((R / "nationaltrainer.toml").read_text())["codes"]
nat = {int(k): v for k, v in json.loads((R / "nationen.json").read_text()).items() if k.isdigit()}
if amt: print("directors", {h: sum(1 for d in amt if d and d["herkunft"] == h) for h in ("Paket", "Liste", "Erfunden")})
m = lambda v: st.mean(v) if v else float("nan")
for p, r in laeufe.items():
    welt = [z for z in r if "clubs" in z]; zuege = [z for z in r if "move" in z]; tage = [z for z in r if "ms" in z]
    kl = welt[-1]["clubs"]; pros = [c["pros"] for i, c in enumerate(kl) if not c["second"] and i != welt[-1]["own"]]
    fest = [z["fee"] for z in zuege if z["fee"]]
    ovr = sorted(z["ovr"] for z in zuege); gut = 75
    tief = [z for z in zuege if z["age"] < 30 and z["ovr"] >= gut and z["lf"] - z["lt"] >= 4 and z["ovr"] > z["lt"] + 2]
    fe, zu = [t["ms"] for t in tage if t["window"]], [t["ms"] for t in tage if not t["window"]]
    print(f"\n{p}\n moves {len(zuege)}, paid {len(fest)}, fees {sum(fest)/1e6:.0f} M; squads {min(pros)}/{m(pros):.1f}/{max(pros)}; good to clearly weaker {len(tief)}; window day median {st.median(fe) if fe else 0:.0f} mean {m(fe):.0f} ms, other day median {st.median(zu) if zu else 0:.0f} mean {m(zu):.0f} ms")
    if amt:
        gruppen = {}
        lieb = [0, 0]; preis = {}
        for z in zuege:
            d = amt[z["to"]]
            if not d: continue
            a = sum(d["profil"]["alter"]) / 2
            gruppen.setdefault("wish <=22" if a <= 22 else "wish 22-25" if a <= 25 else "wish >25", []).append(z["age"])
            mk = [codes.get(c) for c in d["profil"]["maerkte"]]
            if mk: lieb[1] += 1; lieb[0] += z["land"] in mk or nat.get(z["nat"]) in mk
            if z["fee"] and z["value"] > 1e6: preis.setdefault("strong talks" if d["profil"]["werte"][6] >= 65 else "weak talks" if d["profil"]["werte"][6] <= 40 else "average", []).append(z["fee"] / z["value"])
        print("  age bought:", "; ".join(f"{k} {m(v):.1f} (n {len(v)})" for k, v in sorted(gruppen.items())), f"| favourite markets {lieb[0]}/{lieb[1]} = {lieb[0]/max(lieb[1],1):.0%} |", "; ".join(f"{k} pays {m(v):.2f} x value (n {len(v)})" for k, v in sorted(preis.items())))
    for name in ("Real Madrid", "Bayern"):
        i = next((i for i, c in enumerate(welt[0]["clubs"]) if name in c["n"] and not c["second"]), None)
        if i is not None: print(f"  rep {welt[0]['clubs'][i]['n']}:", " > ".join(f"{w['clubs'][i]['rep']:.1f}" for w in welt))
    ab = [i for i, c in enumerate(kl) if c["country"] == welt[0]["clubs"][i]["country"] and c["tier"] > welt[0]["clubs"][i]["tier"] >= 1]
    for i in sorted(ab, key=lambda i: -welt[0]["clubs"][i]["rep"])[:2]: print(f"  rep relegated {kl[i]['n']}:", " > ".join(f"{w['clubs'][i]['rep']:.1f}" for w in welt))
    for z in tief[:4]: print("   ", z["move"], z["age"], z["ovr"], welt[0]["clubs"][z["from"]]["n"], z["lf"], ">", welt[0]["clubs"][z["to"]]["n"], z["lt"])
