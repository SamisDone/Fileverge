"""Outlines the "Fileverge" wordmark from Inter Tight SemiBold into branding/wordmark.json.

Run once, or again only if the wordmark's font, weight or tracking changes:

    python branding/outline_wordmark.py path/to/InterTight[wght].ttf

The font is Inter Tight (SIL Open Font License 1.1), https://github.com/google/fonts/tree/main/ofl/intertight.
The result is plain outline data, so building the logo never needs the font installed.
"""

import json
import sys
from pathlib import Path

from fontTools.pens.basePen import BasePen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

TEXT = "Fileverge"
WEIGHT = 600
TRACKING = -0.02  # em, as in the concept sheets
CURVE_STEPS = 12  # line segments per quadratic curve in the flattened contours


class FlattenPen(BasePen):
    """Collects contours as point lists, with quadratic curves flattened to short lines."""

    def __init__(self, glyph_set):
        super().__init__(glyph_set)
        self.contours = []
        self.current = None

    def _moveTo(self, pt):
        self.current = [pt]

    def _lineTo(self, pt):
        self.current.append(pt)

    def _qCurveToOne(self, p1, p2):
        p0 = self.current[-1]
        for i in range(1, CURVE_STEPS + 1):
            t = i / CURVE_STEPS
            a, b, c = (1 - t) ** 2, 2 * (1 - t) * t, t * t
            self.current.append((a * p0[0] + b * p1[0] + c * p2[0], a * p0[1] + b * p1[1] + c * p2[1]))

    def _curveToOne(self, p1, p2, p3):
        p0 = self.current[-1]
        for i in range(1, CURVE_STEPS + 1):
            t = i / CURVE_STEPS
            a, b, c, d = (1 - t) ** 3, 3 * (1 - t) ** 2 * t, 3 * (1 - t) * t * t, t**3
            self.current.append(
                (
                    a * p0[0] + b * p1[0] + c * p2[0] + d * p3[0],
                    a * p0[1] + b * p1[1] + c * p2[1] + d * p3[1],
                )
            )

    def _closePath(self):
        self.contours.append(self.current)
        self.current = None

    _endPath = _closePath


def kerning(font, left, right):
    """Pair adjustment from the font's GPOS 'kern' feature (pair positioning only)."""
    if "GPOS" not in font:
        return 0
    gpos = font["GPOS"].table
    lookups = set()
    for record in gpos.FeatureList.FeatureRecord:
        if record.FeatureTag == "kern":
            lookups.update(record.Feature.LookupListIndex)
    for index in sorted(lookups):
        lookup = gpos.LookupList.Lookup[index]
        for sub in lookup.SubTable:
            if lookup.LookupType == 9:
                sub = sub.ExtSubTable
            if getattr(sub, "LookupType", 2) != 2 or left not in sub.Coverage.glyphs:
                continue
            if sub.Format == 1:
                pairs = sub.PairSet[sub.Coverage.glyphs.index(left)].PairValueRecord
                for pair in pairs:
                    if pair.SecondGlyph == right:
                        return getattr(pair.Value1, "XAdvance", 0) or 0
            else:
                c1 = sub.ClassDef1.classDefs.get(left, 0)
                c2 = sub.ClassDef2.classDefs.get(right, 0)
                value = sub.Class1Record[c1].Class2Record[c2].Value1
                adjust = getattr(value, "XAdvance", 0) or 0
                if adjust:
                    return adjust
    return 0


def main(font_path):
    font = instantiateVariableFont(TTFont(font_path), {"wght": WEIGHT})
    glyph_set = font.getGlyphSet()
    cmap = font.getBestCmap()
    upm = font["head"].unitsPerEm
    names = [cmap[ord(c)] for c in TEXT]

    svg_pen = SVGPathPen(glyph_set, ntos=lambda n: f"{n:.1f}".rstrip("0").rstrip("."))
    contours = []
    x = 0
    for i, name in enumerate(names):
        # Font units have y up; the wordmark is stored with the baseline at y = 0 and y down.
        flip = (1, 0, 0, -1, x, 0)
        glyph_set[name].draw(TransformPen(svg_pen, flip))
        flat = FlattenPen(glyph_set)
        glyph_set[name].draw(flat)
        contours += [[[round(x + px, 2), round(-py, 2)] for px, py in c] for c in flat.contours]
        x += glyph_set[name].width
        if i + 1 < len(names):
            x += kerning(font, name, names[i + 1]) + TRACKING * upm

    os2 = font["OS/2"]
    data = {
        "text": TEXT,
        "font": f"Inter Tight, weight {WEIGHT}, tracking {TRACKING} em",
        "unitsPerEm": upm,
        "capHeight": os2.sCapHeight,
        "xHeight": os2.sxHeight,
        "descender": -font["hhea"].descent,
        "width": round(x, 2),
        "path": svg_pen.getCommands(),
        "contours": contours,
    }
    out = Path(__file__).with_name("wordmark.json")
    out.write_text(json.dumps(data, separators=(",", ":")) + "\n", encoding="utf-8", newline="\n")
    print(f"Wrote {out} ({len(contours)} contours, {x:.0f} units wide)")


if __name__ == "__main__":
    main(sys.argv[1])
