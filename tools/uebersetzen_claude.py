#!/usr/bin/env python3
# Every text of the app into another language (Italian first) with a cheap Claude model (Haiku), from English:
#   ui      assets/texte/ui.en.json                    -> ui.<sp>.json
#   eigen   assets/texte/<name>.en.json (6 files)       -> <name>.<sp>.json
#   kern    assets/inhalt/pesm/core/texts/en/*.json     -> texts/<sp>/*.json (de.json also gets texts/en/nachtrag.json)
# Placeholders ({verein}, {b.gruss}, %1 …), line breaks and <tags> stay exactly; a text that breaks them is asked again
# once, then left empty (the game shows English). Resumable: what is translated stays, the file is written after every
# batch. tools/uebersetzen_<sp>.quelle.json keeps a fingerprint of the English source of every translated text, so a
# later run translates only new or changed English texts.
#
#   python3 -I tools/uebersetzen_claude.py it --schaetzen        how many texts and what it would cost, no model call
#   python3 -I tools/uebersetzen_claude.py it --probe            40 texts from each part into tools/probe_<sp>.json
#   python3 -I tools/uebersetzen_claude.py it [ui|eigen|kern] [datei.json …]
# Model access: ANTHROPIC_API_KEY (or an `ant auth login` profile) -> Claude API; otherwise the installed `claude` CLI
# (`claude -p`, runs on the Claude plan). --weg api|cli forces one.
import concurrent.futures as cf, hashlib, json, os, re, shutil, subprocess, sys, threading, time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TEXTE, KERN = ROOT / "assets/texte", ROOT / "assets/inhalt/pesm/core/texts"
NACHTRAG = ROOT / "assets/inhalt/texts/en/nachtrag.json"
EIGEN = ["mensch", "presse", "spielerprofil", "farm", "handbuch", "handbuch_texte", "geschichten", "storys"]
MODELL = "claude-haiku-5-5"
PREIS_EIN, PREIS_AUS = 0.10, 0.50  # $ per million tokens (prompt under 100k tokens)
SPRACHE = {"it": "Italian (Italy)", "es": "Spanish (Spain)", "fr": "French (France)", "el": "Greek (Greece)", "pt": "Brazilian Portuguese (Brazil)"}
STIL = {
    "it": "Write the way Italian football is talked about on Sky Sport Italia, in La Gazzetta dello Sport and in the "
          "dressing room. The interface speaks to the user with 'tu'. Players and staff address the manager as 'Mister'.",
    "es": "Write the way football is talked about in Spain (Marca, AS, the dressing room). The interface uses 'tú'.",
    "fr": "Write the way football is talked about in France (L'Équipe, the dressing room). The interface uses 'vous'.",
    "el": "Write the way football is talked about in Greece (Gazzetta.gr, SDNA, the dressing room), modern demotic Greek "
          "with correct accents. The interface speaks to the user in the polite plural. Players and staff address the "
          "manager as 'Κόουτς'. Never leave English words that have a usual Greek football word.",
    "pt": "Write the way football is talked about in Brazil (Globo Esporte, ge.globo, the dressing room), Brazilian "
          "Portuguese, never European Portuguese. The interface speaks to the user as 'você'. Players and staff address "
          "the manager as 'professor'.",
}
# football words with one fixed rendering, so the same thing has the same name on every page
GLOSSAR = {
    "it": {
        "squad": "rosa", "manager / head coach": "allenatore", "coaching staff": "staff tecnico", "board": "dirigenza",
        "chairman / president": "presidente", "sporting director": "direttore sportivo", "scout": "osservatore",
        "agent": "procuratore", "transfer market": "calciomercato", "transfer window": "sessione di mercato",
        "transfer fee": "costo del cartellino", "loan": "prestito", "loan with option to buy": "prestito con diritto di riscatto",
        "release clause": "clausola rescissoria", "wages": "ingaggio", "contract": "contratto", "free agent": "svincolato",
        "youth academy": "settore giovanile", "youth team": "Primavera", "reserve / B team": "seconda squadra",
        "first team": "prima squadra", "league": "campionato", "table / standings": "classifica", "matchday": "giornata",
        "fixture / match": "partita", "friendly": "amichevole", "cup": "coppa", "promotion": "promozione",
        "relegation": "retrocessione", "goalkeeper": "portiere", "defender": "difensore", "centre-back": "difensore centrale",
        "full-back": "terzino", "midfielder": "centrocampista", "winger": "ala", "striker": "attaccante", "captain": "capitano",
        "dressing room": "spogliatoio", "training": "allenamento", "pre-season": "preparazione estiva", "injury": "infortunio",
        "suspension": "squalifica", "booking / yellow card": "ammonizione", "sending-off / red card": "espulsione",
        "clean sheet": "porta inviolata", "penalty": "rigore", "set piece": "calcio piazzato", "formation": "modulo",
        "tactics": "tattica", "counter-attack": "contropiede", "possession": "possesso palla", "form": "forma",
        "morale": "morale", "press conference": "conferenza stampa", "fans": "tifosi", "derby": "derby",
        "rating (OVR)": "valutazione (OVR)", "budget": "budget",
    },
    "el": {
        "squad": "ρόστερ", "manager / head coach": "προπονητής", "assistant coach": "βοηθός προπονητή", "board": "διοίκηση",
        "chairman / president": "πρόεδρος", "sporting director": "αθλητικός διευθυντής", "scout": "σκάουτερ",
        "agent": "μάνατζερ", "transfer market": "αγορά μεταγραφών", "transfer window": "μεταγραφική περίοδος",
        "transfer fee": "ποσό μεταγραφής", "loan": "δανεισμός", "release clause": "ρήτρα αποδέσμευσης", "wage": "μισθός",
        "contract": "συμβόλαιο", "free agent": "ελεύθερος", "youth academy": "ακαδημία", "first team": "πρώτη ομάδα",
        "league": "πρωτάθλημα", "table / standings": "βαθμολογία", "matchday": "αγωνιστική", "fixture / match": "αγώνας",
        "friendly": "φιλικό", "cup": "κύπελλο", "promotion": "άνοδος", "relegation": "υποβιβασμός",
        "goalkeeper": "τερματοφύλακας", "defender": "αμυντικός", "midfielder": "μέσος", "winger": "εξτρέμ",
        "striker": "επιθετικός", "captain": "αρχηγός", "dressing room": "αποδυτήρια", "training": "προπόνηση",
        "injury": "τραυματισμός", "suspension": "τιμωρία", "yellow card": "κίτρινη κάρτα", "red card": "κόκκινη κάρτα",
        "penalty": "πέναλτι", "formation": "σχηματισμός", "tactics": "τακτική", "form": "φόρμα", "morale": "ηθικό",
        "press conference": "συνέντευξη Τύπου", "fans": "οπαδοί", "derby": "ντέρμπι", "budget": "μπάτζετ", "club": "σύλλογος",
        "season": "σεζόν", "hub": "κέντρο ελέγχου", "inbox": "εισερχόμενα", "settings": "ρυθμίσεις", "sold out": "εξαντλημένα",
    },
    "pt": {
        "squad": "elenco", "manager / head coach": "técnico", "board": "diretoria", "matchday": "rodada",
        "table / standings": "classificação", "friendly": "amistoso", "transfer window": "janela de transferências",
        "loan": "empréstimo", "youth academy": "categorias de base", "dressing room": "vestiário", "fans": "torcida",
        "goalkeeper": "goleiro", "rating (OVR)": "overall",
    },
}
BEISPIEL = {"it": ", e.g. Impostazioni, Display, Attivatore", "el": ", e.g. Ρυθμίσεις, Οθόνη", "pt": ", e.g. Configurações, Tela"}
KEEP = ("Keep unchanged: CalcioM, FL27, Football Life, sider, LivePatch, OVR and other abbreviations of ratings or "
        "positions, names of people, clubs, stadiums and competitions (Champions League, Serie A …).")
