"""Builds every Fileverge logo asset from the definitions below. The single source of truth.

    python branding/build.py

Writes:
  branding/svg/      symbol, wordmark and horizontal logo: colour on light, colour on dark,
                     monochrome; the app icon and the favicon
  branding/png/      PNG exports of the same
  src-tauri/icons/   the app icons the installers use (PNG sizes and a multi-size .ico)
  crates/engine/src/brand/, src/components/BrandMark.tsx
                     the mark as embedded in HTML reports and in the app's title bar

Needs Pillow and numpy. The wordmark outlines come from wordmark.json (see outline_wordmark.py), so the
font itself is not needed.
"""

import json
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
BRANDING = ROOT / "branding"

# The approved symbol (concept B, "mirrored trees"): two folder hierarchies reflected across a gap.
# On a 64-unit grid, each row is (indent from the outer edge, top). Rows are 10 tall; each side's
# bars end 2 units from the centre line, leaving a 4-unit gap.
GRID = 64
ROW_HEIGHT = 10
ROW_RADIUS = 2
CENTRE_GAP = 4
ROWS = [(0, 6), (8, 20), (16, 34), (8, 48)]  # root, child, grandchild, child
OUTER_MARGIN = 4

INK = "#15181c"
PAPER = "#f4f5f6"
GREEN = "#1e6b5a"  # on light backgrounds
GREEN_ON_DARK = "#5cbf9f"
WHITE = "#ffffff"

VARIANTS = {
    # name: (left colour, right colour, wordmark colour)
    "light": (INK, GREEN, INK),
    "dark": (PAPER, GREEN_ON_DARK, PAPER),
    "mono": (INK, INK, INK),
    "mono-white": (WHITE, WHITE, WHITE),
}

# App icon and favicon: the dark variant on an ink tile, so it reads on light and dark taskbars.
TILE = 1024
TILE_RADIUS = 228
TILE_SYMBOL_WIDTH = 0.6  # visible symbol width as a share of the tile

# Horizontal logo, in wordmark font units (1 em = unitsPerEm).
LOGO_SYMBOL_HEIGHT_EM = 0.96  # visible symbol height
LOGO_GAP_EM = 0.34


def bars():
    """Every bar of the symbol as (side, x, y, width, height) in grid units."""
    half = GRID / 2 - CENTRE_GAP / 2
    out = []
    for indent, top in ROWS:
        width = half - OUTER_MARGIN - indent
        out.append(("left", OUTER_MARGIN + indent, top, width, ROW_HEIGHT))
        out.append(("right", GRID / 2 + CENTRE_GAP / 2, top, width, ROW_HEIGHT))
    return out


def visible_box():
    xs = [x for _, x, *_ in bars()] + [x + w for _, x, _, w, _ in bars()]
    ys = [y for *_, y, _, _ in bars()] + [y + h for _, _, y, _, h in bars()]
    return min(xs), min(ys), max(xs), max(ys)


def fmt(n):
    return f"{n:.2f}".rstrip("0").rstrip(".")


def symbol_shapes(left, right, scale=1.0, dx=0.0, dy=0.0):
    groups = {"left": [], "right": []}
    for side, x, y, w, h in bars():
        groups[side].append(
            f'<rect x="{fmt(dx + x * scale)}" y="{fmt(dy + y * scale)}" width="{fmt(w * scale)}" '
            f'height="{fmt(h * scale)}" rx="{fmt(ROW_RADIUS * scale)}"/>'
        )
    return f'<g fill="{left}">{"".join(groups["left"])}</g><g fill="{right}">{"".join(groups["right"])}</g>'


def svg(view_box, body, title):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view_box}" role="img" aria-label="{title}">'
        f"<title>{title}</title>{body}</svg>\n"
    )


def load_wordmark():
    data = json.loads((BRANDING / "wordmark.json").read_text(encoding="utf-8"))
    xs = [p[0] for c in data["contours"] for p in c]
    ys = [p[1] for c in data["contours"] for p in c]
    data["ink"] = (min(xs), min(ys), max(xs), max(ys))
    return data


