"""Builds contact sheets from the PNGs the golden test writes (WARAQ_RENDER_DIR).

    python contact_sheet.py <render dir> <output dir>

One overview sheet per language and theme (sheet_en_light.png, ...), two columns, each
picture at half size with its type id above it, and one crop sheet (crops150_en_light.png,
...): every type at 150 % in one column, cut to its first 400 pixels of height, so small text
can be judged at a realistic size. Types are found from the file names. Only the standard
library and Pillow are used.
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw

KINDS = [
    "kpi_cards", "stat_rows", "process_cards", "scenario_cards", "quarter_tiles",
    "split_bar", "h_bars", "stacked_100", "stacked_count", "variance_bars", "bullet_bars",
    "value_target", "waffle", "treemap",
    "stage_columns", "timeline", "tracker", "chain", "dot_row", "person_row",
    "status_table", "status_dots", "status_pills", "numbered_points", "decisions", "callout_band",
]
CROP_H = 400
PAPER = {"light": (236, 238, 242), "dark": (10, 12, 18)}
INK = {"light": (40, 44, 52), "dark": (200, 206, 220)}
COLS = 2
PAD = 16
LABEL = 18


def kinds_in(src: Path):
    """Known types first (in gallery order), then any others found in the folder, sorted."""
    found = {p.name.split("_en_")[0].split("_ar_")[0] for p in src.glob("*@100.png")}
    return [k for k in KINDS if k in found] + sorted(found - set(KINDS))


def crops(src: Path, out: Path, lang: str, theme: str) -> None:
    tiles = []
    for kind in kinds_in(src):
        p = src / f"{kind}_{lang}_{theme}@150.png"
        if not p.exists():
            continue
        im = Image.open(p).convert("RGB")
        if im.height > CROP_H:
            im = im.crop((0, 0, im.width, CROP_H))
        tiles.append((kind, im))
    if not tiles:
        return
    w = max(im.width for _, im in tiles) + 2 * PAD
    h = sum(im.height + LABEL + PAD for _, im in tiles) + PAD
    canvas = Image.new("RGB", (w, h), PAPER[theme])
    d = ImageDraw.Draw(canvas)
    y = PAD
    for kind, im in tiles:
        d.text((PAD, y), kind + " @150%", fill=INK[theme])
        canvas.paste(im, (PAD, y + LABEL))
        y += im.height + LABEL + PAD
    out.mkdir(parents=True, exist_ok=True)
    canvas.save(out / f"crops150_{lang}_{theme}.png", optimize=True)


def sheet(src: Path, out: Path, lang: str, theme: str, scale: float) -> None:
    tiles = []
    for kind in kinds_in(src):
        p = src / f"{kind}_{lang}_{theme}@100.png"
        if not p.exists():
            continue
        im = Image.open(p).convert("RGB")
        im = im.resize((max(1, int(im.width * scale)), max(1, int(im.height * scale))), Image.LANCZOS)
        tiles.append((kind, im))
    if not tiles:
        return
    colw = max(im.width for _, im in tiles)
    rows = [tiles[i:i + COLS] for i in range(0, len(tiles), COLS)]
    heights = [max(im.height for _, im in r) + LABEL + PAD for r in rows]
    w = COLS * (colw + PAD) + PAD
    h = sum(heights) + PAD
    canvas = Image.new("RGB", (w, h), PAPER[theme])
    d = ImageDraw.Draw(canvas)
    y = PAD
    for r, rh in zip(rows, heights):
        for c, (kind, im) in enumerate(r):
            x = PAD + c * (colw + PAD)
            d.text((x, y), kind, fill=INK[theme])
            canvas.paste(im, (x, y + LABEL))
        y += rh
    out.mkdir(parents=True, exist_ok=True)
    canvas.save(out / f"sheet_{lang}_{theme}.png", optimize=True)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, out = Path(sys.argv[1]), Path(sys.argv[2])
    for lang in ("en", "ar"):
        for theme in ("light", "dark"):
            sheet(src, out, lang, theme, 0.5)
            crops(src, out, lang, theme)
    print("sheets in", out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
