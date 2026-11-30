#!/usr/bin/env python3
# Spanish and French for the core texts (assets/inhalt/pesm/core/texts/en -> es, fr) with a local model over ollama.
# Every text keeps its placeholders ({verein}, {b.gruss}, %1 …) exactly, else it is asked again once and then left out
# (the game shows English for a missing text). Files that are already complete are skipped, so the run can be stopped.
# nice -n 19 python3 -I tools/uebersetzen.py [es|fr] [datei.json …]      log: names of texts left out, per file
import json, re, subprocess, sys, time, urllib.request
from pathlib import Path

DIR = Path(__file__).resolve().parent.parent / "assets/inhalt/pesm/core/texts"
MODELL = "hf.co/unsloth/Qwen3.8-27B-GGUF:UD-Q3_K_XL"
SPRACHE = {"es": "Spanish (Spain)", "fr": "French (France)"}
PLATZ = re.compile(r"\{[^}]*\}|%\d+")
BATCH = 20


def flach(v, pfad=(), out=None):
    out = {} if out is None else out
    if isinstance(v, dict):
        for k, w in v.items(): flach(w, pfad + (k,), out)
    elif isinstance(v, list):
        for i, w in enumerate(v): flach(w, pfad + (i,), out)
    elif isinstance(v, str) and v.strip():
        out[pfad] = v
    return out


def setzen(v, pfad, text):
    for k in pfad[:-1]: v = v[k]
    v[pfad[-1]] = text


def frage(sp, texte):
    # make way for test runs and builds: wait while cargo is running
    while subprocess.run(["pgrep", "-x", "cargo"], capture_output=True).returncode == 0: time.sleep(60)
    # texts numbered "1".."n" so the model never touches the real keys
    prompt = (f"Translate these texts of a football manager game from English into {SPRACHE[sp]}. Use natural football "
              "language as spoken by players, coaches and journalists in that country. Keep every placeholder in curly braces "
              "and every %1, %2 exactly as it is, untranslated, same count. Keep the tone and length. Answer only with a JSON "
              "object with the same numbers as keys.\n\n" + json.dumps(texte, ensure_ascii=False, indent=0))
    body = json.dumps({"model": MODELL, "messages": [{"role": "user", "content": prompt}], "format": "json", "stream": False,
                       "think": False, "options": {"temperature": 0.2, "num_ctx": 8192}}).encode()
    r = urllib.request.urlopen(urllib.request.Request("http://localhost:11434/api/chat", body, {"Content-Type": "application/json"}), timeout=900)
    try: return json.loads(json.loads(r.read())["message"]["content"])
    except (ValueError, KeyError): return {}


def gut(en, ue):
    return isinstance(ue, str) and ue.strip() and sorted(PLATZ.findall(en)) == sorted(PLATZ.findall(ue))


def datei(sp, name):
    en = json.loads((DIR / "en" / name).read_text())
    ziel = DIR / sp / name
    alt = flach(json.loads(ziel.read_text())) if ziel.exists() else {}
    offen = {p: t for p, t in flach(en).items() if p not in alt}
    if not offen: return 0, 0
    out = json.loads(json.dumps(en))  # same structure; untranslated texts become "" (the game then shows English)
    for p in flach(en): setzen(out, p, alt.get(p, ""))
    fehlt = []
    pfade = list(offen)
    for i in range(0, len(pfade), BATCH):
        stueck = pfade[i:i + BATCH]
        nr = {str(j + 1): offen[p] for j, p in enumerate(stueck)}
        ant = frage(sp, nr)
        nochmal = {k: v for k, v in nr.items() if not gut(v, ant.get(k))}
        if nochmal: ant.update({k: v for k, v in frage(sp, nochmal).items() if k in nochmal})
        for j, p in enumerate(stueck):
            u = ant.get(str(j + 1))
            if gut(offen[p], u): setzen(out, p, u.strip())
            else: fehlt.append(".".join(map(str, p)))
        ziel.write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n")  # after every batch: a stop loses little
    if fehlt: print(f"  {sp}/{name}: {len(fehlt)} left in English: {', '.join(fehlt[:5])}{' …' if len(fehlt) > 5 else ''}", flush=True)
    return len(offen), len(fehlt)


def main():
    sprachen = [a for a in sys.argv[1:] if a in SPRACHE] or list(SPRACHE)
    namen = [a for a in sys.argv[1:] if a.endswith(".json")] or sorted(p.name for p in (DIR / "en").glob("*.json"))
    for sp in sprachen:
        for n in namen:
            a, f = datei(sp, n)
            if a: print(f"{sp}/{n}: {a - f} of {a}", flush=True)


if __name__ == "__main__":
    main()
