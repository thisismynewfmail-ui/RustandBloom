#!/usr/bin/env python3
"""A reference picture, and under it the storied weapon that was modelled on it, seen from the same place.

    tools/beside.py "Closing Time" out.png            # the picture above, the gunsmith's work below
    tools/beside.py all outdir                        # every pair there is, and a line of numbers for each
    tools/beside.py all outdir weapons_scrap          # only those out of pictures with that in their name

The place it is seen from is found by trying: the outline of the one has to cover the outline of the other. Then the two are
compared square by square: `outline` is the share of the two outlines that they have in common, `colour` how far their
colours are apart where both are (0.02 nobody sees, 0.05 one sees if one looks for it, 0.10 is another colour).

`ARMS` in the environment says where the drawing tool is; otherwise it is built (`cargo build --profile quick -p bloom_arms
--example arms`). Needs numpy and Pillow, and scipy if there is one.
"""
import os
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PICTURES = os.path.join(ROOT, "weapon_concept_images")
WALL = np.array([77, 105, 113])

# picture, and where on it (left, top, right, bottom); which way it is looked at to begin with: yaw, pitch, and how it leans
PAIRS = {
    "The Long Argument": ("concept_rifle_01", None, (30, 6)),
    "Closing Time": ("concept_shotgun_scrap_00", None, (30, 6)),
    "The Whole Shift": ("concept_minigun_00", None, (50, 12)),
    "Pressure": ("concept_steampunk_00", None, (24, 4)),
    "Curfew": ("concept_rifle_00", None, (24, 4)),
    "Forty Million Served": ("concept_tomygun_00", None, (24, 4)),
    "Both Witnesses": ("concept_special_shotgun_00", None, (30, 8)),
    "Sunday Best": ("concept_blunderbust_00", None, (28, 4)),
    "Whisper": ("concept_pistol_scrap_01", None, (28, 4)),
    "Fever": ("concept_pistol_scrap_00", None, (28, 4)),
    "The Kiln": ("concept_rifle_scrap_00", None, (30, 6)),
    "Two Opinions": ("concept_spear_scrap_00", None, (120, 50, -105)),
    "It Hums": ("concept_pistol_alien_00", None, (30, 6)),
    "Three Moons": ("concept_railgun_alien_00", None, (30, 6)),
    "Patience of Glass": ("concept_sniper_alien_00", None, (28, 4)),
    "Head Count": ("concept_experiment_00", None, (50, 14)),
    # the sheets: one after the other as they stand there, the left column first
    "Loose Change": ("concept_weapons_scrap_00", (46, 18, 184, 110), (24, 8)),
    "Quick Sixpence": ("concept_weapons_scrap_00", (48, 133, 182, 235), (24, 8)),
    "Long Weekend": ("concept_weapons_scrap_00", (48, 256, 171, 360), (24, 8)),
    "Mare's Nest": ("concept_weapons_scrap_00", (27, 368, 208, 470), (24, 8)),
    "Two Black Eyes": ("concept_weapons_scrap_00", (27, 475, 258, 565), (24, 8)),
    "The Radiator": ("concept_weapons_scrap_00", (37, 570, 187, 655), (24, 8)),
    "Pot Belly": ("concept_weapons_scrap_00", (21, 666, 210, 771), (24, 8)),
    "The Bread Knife": ("concept_weapons_scrap_00", (0, 810, 318, 908), (24, 8)),
    "Penny Whistle": ("concept_weapons_scrap_00", (276, 27, 451, 131), (24, 8)),
    "Skeleton Key": ("concept_weapons_scrap_00", (276, 131, 426, 246), (24, 8)),
    "Top Drawer": ("concept_weapons_scrap_00", (272, 238, 416, 341), (24, 8)),
    "Overtime": ("concept_weapons_scrap_00", (266, 339, 453, 431), (24, 8)),
    "Crooked Chimney": ("concept_weapons_scrap_00", (264, 429, 457, 581), (24, 8)),
    "The Lunchbox": ("concept_weapons_scrap_00", (258, 577, 475, 677), (24, 8)),
    "Paperweight": ("concept_weapons_scrap_00", (247, 676, 432, 775), (24, 8)),
    "The Suitcase": ("concept_weapons_scrap_00", (233, 776, 478, 917), (24, 8)),
    "Small Change": ("concept_weapons_hiddencivil_00", (63, 100, 231, 256), (24, 8)),
    "Library Card": ("concept_weapons_hiddencivil_00", (6, 504, 254, 665), (24, 8)),
    "Plus One": ("concept_weapons_hiddencivil_00", (259, 4, 508, 155), (24, 8)),
    "Double Entry": ("concept_weapons_hiddencivil_00", (253, 153, 468, 292), (24, 8)),
    "Carry-On": ("concept_weapons_hiddencivil_00", (246, 281, 471, 437), (24, 8)),
    "Back Seat": ("concept_weapons_hiddencivil_00", (256, 447, 512, 572), (24, 8)),
    "Garden Party": ("concept_weapons_hiddencivil_00", (235, 585, 562, 748), (24, 8)),
    "Reading Glasses": ("concept_weapons_hiddencivil_00", (76, 243, 236, 384), (24, 8)),
    "Tip Jar": ("concept_weapons_hiddencivil_00", (72, 375, 226, 499), (24, 8)),
    "Vending Machine": ("concept_weapons_futuristic_00", (111, 73, 328, 239), (146, 8)),
    "Quarterly Report": ("concept_weapons_futuristic_00", (468, 3, 638, 176), (146, 8)),
    "Doorbell": ("concept_weapons_futuristic_00", (389, 157, 639, 375), (146, 8)),
    "Minibar": ("concept_weapons_futuristic_00", (15, 257, 336, 448), (146, 8)),
    "Tumble Dryer": ("concept_weapons_futuristic_00", (328, 373, 651, 589), (146, 8)),
    "Last Train": ("concept_weapons_futuristic_00", (3, 463, 321, 680), (146, 8)),
    "Karaoke": ("concept_weapons_futuristic_00", (356, 593, 674, 742), (146, 8)),
}