PLATZ = re.compile(r"\{[^}]*\}|%\d+|%[sd]|<[^>]+>|\n")
ZEICHEN, ANZAHL = 3500, 40  # one request: at most so many English characters and texts


def flach(v, pfad=(), out=None):
    out = {} if out is None else out
    if isinstance(v, dict):
        for k, w in v.items():
            if not (isinstance(k, str) and k.startswith("_")): flach(w, pfad + (k,), out)
    elif isinstance(v, list):
        for i, w in enumerate(v): flach(w, pfad + (i,), out)
    elif isinstance(v, str) and v.strip():
        out[pfad] = v
    return out


def setzen(v, pfad, text):
    for k in pfad[:-1]: v = v[k]
    v[pfad[-1]] = text


def gut(en, ue):
    if not isinstance(ue, str) or not ue.strip(): return False
    if sorted(PLATZ.findall(en)) != sorted(PLATZ.findall(ue)): return False
    return len(ue) <= 4 * len(en) + 20


def fp(t): return hashlib.sha1(t.encode()).hexdigest()[:12]


class Ziel:
    """One target file: English texts in, translations out (same structure as English, gaps stay "")."""
    def __init__(self, teil, name, en, ziel, flach_ziel=False):
        self.teil, self.name, self.en, self.ziel, self.flach_ziel = teil, name, en, ziel, flach_ziel
        self.texte = flach(en)
        alt = json.loads(ziel.read_text()) if ziel.exists() else {}
        # matched by dotted key: older es/fr files hold some lists and plural groups as flat "a.b.0" keys
        punkt = {".".join(map(str, q)): t for q, t in flach(alt).items()}
        self.alt = {q: punkt[k] for q in self.texte if (k := ".".join(map(str, q))) in punkt}

    def offen(self, quelle):
        return {p: t for p, t in self.texte.items()
                if not self.alt.get(p, "").strip() or quelle.get(self.schl(p), fp(t)) != fp(t)}

    def schl(self, p): return f"{self.teil}/{self.name}:" + ".".join(map(str, p))

    def schreiben(self):
        out = json.loads(json.dumps(self.en))
        for p in self.texte: setzen(out, p, self.alt.get(p, ""))
        if self.flach_ziel: out = {k: v for k, v in out.items() if not k.startswith("_")}
        self.ziel.parent.mkdir(exist_ok=True)
        tmp = self.ziel.with_suffix(".tmp")
        tmp.write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n")
        tmp.replace(self.ziel)