def logo_layout(wordmark):
    """Places the symbol left of the wordmark, centred on the capitals. Returns the symbol's
    scale and offset, the wordmark's x offset, and the overall ink box, in font units."""
    upm = wordmark["unitsPerEm"]
    vx0, vy0, vx1, vy1 = visible_box()
    scale = LOGO_SYMBOL_HEIGHT_EM * upm / (vy1 - vy0)
    centre_y = -wordmark["capHeight"] / 2
    sym_dx = -vx0 * scale
    sym_dy = centre_y - (vy0 + vy1) / 2 * scale
    ink_x0, ink_y0, ink_x1, ink_y1 = wordmark["ink"]
    word_dx = (vx1 - vx0) * scale + LOGO_GAP_EM * upm - ink_x0
    top = min(sym_dy + vy0 * scale, ink_y0)
    bottom = max(sym_dy + vy1 * scale, ink_y1)
    right = word_dx + ink_x1
    return scale, sym_dx, sym_dy, word_dx, (0.0, top, right, bottom)


def tile_layout(size):
    vx0, vy0, vx1, vy1 = visible_box()
    scale = size * TILE_SYMBOL_WIDTH / (vx1 - vx0)
    dx = (size - (vx1 - vx0) * scale) / 2 - vx0 * scale
    dy = (size - (vy1 - vy0) * scale) / 2 - vy0 * scale
    return scale, dx, dy


# ---- SVG ----


def write_svgs():
    out = BRANDING / "svg"
    out.mkdir(exist_ok=True)
    wordmark = load_wordmark()
    scale, sym_dx, sym_dy, word_dx, (x0, y0, x1, y1) = logo_layout(wordmark)
    ix0, iy0, ix1, iy1 = wordmark["ink"]
    files = {}
    for name, (left, right, text) in VARIANTS.items():
        suffix = "" if name == "light" else f"-{name}"
        files[f"symbol{suffix}.svg"] = svg(f"0 0 {GRID} {GRID}", symbol_shapes(left, right), "Fileverge")
        files[f"wordmark{suffix}.svg"] = svg(
            f"{fmt(ix0)} {fmt(iy0)} {fmt(ix1 - ix0)} {fmt(iy1 - iy0)}",
            f'<path fill="{text}" d="{wordmark["path"]}"/>',
            "Fileverge",
        )
        files[f"logo{suffix}.svg"] = svg(
            f"{fmt(x0)} {fmt(y0)} {fmt(x1 - x0)} {fmt(y1 - y0)}",
            symbol_shapes(left, right, scale, sym_dx, sym_dy)
            + f'<path fill="{text}" transform="translate({fmt(word_dx)} 0)" d="{wordmark["path"]}"/>',
            "Fileverge",
        )
    s, dx, dy = tile_layout(TILE)
    tile = f'<rect width="{TILE}" height="{TILE}" rx="{TILE_RADIUS}" fill="{INK}"/>' + symbol_shapes(
        PAPER, GREEN_ON_DARK, s, dx, dy
    )
    files["app-icon.svg"] = svg(f"0 0 {TILE} {TILE}", tile, "Fileverge")
    files["favicon.svg"] = files["app-icon.svg"]
    for name, text in files.items():
        (out / name).write_text(text, encoding="utf-8", newline="\n")
    return files


# ---- PNG ----

SUPERSAMPLE = 8


def hex_rgba(colour):
    return tuple(int(colour[i : i + 2], 16) for i in (1, 3, 5)) + (255,)


def paint(image, colour, mask):
    layer = Image.new("RGBA", image.size, hex_rgba(colour))
    image.alpha_composite(Image.composite(layer, Image.new("RGBA", image.size), mask))


def draw_bars(image, colours, scale, dx, dy):
    masks = {side: Image.new("L", image.size, 0) for side in ("left", "right")}
    for side, x, y, w, h in bars():
        box = [dx + x * scale, dy + y * scale, dx + (x + w) * scale, dy + (y + h) * scale]
        ImageDraw.Draw(masks[side]).rounded_rectangle(box, radius=ROW_RADIUS * scale, fill=255)
    for side in ("left", "right"):
        paint(image, colours[side], masks[side])


