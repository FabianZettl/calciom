#!/usr/bin/env python3
# Greek letters (U+0384-U+03CE) from Open Sans (SIL OFL) into the four Barlow fonts, scaled to Barlow's x-height, one weight heavier than the name (Barlow runs darker);
# every other character stays Barlow. Run again after replacing a Barlow file: python3 -I tools/schrift_griechisch.py [folder of Open Sans]
import sys
from pathlib import Path
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont

ZIEL = Path(__file__).resolve().parent.parent / "assets/fonts"
QUELLE = Path(sys.argv[1] if len(sys.argv) > 1 else "/usr/share/fonts/TTF")
PAARE = {"BarlowCondensed-ExtraBoldItalic": "OpenSans-CondensedExtraBoldItalic", "BarlowSemiCondensed-Medium": "OpenSans-CondensedSemiBold",
         "BarlowSemiCondensed-SemiBold": "OpenSans-CondensedBold", "BarlowCondensed-Bold": "OpenSans-CondensedExtraBold"}

for barlow, offen in PAARE.items():
    z, q = TTFont(ZIEL / f"{barlow}.ttf"), TTFont(QUELLE / f"{offen}.ttf")
    f = z["OS/2"].sxHeight / q["OS/2"].sxHeight
    formen, namen, neu = q.getGlyphSet(), q.getBestCmap(), {}
    for c in range(0x384, 0x3CF):
        if c not in namen: continue
        rec, pen = DecomposingRecordingPen(formen), TTGlyphPen(None)
        formen[namen[c]].draw(rec)
        rec.replay(TransformPen(pen, (f, 0, 0, f, 0, 0)))
        name, g = f"el.uni{c:04X}", pen.glyph()
        z["glyf"][name] = g
        g.recalcBounds(z["glyf"])
        z["hmtx"][name] = (round(formen[namen[c]].width * f), getattr(g, "xMin", 0))
        neu[c] = name
    for t in z["cmap"].tables:
        if t.isUnicode(): t.cmap.update(neu)
    assert {0x3AC, 0x3B1, 0x3C2, 0x3A9} <= neu.keys()
    z.save(ZIEL / f"{barlow}.ttf")
    print(barlow, len(neu), "Greek glyphs, scale", round(f, 3), "from", offen)