def ziele(sp, teile, namen):
    z = []
    if "ui" in teile:
        z.append(Ziel("ui", "ui.json", json.loads((TEXTE / "ui.en.json").read_text()), TEXTE / f"ui.{sp}.json", True))
    if "eigen" in teile:
        for n in EIGEN:
            z.append(Ziel("eigen", n, json.loads((TEXTE / f"{n}.en.json").read_text()), TEXTE / f"{n}.{sp}.json"))
    if "kern" in teile:
        for f in sorted((KERN / "en").glob("*.json")):
            en = json.loads(f.read_text())
            if f.name == "de.json" and NACHTRAG.exists():  # keys the original has only in German (singular/plural)
                # as dotted top-level keys, the way the game flattens them (an English string may sit on the bare key)
                n = {".".join(map(str, p)): t for p, t in flach(json.loads(NACHTRAG.read_text())).items()}
                en = {**en, **{k: t for k, t in n.items() if k not in en}}
            z.append(Ziel("kern", f.name, en, KERN / sp / f.name))
    return [x for x in z if not namen or x.name in namen]


def prompt(sp):
    g = "\n".join(f"- {e} = {i}" for e, i in GLOSSAR.get(sp, {}).items())
    return (f"You translate the texts of CalcioM, a football manager game, from English into {SPRACHE[sp]}. "
            f"{STIL.get(sp, '')} Use natural football language, never a word-for-word translation. Keep tone, register "
            f"and roughly the length. {KEEP}\n"
            "Every placeholder stays exactly as it is, untranslated, the same number of times: anything in curly braces "
            "like {verein} or {b.gruss}, %1 %2 …, <tags>, and line breaks. A placeholder may stand for a name, a number "
            "or a whole sentence; build the sentence around it. The key next to each text tells where it appears.\n"
            f"Short interface labels (buttons, field names, menu entries) use the usual software wording of that language{BEISPIEL.get(sp, '')}; "
            "%1 can be a count, check the key and context.\n"
            f"Use these words:\n{g}\n"
            "Answer only with one JSON object: the same numbers as keys, the translation as value.")