def pixel_bars(size, content_width):
    """The symbol laid out on whole pixels for small icons: scaling the grid down would blur the
    rows into each other, so heights, gaps and indents are rounded first and kept at least one
    pixel. Returns (side, left, top, right, bottom) boxes in pixels."""
    vx0, vy0, vx1, vy1 = visible_box()
    unit = content_width / (vx1 - vx0)
    row = max(2, round(ROW_HEIGHT * unit))
    gap = max(1, round((ROWS[1][1] - ROWS[0][1] - ROW_HEIGHT) * unit))
    centre = max(1, round(CENTRE_GAP * unit))
    half = max(3, round((GRID / 2 - CENTRE_GAP / 2 - OUTER_MARGIN) * unit))
    indents, last = [], -1
    for indent, _ in ROWS:
        px = min(half - 1, round(indent * unit))
        if indent > 0 and px <= 0:
            px = 1
        indents.append(px)
    # Keep the grandchild visibly deeper than the children.
    deepest = max(range(len(ROWS)), key=lambda i: ROWS[i][0])
    others = max(px for i, px in enumerate(indents) if i != deepest)
    indents[deepest] = min(half - 1, max(indents[deepest], others + 1))
    width = 2 * half + centre
    height = len(ROWS) * row + (len(ROWS) - 1) * gap
    left0 = (size - width) // 2
    top0 = (size - height) // 2
    boxes = []
    for i, px in enumerate(indents):
        top = top0 + i * (row + gap)
        boxes.append(("left", left0 + px, top, left0 + half, top + row))
        boxes.append(("right", left0 + half + centre, top, left0 + width - px, top + row))
    return boxes


def draw_wordmark(image, colour, wordmark, scale, dx, dy):
    """Fills the outlines with the nonzero winding rule, as SVG does, by scanning each pixel row:
    every edge crossing the row adds its direction, and the spans where the total is not zero are
    ink. (Pillow's own polygon fill mishandles the font's contours, which loop back on themselves
    through zero-width seams.)"""
    x0s, y0s, x1s, y1s = [], [], [], []
    for contour in wordmark["contours"]:
        points = [(dx + x * scale, dy + y * scale) for x, y in contour]
        for (ax, ay), (bx, by) in zip(points, points[1:] + points[:1]):
            if ay != by:
                x0s.append(ax), y0s.append(ay), x1s.append(bx), y1s.append(by)
    x0, y0, x1, y1 = (np.array(v) for v in (x0s, y0s, x1s, y1s))
    direction = np.where(y1 > y0, 1, -1)
    low, high = np.minimum(y0, y1), np.maximum(y0, y1)
    ink = np.zeros((image.height, image.width), dtype=np.uint8)
    for row in range(int(max(0, low.min())), int(min(image.height, high.max() + 1))):
        centre = row + 0.5
        crossing = (low <= centre) & (centre < high)
        if not crossing.any():
            continue
        xs = x0[crossing] + (centre - y0[crossing]) * (x1[crossing] - x0[crossing]) / (y1[crossing] - y0[crossing])
        order = np.argsort(xs)
        xs, winding = xs[order], np.cumsum(direction[crossing][order])
        for start, end, total in zip(xs[:-1], xs[1:], winding[:-1]):
            if total != 0:
                ink[row, max(0, int(np.ceil(start - 0.5))) : max(0, int(np.ceil(end - 0.5)))] = 255
    paint(image, colour, Image.fromarray(ink))


def render(width, height, draw):
    big = Image.new("RGBA", (width * SUPERSAMPLE, height * SUPERSAMPLE), (0, 0, 0, 0))
    draw(big, SUPERSAMPLE)
    return big.resize((width, height), Image.Resampling.LANCZOS)


def render_symbol(size, variant):
    left, right, _ = VARIANTS[variant]

    def draw(image, k):
        draw_bars(image, {"left": left, "right": right}, size * k / GRID, 0, 0)

    return render(size, size, draw)


SMALL_ICON = 48  # at this size and below, icons are drawn on the pixel grid


def render_tile(size):
    colours = {"left": PAPER, "right": GREEN_ON_DARK}
    if size <= SMALL_ICON:
        image = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        tile = render(size, size, lambda big, k: ImageDraw.Draw(big).rounded_rectangle(
            [0, 0, size * k - 1, size * k - 1], radius=TILE_RADIUS / TILE * size * k, fill=hex_rgba(INK)))
        image.alpha_composite(tile)
        draw = ImageDraw.Draw(image)
        for side, x0, y0, x1, y1 in pixel_bars(size, size * TILE_SYMBOL_WIDTH):
            draw.rectangle([x0, y0, x1 - 1, y1 - 1], fill=hex_rgba(colours[side]))
        return image

    def draw(image, k):
        full = size * k
        ImageDraw.Draw(image).rounded_rectangle(
            [0, 0, full - 1, full - 1], radius=TILE_RADIUS / TILE * full, fill=hex_rgba(INK)
        )
        scale, dx, dy = tile_layout(full)
        draw_bars(image, colours, scale, dx, dy)

    return render(size, size, draw)