def lab(c):
    c = np.asarray(c, float) / 255
    c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    q = np.cbrt(c @ np.array([[0.4122214708, 0.2119034982, 0.0883024619], [0.5363325363, 0.6806995451, 0.2817188376], [0.0514459929, 0.1073969566, 0.6299787005]]))
    return q @ np.array([[0.2104542553, 1.9779984951, 0.0259040371], [0.7936177850, -2.4285922050, 0.7827717662], [-0.0040720468, 0.4505937099, -0.8086757660]])


def islands(rgb):
    """On the sheets every weapon stands in a white line: whatever one cannot reach from the rim of the picture, piece by piece."""
    white = (rgb.min(2) > 238)
    h, w = white.shape
    out = np.zeros_like(white)
    todo = [(y, x) for y in range(h) for x in (0, w - 1)] + [(y, x) for x in range(w) for y in (0, h - 1)]
    while todo:
        y, x = todo.pop()
        if 0 <= y < h and 0 <= x < w and not out[y, x] and not white[y, x]:
            out[y, x] = True
            todo += [(y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)]
    inside = ~out & ~white
    seen, found = np.zeros_like(white), []
    for y0, x0 in zip(*np.nonzero(~out)):
        if seen[y0, x0]:
            continue
        todo, v = [(y0, x0)], []
        seen[y0, x0] = True
        while todo:
            y, x = todo.pop()
            v.append((y, x))
            for a, b in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                if 0 <= a < h and 0 <= b < w and not seen[a, b] and not out[a, b]:
                    seen[a, b] = True
                    todo.append((a, b))
        if len(v) > 900:
            ys, xs = zip(*v)
            m = np.zeros_like(white)
            m[list(ys), list(xs)] = True
            found.append(m & inside)
    return found


def picture(name):
    file, box, start = PAIRS[name]
    im = Image.open(os.path.join(PICTURES, file + ".png")).convert("RGBA")
    a = np.asarray(im)
    rgb = a[..., :3].copy()
    if box is None:
        mask = a[..., 3] > 40
        if mask.all():
            mask = np.abs(rgb.astype(int) - rgb[0, 0].astype(int)).sum(2) > 24
    else:
        x0, y0, x1, y1 = box
        mask = np.zeros(rgb.shape[:2], bool)
        for m in islands(rgb):
            mask[y0:y1, x0:x1] |= m[y0:y1, x0:x1]
    # (some of them have a hair or two beside the weapon that belongs to nothing: whatever is not two squares thick does not count)
    core = mask[:-1, :-1] & mask[1:, :-1] & mask[:-1, 1:] & mask[1:, 1:]
    solid = np.zeros_like(mask)
    for dy in (0, 1):
        for dx in (0, 1):
            solid[dy : dy + core.shape[0], dx : dx + core.shape[1]] |= core
    ys, xs = np.nonzero(solid)
    y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    return rgb[y0:y1, x0:x1], mask[y0:y1, x0:x1], start


def arms():
    if "ARMS" in os.environ:
        return os.environ["ARMS"]
    subprocess.run(["cargo", "build", "-q", "--profile", "quick", "-p", "bloom_arms", "--example", "arms"], cwd=os.path.join(ROOT, "rust"), check=True)
    return os.path.join(os.environ.get("CARGO_TARGET_DIR", os.path.join(ROOT, "rust", "target")), "quick", "examples", "arms")