class Modell:
    def __init__(self, weg):
        self.weg, self.ein, self.aus, self.lock = weg, 0, 0, threading.Lock()
        if weg == "api":
            import anthropic
            self.client = anthropic.Anthropic(max_retries=6)

    def frage(self, system, daten):
        nutzer = json.dumps(daten, ensure_ascii=False, indent=0)
        for versuch in range(3):
            try:
                text = self._api(system, nutzer, list(daten)) if self.weg == "api" else self._cli(system, nutzer)
                m = re.search(r"\{.*\}", text, re.S)
                # Haiku sometimes echoes the {"key", "text"} object instead of the bare string
                return {k: (v.get("text") if isinstance(v, dict) else v) for k, v in json.loads(m.group(0)).items()} if m else {}
            except (ValueError, subprocess.SubprocessError, OSError) as e:
                print(f"  retry ({e.__class__.__name__})", flush=True)
                time.sleep(5 * (versuch + 1))
        return {}

    def _api(self, system, nutzer, nummern):
        r = self.client.messages.create(
            model=MODELL, max_tokens=16000, system=system, messages=[{"role": "user", "content": nutzer}],
            thinking={"type": "disabled"}, output_config={"effort": "low", "format": {"type": "json_schema", "schema": {
                "type": "object", "properties": {n: {"type": "string"} for n in nummern},
                "required": nummern, "additionalProperties": False}}})
        with self.lock: self.ein += r.usage.input_tokens; self.aus += r.usage.output_tokens
        return next((b.text for b in r.content if b.type == "text"), "")

    def _cli(self, system, nutzer):
        r = subprocess.run(["claude", "-p", "--model", MODELL, "--output-format", "json", "--tools", "",
                            "--system-prompt", system, "--no-session-persistence",
                            # no MCP servers, skills or user settings: without these every call carries ~270k tokens of context
                            "--strict-mcp-config", "--disable-slash-commands", "--setting-sources", ""],
                           input=nutzer, capture_output=True, text=True, timeout=600)
        if r.returncode != 0: raise subprocess.SubprocessError(r.stderr[-300:])
        a = json.loads(r.stdout)
        u = a.get("usage", {})
        with self.lock:
            self.ein += u.get("input_tokens", 0) + u.get("cache_read_input_tokens", 0) + u.get("cache_creation_input_tokens", 0)
            self.aus += u.get("output_tokens", 0)
        return a.get("result", "")


def stuecke(offen):
    st, cur, n = [], [], 0
    for p, t in offen.items():
        if cur and (n + len(t) > ZEICHEN or len(cur) >= ANZAHL): st.append(cur); cur, n = [], 0
        cur.append(p); n += len(t)
    if cur: st.append(cur)
    return st


def uebersetzen(modell, system, z, stueck, quelle, lock):
    nr = {str(j + 1): {"key": z.schl(p).split(":", 1)[1], "text": z.texte[p]} for j, p in enumerate(stueck)}
    ant = modell.frage(system, nr)
    nochmal = {k: v for k, v in nr.items() if not gut(v["text"], ant.get(k))}
    if nochmal: ant.update({k: v for k, v in modell.frage(system, nochmal).items() if k in nochmal})
    fehlt = []
    with lock:
        for j, p in enumerate(stueck):
            u = ant.get(str(j + 1))
            if gut(z.texte[p], u):
                z.alt[p] = u.strip("\t "); quelle[z.schl(p)] = fp(z.texte[p])
            else: fehlt.append(".".join(map(str, p)))
        z.schreiben()
    return fehlt