def render_logo(height, variant, wordmark):
    left, right, text = VARIANTS[variant]
    scale, sym_dx, sym_dy, word_dx, (x0, y0, x1, y1) = logo_layout(wordmark)
    unit = height / (y1 - y0)
    width = round((x1 - x0) * unit)

    def draw(image, k):
        u = unit * k
        draw_bars(image, {"left": left, "right": right}, scale * u, (sym_dx - x0) * u, (sym_dy - y0) * u)
        draw_wordmark(image, text, wordmark, u, (word_dx - x0) * u, -y0 * u)

    return render(width, height, draw)


def write_pngs():
    out = BRANDING / "png"
    out.mkdir(exist_ok=True)
    wordmark = load_wordmark()
    for variant in VARIANTS:
        suffix = "" if variant == "light" else f"-{variant}"
        for size in (64, 256, 1024):
            render_symbol(size, variant).save(out / f"symbol{suffix}-{size}.png")
        render_logo(128, variant, wordmark).save(out / f"logo{suffix}-128h.png")
    for size in (256, 1024):
        render_tile(size).save(out / f"app-icon-{size}.png")

    icons = ROOT / "src-tauri" / "icons"
    for name, size in {"32x32.png": 32, "128x128.png": 128, "128x128@2x.png": 256, "icon.png": 512}.items():
        render_tile(size).save(icons / name)
    # Each size is drawn on its own pixel grid rather than shrunk from the largest.
    ico_sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
    tiles = [render_tile(s) for s in ico_sizes]
    tiles[-1].save(icons / "icon.ico", sizes=[(s, s) for s in ico_sizes], append_images=tiles[:-1])
    favicon = [render_tile(s) for s in (16, 32, 48)]
    favicon[-1].save(BRANDING / "png" / "favicon.ico", sizes=[(16, 16), (32, 32), (48, 48)], append_images=favicon[:-1])


# ---- Embedded copies ----


def write_embedded():
    """The mark with colours left to the page's stylesheet, for the HTML report and the app."""
    shapes = symbol_shapes("var(--mark-left)", "var(--mark-right)").replace(
        'fill="var(--mark-left)"', 'style="fill:var(--mark-left)"'
    ).replace('fill="var(--mark-right)"', 'style="fill:var(--mark-right)"')
    brand = ROOT / "crates" / "engine" / "src" / "brand"
    brand.mkdir(exist_ok=True)
    (brand / "mark.svg").write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {GRID} {GRID}" aria-hidden="true">{shapes}</svg>',
        encoding="utf-8",
        newline="\n",
    )
    (brand / "favicon.svg").write_text(
        (BRANDING / "svg" / "favicon.svg").read_text(encoding="utf-8").strip(), encoding="utf-8", newline="\n"
    )

    rects = []
    for side, x, y, w, h in bars():
        cls = "fill-text" if side == "left" else "fill-brand"
        rects.append(
            f'      <rect className="{cls}" x="{fmt(x)}" y="{fmt(y)}" width="{fmt(w)}" height="{fmt(h)}" rx="{ROW_RADIUS}" />'
        )
    tsx = (
        "// Generated by branding/build.py from the logo definition. Do not edit by hand.\n\n"
        "/** The Fileverge mark: two folder trees mirrored across a gap. Decorative; the name is beside it. */\n"
        "export function BrandMark({ size = 16 }: { size?: number }) {\n"
        "  return (\n"
        f'    <svg viewBox="0 0 {GRID} {GRID}" width={{size}} height={{size}} aria-hidden="true" className="shrink-0">\n'
        + "\n".join(rects)
        + "\n    </svg>\n  );\n}\n"
    )
    (ROOT / "src" / "components" / "BrandMark.tsx").write_text(tsx, encoding="utf-8", newline="\n")


# ---- README banner ----