def drawn(tool, name, w, h, v):
    """The weapon as it looks from there: `v` is yaw, pitch, how many of its lengths away, how far it leans; then how much wider
    than the picture it is (some of them are cut off at the rim), and how far it is off the middle, across and down."""
    yaw, pitch, near, roll, wide, dx, dy = v
    big, tall = max(8, round(w * wide)), h * 3
    with tempfile.NamedTemporaryFile(suffix=".png") as f:
        subprocess.run([tool, "one", name, f.name, str(big), str(tall), *(f"{x:.3f}" for x in (yaw, pitch, max(near, 0.25), 1.0, roll))], check=True, stderr=subprocess.DEVNULL)
        a = np.asarray(Image.open(f.name).convert("RGB")).astype(int)
    x, y = round((big - w) / 2 + dx * w), round((tall - h) / 2 + dy * h)
    out = np.broadcast_to(WALL, (h, w, 3)).copy()
    x0, x1, y0, y1 = max(x, 0), min(x + w, big), max(y, 0), min(y + h, tall)
    if x1 > x0 and y1 > y0:
        out[y0 - y : y1 - y, x0 - x : x1 - x] = a[y0:y1, x0:x1]
    return out, np.abs(out - WALL).sum(2) > 3


def fit(tool, name, w, h, mask, start):
    k = max(1, w // 260)
    q = mask[::k, ::k]

    def miss(v):
        m = drawn(tool, name, q.shape[1], q.shape[0], v)[1]
        return 1 - (q & m).sum() / max((q | m).sum(), 1)

    # from both flanks, coarsely; then closer and closer round the best
    lean = start[2] if len(start) > 2 else 0.0
    tries = [(y + s, p, n, lean, 1.0, 0.0, 0.0) for s in ((0, 180) if start[0] < 90 and lean == 0 else (0,)) for y in (start[0] - 10, start[0], start[0] + 14) for p in (start[1] - 3, start[1] + 6) for n in (0.8, 1.6)]
    with ThreadPoolExecutor(4) as pool:
        first = sorted(zip(pool.map(miss, tries), tries))
        ways = [np.eye(7)[i] * s for i in range(7) for s in (1, -1)] + [np.array(d + (0,) * 5) for d in ((1, 1), (-1, -1), (1, -1), (-1, 1))]
        ends = []
        # (from the three best of them, and not all from the same corner: the nearest hill is not always the highest)
        for best in [first[0]] + [f for f in first[1:] if abs(f[1][0] - first[0][1][0]) > 8 or f[1][2] != first[0][1][2]][:2]:
            step = np.array([8.0, 5.0, 0.4, 3.0, 0.06, 0.04, 0.04])
            for _ in range(18):
                near = [tuple(np.array(best[1]) + step * d) for d in ways]
                now = min(zip(pool.map(miss, near), near))
                if now[0] < best[0] - 1e-4:
                    best = now
                elif step[0] < 0.6:
                    break
                else:
                    step /= 2
            ends.append(best)
        best = min(ends)
    return best[1]


def beside(tool, name, out):
    rgb, mask, start = picture(name)
    h, w = mask.shape
    v = fit(tool, name, w, h, mask, start)
    a, m = drawn(tool, name, w, h, v)
    both = mask & m
    far = np.linalg.norm(lab(rgb)[both] - lab(a)[both], axis=1)
    top = np.where(mask[..., None], rgb, WALL)
    k = max(1, 1100 // w)
    sheet = np.concatenate([top, np.full((4, w, 3), 230), a]).astype(np.uint8)
    Image.fromarray(sheet).resize((w * k, sheet.shape[0] * k), Image.NEAREST).save(out)
    print(f"{name:22} outline {both.sum() / (mask | m).sum():.2f}  colour {far.mean():.3f}  (seen from yaw {v[0]:.0f}, pitch {v[1]:.0f}, {v[2]:.1f} lengths off, leaning {v[3]:.0f})")


if __name__ == "__main__":
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    tool = arms()
    if sys.argv[1] == "all":
        os.makedirs(sys.argv[2], exist_ok=True)
        for n in [n for n in PAIRS if len(sys.argv) < 4 or sys.argv[3] in PAIRS[n][0]]:
            beside(tool, n, os.path.join(sys.argv[2], n.lower().replace(" ", "_").replace("'", "") + ".png"))
    else:
        beside(tool, next(n for n in PAIRS if n.lower() == sys.argv[1].lower()), sys.argv[2])