def main():
    a = sys.argv[1:]
    sp = next((x for x in a if x in SPRACHE), "it")
    teile = [x for x in a if x in ("ui", "eigen", "kern")] or ["ui", "eigen", "kern"]
    namen = [x for x in a if x.endswith(".json")]
    weg = a[a.index("--weg") + 1] if "--weg" in a else ("api" if os.environ.get("ANTHROPIC_API_KEY") else "cli")
    qdatei = ROOT / f"tools/uebersetzen_{sp}.quelle.json"
    quelle = json.loads(qdatei.read_text()) if qdatei.exists() else {}
    alle = ziele(sp, teile, namen)
    arbeit = [(z, s) for z in alle for s in stuecke(z.offen(quelle))]
    zeichen = sum(len(z.texte[p]) for z, s in arbeit for p in s)
    texte = sum(len(s) for _, s in arbeit)
    system = prompt(sp)
    # English ~3.8 characters per token; the answer runs ~1.4x the English tokens; each request repeats the instructions
    ein = zeichen / 3.8 * 1.25 + len(arbeit) * len(system) / 3.8
    aus = zeichen / 3.8 * 1.4
    print(f"{sp}: {texte} texts open in {len({z.name for z, _ in arbeit})} files, {zeichen:,} characters, {len(arbeit)} requests; "
          f"about {ein / 1e6:.2f}M tokens in, {aus / 1e6:.2f}M out, ≈ ${ein / 1e6 * PREIS_EIN + aus / 1e6 * PREIS_AUS:.2f} "
          f"with {MODELL} (retries add a little)", flush=True)
    if "--schaetzen" in a or not arbeit: return
    if weg == "cli" and not shutil.which("claude"): sys.exit("neither ANTHROPIC_API_KEY nor the claude CLI is there")
    modell, lock = Modell(weg), threading.Lock()
    if "--probe" in a:  # a sample to judge the quality before the full run; nothing is written into the game files
        probe = {}
        for teil in ("ui", "eigen", "kern"):
            wahl = [(z, p) for z, s in arbeit if z.teil == teil for p in s][::97][:40]
            for z, p in wahl:
                probe[z.schl(p)] = {"en": z.texte[p]}
            ant = modell.frage(system, {str(i + 1): {"key": z.schl(p).split(":", 1)[1], "text": z.texte[p]} for i, (z, p) in enumerate(wahl)})
            for i, (z, p) in enumerate(wahl): probe[z.schl(p)][sp] = ant.get(str(i + 1), "")
        (ROOT / f"tools/probe_{sp}.json").write_text(json.dumps(probe, ensure_ascii=False, indent=1) + "\n")
        print(f"sample: tools/probe_{sp}.json, {modell.ein:,} tokens in, {modell.aus:,} out")
        return
    fehlt, fertig, t0 = [], 0, time.time()
    with cf.ThreadPoolExecutor(8 if weg == "api" else 4) as ex:
        futs = {ex.submit(uebersetzen, modell, system, z, s, quelle, lock): (z, s) for z, s in arbeit}
        for f in cf.as_completed(futs):
            z, s = futs[f]
            fehlt += [f"{z.teil}/{z.name}:{k}" for k in f.result()]
            fertig += 1
            if fertig % 10 == 0 or fertig == len(arbeit):
                with lock: qdatei.write_text(json.dumps(quelle, ensure_ascii=False, indent=0, sort_keys=True) + "\n")
                print(f"  {fertig}/{len(arbeit)} requests, {time.time() - t0:.0f}s, {modell.ein:,} tokens in, {modell.aus:,} out", flush=True)
    print(f"done: {texte - len(fehlt)} of {texte} texts; {modell.ein:,} tokens in, {modell.aus:,} out "
          f"(≈ ${modell.ein / 1e6 * PREIS_EIN + modell.aus / 1e6 * PREIS_AUS:.2f} at API prices)")
    if fehlt:
        (ROOT / f"tools/uebersetzen_{sp}.fehlt.txt").write_text("\n".join(fehlt) + "\n")
        print(f"{len(fehlt)} left in English, list: tools/uebersetzen_{sp}.fehlt.txt (run again to retry them)")


if __name__ == "__main__":
    main()