BANNER_TAGLINE = "Do these copies really match?"
BANNER_THEMES = {
    # name: (background, border, left trees, right trees, wordmark, tagline)
    "light": ("#ffffff", "#d9dce0", INK, GREEN, INK, "#59616b"),
    "dark": ("#15181c", "#2c3239", PAPER, GREEN_ON_DARK, PAPER, "#9aa3ad"),
}


def write_banners():
    """The animated README banner: the two trees slide in from either side and meet at the gap,
    then the name and the question appear. One 10-second loop; still for reduced motion."""
    wordmark = load_wordmark()
    width, height = 1280, 360
    scale = 4  # symbol units to pixels
    vx0, vy0, vx1, vy1 = visible_box()
    sym_x = 112 - vx0 * scale
    sym_y = (height - (vy1 - vy0) * scale) / 2 - vy0 * scale
    cap = 74  # wordmark cap height in pixels
    word_scale = cap / wordmark["capHeight"]
    text_x = 112 + (vx1 - vx0) * scale + 64
    baseline = 186
    out = ROOT / "docs" / "media"
    out.mkdir(parents=True, exist_ok=True)
    for theme, (bg, border, left, right, word, muted) in BANNER_THEMES.items():
        rows = []
        for i, (side, x, y, w, h) in enumerate(bars()):
            row = i // 2
            rows.append(
                f'<rect class="{side[0]} d{row}" x="{fmt(sym_x + x * scale)}" y="{fmt(sym_y + y * scale)}" '
                f'width="{fmt(w * scale)}" height="{fmt(h * scale)}" rx="{fmt(ROW_RADIUS * scale)}" '
                f'fill="{left if side == "left" else right}"/>'
            )
        svg_text = f"""<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" role="img" aria-labelledby="t">
  <title id="t">Fileverge. {BANNER_TAGLINE}</title>
  <style>
    /* Generated by branding/build.py. One 10 s loop: the trees meet at the gap, then the name
       and the question appear, hold, and fade before the loop starts again. */
    .l {{ animation: from-left 10s cubic-bezier(0.2, 0, 0, 1) infinite both; }}
    .r {{ animation: from-right 10s cubic-bezier(0.2, 0, 0, 1) infinite both; }}
    .d1 {{ animation-delay: 0.12s; }}
    .d2 {{ animation-delay: 0.24s; }}
    .d3 {{ animation-delay: 0.36s; }}
    .name {{ animation: name 10s ease-out infinite both; }}
    .line {{ animation: line 10s ease-out infinite both; }}
    @keyframes from-left {{
      0% {{ transform: translateX(-64px); opacity: 0; }}
      9%, 90% {{ transform: translateX(0); opacity: 1; }}
      97%, 100% {{ transform: translateX(-64px); opacity: 0; }}
    }}
    @keyframes from-right {{
      0% {{ transform: translateX(64px); opacity: 0; }}
      9%, 90% {{ transform: translateX(0); opacity: 1; }}
      97%, 100% {{ transform: translateX(64px); opacity: 0; }}
    }}
    @keyframes name {{
      0%, 8% {{ opacity: 0; }}
      15%, 90% {{ opacity: 1; }}
      96%, 100% {{ opacity: 0; }}
    }}
    @keyframes line {{
      0%, 16% {{ opacity: 0; }}
      24%, 90% {{ opacity: 1; }}
      96%, 100% {{ opacity: 0; }}
    }}
    @media (prefers-reduced-motion: reduce) {{
      .l, .r, .name, .line {{ animation: none; }}
    }}
    text {{ font-family: 'Segoe UI Variable Display', 'Segoe UI', system-ui, -apple-system, Ubuntu, Cantarell, sans-serif; font-weight: 600; }}
  </style>
  <rect x="0.5" y="0.5" width="{width - 1}" height="{height - 1}" rx="16" fill="{bg}" stroke="{border}"/>
  {"".join(rows)}
  <path class="name" fill="{word}" transform="translate({fmt(text_x)} {baseline}) scale({word_scale:.5f})" d="{wordmark["path"]}"/>
  <text class="line" x="{fmt(text_x)}" y="{baseline + 70}" font-size="38" fill="{muted}">{BANNER_TAGLINE}</text>
</svg>
"""
        (out / f"banner-{theme}.svg").write_text(svg_text, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    write_banners()
    write_svgs()
    write_pngs()
    write_embedded()
    print("Built the Fileverge logo assets.")
