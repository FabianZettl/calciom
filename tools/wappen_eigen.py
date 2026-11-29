#!/usr/bin/env python3
# Own crests in the club's colours instead of the original logos: one 256 px PNG per club of the built-in world
# (assets/world.json) in assets/wappen_eigen/<id>.png. Shape, field pattern and emblem follow from the club id, the
# colours from the original crest when assets/wappen has one (only its two main colours are taken), else from world.json.
# python3 -I tools/wappen_eigen.py            (writes all)      python3 -I tools/wappen_eigen.py 101 100  (only these)
import json, math, sys, tomllib, zlib
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets/wappen_eigen"
S = 4 * 256  # drawn at 4x, scaled down for smooth edges
FONT = ImageFont.truetype(str(ROOT / "assets/fonts/BarlowCondensed-ExtraBoldItalic.ttf"), 300)
SKIP = tomllib.loads((ROOT / "assets/regeln/namen.toml").read_text())["kurzname_ueberspringen"]


def kurz(name):
    # same rule as world.rs short_name: first word that is not skipped, three letters
    w = [x for x in name.split() if x not in SKIP and x[:1].isalpha()]
    return "".join(c for c in (w[0] if w else name) if c.isalpha())[:3].upper()


def hell(c):
    return 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]


def farben_aus_wappen(p):
    # the two most used clearly different colours of the original crest, ignoring transparency
    im = Image.open(p).convert("RGBA").resize((64, 64))
    zahl = {}
    for r, g, b, a in im.get_flattened_data():
        if a < 200: continue
        k = (r // 24 * 24, g // 24 * 24, b // 24 * 24)
        zahl[k] = zahl.get(k, 0) + 1
    reihe = sorted(zahl, key=zahl.get, reverse=True)
    if not reihe: return None
    # main colour: the most used clearly coloured one, not near white or black
    bunt = [c for c in reihe if max(c) - min(c) > 60 and 40 < hell(c) < 200] or reihe
    c1 = bunt[0]
    c2 = next((c for c in reihe if sum(abs(a - b) for a, b in zip(c, c1)) > 160), None)
    return c1, c2


def zweite(c1):
    return (250, 248, 240) if hell(c1) < 150 else (22, 26, 34)


def dunkler(c, f=0.55):
    return tuple(int(x * f) for x in c)


def form(k):
    # outline polygons of four shapes on the S x S canvas
    m = S // 2
    if k == 0:  # classic heater shield
        return [(m - 380, 150), (m + 380, 150), (m + 380, 520), (m + 250, 760), (m, 900), (m - 250, 760), (m - 380, 520)]
    if k == 1:  # pointed shield with a notched top
        return [(m - 360, 170), (m - 120, 170), (m, 110), (m + 120, 170), (m + 360, 170), (m + 360, 560), (m, 910), (m - 360, 560)]
    if k == 2:  # rounded square badge
        return None
    return [(m - 330, 140), (m + 330, 140), (m + 400, 300), (m + 330, 700), (m, 900), (m - 330, 700), (m - 400, 300)]  # baroque


def wappen(cid, name, c1, c2):
    rnd = zlib.crc32(f"{cid}:{name}".encode())
    k_form, k_feld, k_zeichen = rnd % 4, (rnd // 4) % 6, (rnd // 24) % 4
    im = Image.new("RGBA", (S, S))
    maske = Image.new("L", (S, S))
    dm = ImageDraw.Draw(maske)
    pg = form(k_form)
    if pg: dm.polygon(pg, fill=255)
    else: dm.rounded_rectangle((150, 150, S - 150, S - 150), 150, fill=255)
    feld = Image.new("RGBA", (S, S), c1 + (255,))
    df = ImageDraw.Draw(feld)
    if k_feld == 1:  # vertical stripes
        for x in range(150, S, 180): df.rectangle((x, 0, x + 90, S), fill=c2)
    elif k_feld == 2:  # halves
        df.rectangle((S // 2, 0, S, S), fill=c2)
    elif k_feld == 3:  # chevron
        df.polygon([(0, 700), (S // 2, 380), (S, 700), (S, 820), (S // 2, 500), (0, 820)], fill=c2)
    elif k_feld == 4:  # sash
        df.polygon([(0, 200), (200, 0), (S, S - 200), (S - 200, S)], fill=c2)
    elif k_feld == 5:  # hoops
        for y in range(200, S, 220): df.rectangle((0, y, S, y + 100), fill=c2)
    # rim: dark ring of the main colour, then the field inside
    rand = Image.new("RGBA", (S, S), dunkler(c1, 0.45) + (255,))
    im.paste(rand, (0, 0), maske)
    innen = maske.resize((S - 70, S - 70))
    inner = Image.new("L", (S, S)); inner.paste(innen, (35, 35))
    im.paste(feld, (0, 0), inner)
    d = ImageDraw.Draw(im)
    # band with the short name, in the colour that reads on it
    band = c2 if k_feld == 0 else dunkler(c1, 0.5)
    schrift = (250, 248, 240) if hell(band) < 150 else (22, 26, 34)
    d.rectangle((150, 430, S - 150, 650), fill=band)
    t = kurz(name)
    b = d.textbbox((0, 0), t, font=FONT)
    d.text(((S - (b[2] - b[0])) / 2 - b[0], 540 - (b[1] + b[3]) / 2), t, font=FONT, fill=schrift)
    # emblem above the band: star, ball, crown bars or none
    m, y = S // 2, 300
    if k_zeichen == 0:
        pts = [(m + (90 if i % 2 == 0 else 38) * math.cos(math.radians(-90 + 36 * i)), y + (90 if i % 2 == 0 else 38) * math.sin(math.radians(-90 + 36 * i))) for i in range(10)]
        d.polygon(pts, fill=schrift, outline=band, width=14)
    elif k_zeichen == 1:
        d.ellipse((m - 80, y - 80, m + 80, y + 80), fill=schrift, outline=band, width=14)
        d.regular_polygon((m, y, 34), 5, fill=band)
    elif k_zeichen == 2:
        for dx in (-110, 0, 110): d.rectangle((m + dx - 30, y - 70, m + dx + 30, y + 60), fill=schrift, outline=band, width=12)
    # clip to the shape so stripes do not leave it
    aus = Image.new("RGBA", (S, S))
    aus.paste(im, (0, 0), maske)
    # 64-colour palette keeps the 800 files small (the originals are palette PNGs too)
    return aus.resize((256, 256), Image.LANCZOS).quantize(64, method=Image.Quantize.FASTOCTREE)


def main(nur):
    OUT.mkdir(exist_ok=True)
    welt = json.loads((ROOT / "assets/world.json").read_text())
    n = 0
    for t in welt["teams"]:
        if nur and str(t["id"]) not in nur: continue
        f = t.get("color", zlib.crc32(t["name"].encode()) & 0x7f7f7f)  # no colour: a darker one from the name
        c1 = ((f >> 16) & 255, (f >> 8) & 255, f & 255)
        c2 = None
        orig = ROOT / f"assets/wappen/{t['id']}.png"
        if orig.exists():
            f = farben_aus_wappen(orig)
            if f: c1, c2 = f
        c2 = c2 or zweite(c1)
        wappen(t["id"], t["name"], c1, c2).save(OUT / f"{t['id']}.png", optimize=True)
        n += 1
    print(n, "crests in", OUT)


if __name__ == "__main__":
    main(set(sys.argv[1:]))
