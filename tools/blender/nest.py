"""What stands at the end of the hall of a nest, modelled. Run with a Python that has `bpy`:

    python tools/blender/nest.py [look.png]

Writes godot/assets/machines/effigy.glb and keeps the .blend scene beside the others. It is painted from the same atlas as
the machines of the Husbandry (`machines.py` draws that), and its pieces are named for their joints: the game finds `jaw`,
`neck` or `fore.l` and moves it (`bloom_godot/src/nest_show.rs`); nothing here is animated by hand. With the name of a
picture it draws that as well, to look at.

They did not find it there, and they did not bring it. It is what they think they look like to something larger.
"""
import math
import os
import sys

import bpy  # noqa: F401  (first: the others live inside it)
import bmesh

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import Part, clear, save  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
OUT = os.path.join(ROOT, "godot", "assets", "machines")


def soft(path, n):
    """The same corners with a curve through them, `n` steps from one to the next."""
    p = [path[0]] + list(path) + [path[-1]]
    out = []
    for i in range(1, len(p) - 2):
        a, b, c, d = p[i - 1], p[i], p[i + 1], p[i + 2]
        for k in range(n):
            t = k / n
            out.append(tuple(0.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3) for j in range(len(b))))
    out.append(tuple(path[-1]))
    return out


def horn(p, path, radii, sides=9):
    """Grown, ring after ring, and never quite straight."""
    q = soft([(*a, r) for a, r in zip(path, radii)], 4)
    pts, rad = [a[:3] for a in q], [max(a[3], 0.015) for a in q]
    p.tube(pts, [r * (1.0 if i % 2 else 1.11) for i, r in enumerate(rad)], "bone", sides)
    for i in range(2, len(pts) - 5, 3):
        a, b = pts[i], pts[i + 1]
        m = tuple((x + y) * 0.5 for x, y in zip(a, b))
        w = tuple(x + (y - x) * 0.32 for x, y in zip(m, b))
        p.tube([m, w], [rad[i] * 1.22, rad[i] * 1.16], "rib", sides)


def teeth(p, arc, down, long, r):
    """One beside the other along an arc, the long ones where one expects them."""
    n = len(arc)
    for i, a in enumerate(arc):
        t = i / (n - 1) * 2 - 1
        l = long * (1.0 if abs(abs(t) - 0.42) < 0.10 else 0.55 + 0.12 * math.cos(i * 2.7))
        lean = (a[0] * 0.10, 0.10, 0)
        p.tube([a, (a[0] + lean[0] * 0.4, a[1] + lean[1] * 0.6, a[2] + down * l * 0.55), (a[0] + lean[0], a[1] + lean[1] * 0.4, a[2] + down * l)], [r, r * 0.72, 0.012], "bone", 5)


def larger(p, k):
    """The whole piece, and where it hangs, so many times as large."""
    bmesh.ops.scale(p.bm, vec=(k, k, k), verts=p.bm.verts)
    p.at = p.at * k
    return p


# how much larger the head is than whoever has such shoulders ought to have
HEAD = 1.34


def effigy():
    """A back out of the wall, arms as long as a bay, and a head that hangs forward over whoever comes."""
    body = Part("body", (0, 0, 0))
    # ---- the back: it grows out of the altar, leans away, and comes over again
    back = soft([(0, 0.1, 1.6), (0, -0.55, 3.4), (0, -0.95, 5.4), (0, -0.85, 7.2), (0, -0.35, 8.6), (0, 0.15, 9.5)], 3)
    body.spine(back, 1.25, "bone")
    for s in (-1, 1):
        body.tube(soft([(s * 0.55, 0.3, 1.4), (s * 0.75, -0.4, 3.6), (s * 0.70, -0.75, 6.0), (s * 0.55, -0.2, 8.6)], 3), 0.20, "sinew", 7)
        body.tube(soft([(s * 1.05, 0.2, 1.2), (s * 1.35, -0.6, 3.6), (s * 1.20, -0.9, 6.2), (s * 1.6, -0.3, 8.7)], 3), 0.15, "conduit", 6)
    # ---- what fills it: a dark back, bags and pipes, and something that has grown round them
    body.tube(soft([(0, -1.25, 1.0), (0, -1.55, 3.4), (0, -1.75, 5.8), (0, -1.45, 8.0), (0, -0.7, 9.3)], 3), [1.1, 1.5, 1.8, 2.0, 2.15, 2.25, 2.3, 2.35, 2.4, 2.35, 2.2, 1.8, 1.0], "black", 11, squash=0.42)
    for i in range(13):
        s = -1 if i % 2 else 1
        z = 2.0 + 0.46 * i
        x = 0.75 + 0.55 * abs(math.sin(i * 1.9))
        body.tube(soft([(s * x * 0.7, -0.75, z), (s * x * 1.15, -0.35, z + 0.28), (s * x * 1.25, -0.40, z + 0.75), (s * x * 0.8, -0.75, z + 1.0)], 2), [0.10, 0.24, 0.33, 0.36, 0.30, 0.20, 0.08], "flesh" if i % 3 == 0 else "sinew", 7)
    for i in range(10):
        s = -1 if i % 2 else 1
        x = 0.9 + 0.26 * (i // 2)
        body.tube(soft([(s * x, -1.1, 0.9), (s * (x + 0.25), -1.25, 3.2), (s * (x + 0.42), -1.35, 5.8), (s * (x * 0.8 + 0.4), -1.2, 8.8)], 3), 0.085 + 0.02 * (i % 3), ("cable", "conduit", "rib")[i % 3], 6)
    # ---- and it is rooted: over the steps and into the floor, as far as there is anything to hold on to
    for i in range(14):
        a = math.radians(-78 + 12 * i)
        x, y = math.sin(a), math.cos(a)
        l = 3.4 + 0.9 * math.sin(i * 2.3)
        body.tube(soft([(x * 0.8, -0.5, 2.6 + 0.3 * (i % 3)), (x * 1.5, 0.1 + y * 0.5, 1.5), (x * (l * 0.7), y * l * 0.42, 0.55), (x * l, y * l * 0.62, -0.35)], 3), [0.30, 0.31, 0.30, 0.28, 0.25, 0.22, 0.18, 0.15, 0.11, 0.06], ("conduit", "rib", "cable")[i % 3], 7)
    # ---- ribs, open in front: what beats hangs between them
    for i in range(9):
        t = i / 8
        z = 8.3 - 5.6 * t
        w = 3.05 * math.sin(math.pi * (0.30 + 0.52 * t)) + 0.25
        d = 2.3 * math.sin(math.pi * (0.28 + 0.50 * t))
        for s in (-1, 1):
            path = [(s * 0.35, -0.75, z + 0.15), (s * w * 0.72, -1.05, z + 0.32), (s * w, -0.15, z - 0.05), (s * w * 0.92, d * 0.62, z - 0.42), (s * w * 0.58, d, z - 0.74), (s * w * 0.40, d * 1.02, z - 0.92)]
            q = soft(path, 3)
            r = 0.23 - 0.07 * t
            body.tube(q, [r * (1.0 - 0.62 * (k / (len(q) - 1)) ** 2) for k in range(len(q))], "bone" if i % 2 == 0 else "rib", 7)
            # (a second one runs along each, that is no bone)
            body.tube([(a[0] * 1.03, a[1] * 1.04, a[2] - 0.20) for a in q[:-2]], 0.045, "cable", 4)
            if i % 2 == 0:
                body.tube([(s * w * 0.99, 0.0, z - 0.15), (s * w * 0.99, 0.12, z - 0.62), (s * w * 0.94, 0.55, z - 1.0)], [0.06, 0.09, 0.04], "sinew", 5)
    # ---- collar bones, shoulder blades, and what holds them
    for s in (-1, 1):
        body.tube(soft([(s * 0.25, 0.75, 8.7), (s * 1.5, 1.05, 9.25), (s * 2.9, 0.65, 9.15), (s * 3.75, 0.05, 8.75)], 3), [0.26, 0.24, 0.22, 0.22, 0.22, 0.24, 0.27, 0.31, 0.36, 0.42], "bone", 8)
        body.tube(soft([(s * 0.6, -1.0, 9.3), (s * 2.2, -1.25, 9.6), (s * 3.5, -0.8, 9.0)], 3), [0.10, 0.34, 0.52, 0.60, 0.56, 0.44, 0.26], "plate", 7, squash=0.55)
        body.tube([(s * 3.5, 0.1, 8.55), (s * 4.0, 0.0, 8.75), (s * 4.35, -0.05, 8.55)], [0.55, 0.72, 0.40], "rib", 9)
        for k in range(4):
            a = 0.5 + k * 0.62
            body.tube(soft([(s * (1.0 + a * 0.9), -0.9, 8.9 - a * 0.3), (s * (2.2 + a), -1.6, 10.4 + a * 0.5), (s * (3.0 + a * 1.9), -1.5, 13.0 + 0.6 * k), (s * (3.6 + a * 2.2), -0.8, 15.6 + 0.2 * k)], 3), 0.10 + 0.03 * (k % 2), "cable" if k % 2 else "conduit", 6)
    # ---- blades behind the head, as somebody else would have a halo
    for i in range(17):
        a = math.radians(-88 + i * 11.0)
        x, z = math.sin(a), math.cos(a)
        l = 6.3 if i % 2 == 0 else 4.9
        body.tube(soft([(x * 1.0, -1.1, 9.7 + z * 0.9), (x * 2.4, -1.55, 9.9 + z * 2.4), (x * l, -1.25, 9.9 + z * l)], 3), [0.20, 0.27, 0.30, 0.29, 0.23, 0.14, 0.02], "bone" if i % 2 == 0 else "rib", 6, squash=0.40)
    ring = [(math.sin(a) * 3.55, -1.42, 9.9 + math.cos(a) * 3.55) for a in (math.radians(-104 + 13 * k) for k in range(17))]
    body.tube(ring, 0.17, "conduit", 7)
    body.tube([(x * 1.0, y - 0.16, 9.9 + (z - 9.9) * 1.06) for x, y, z in ring], 0.09, "brass", 5)

    # ---- the neck: seven bones, and what is stretched along them
    neck = Part("neck", (0, 0.10, 9.45), "body")
    way = soft([(0, 0, 0), (0, 0.10, 0.75), (0, 0.55, 1.45), (0, 1.25, 1.95)], 3)
    neck.spine(way, 0.86, "bone")
    for s in (-1, 1):
        neck.tube(soft([(s * 0.80, 0.55, -0.35), (s * 0.62, 0.75, 0.70), (s * 0.55, 1.30, 1.35)], 3), 0.15, "sinew", 6)
        neck.tube(soft([(s * 1.15, -0.2, -0.10), (s * 0.95, 0.05, 1.10), (s * 0.70, 0.75, 1.95)], 3), 0.13, "flesh", 6)
        neck.tube(soft([(s * 0.40, 1.05, -0.45), (s * 0.34, 1.35, 0.35), (s * 0.30, 1.55, 1.05)], 3), 0.10, "cable", 5)
    for i in range(4):
        neck.tube([(0, 0.95 + 0.16 * i, -0.15 + 0.34 * i), (0, 1.00 + 0.16 * i, 0.02 + 0.34 * i)], [0.36, 0.33], "rib", 9)

    # ---- the head: long behind, like something that has thought for a very long time
    head = Part("head", (0, 1.30, 2.10), "neck")
    dome = soft([(0, -2.75, 1.55, 0.30), (0, -2.0, 1.62, 0.86), (0, -0.9, 1.40, 1.20), (0, 0.25, 1.02, 1.26), (0, 1.05, 0.62, 1.02), (0, 1.50, 0.38, 0.66)], 3)
    head.tube([a[:3] for a in dome], [a[3] for a in dome], "plate", 12, squash=0.80)
    for k in range(9):
        t = k / 8
        y, z = -2.45 + 3.4 * t, 2.32 - 0.62 * t - 0.30 * (t - 0.4) ** 2
        head.tube([(0, y - 0.10, z - 0.28), (0, y - 0.22, z + 0.40 + 0.32 * math.sin(math.pi * t)), ], [0.15, 0.02], "bone", 4)
    for s in (-1, 1):
        # pipes over the temples, the brow, the bone of the cheek
        head.tube(soft([(s * 0.62, -2.3, 1.35), (s * 1.12, -1.1, 1.05), (s * 1.20, 0.2, 0.70), (s * 0.95, 1.05, 0.55)], 3), 0.115, "conduit", 6)
        head.tube(soft([(s * 0.50, -2.35, 1.05), (s * 0.95, -1.2, 0.62), (s * 1.12, 0.0, 0.28), (s * 1.02, 0.75, 0.02)], 3), 0.09, "cable", 5)
        head.tube(soft([(s * 0.10, 1.80, 0.22), (s * 0.60, 1.62, 0.50), (s * 1.10, 1.10, 0.78), (s * 1.42, 0.35, 0.98)], 3), [0.13, 0.20, 0.24, 0.25, 0.24, 0.22, 0.19, 0.15, 0.10, 0.03], "bone", 6)
        head.tube(soft([(s * 1.16, 0.25, 0.10), (s * 1.18, 0.95, -0.20), (s * 0.80, 1.65, -0.34), (s * 0.46, 1.95, -0.38)], 3), [0.12, 0.16, 0.19, 0.20, 0.19, 0.17, 0.15, 0.13, 0.12, 0.10], "bone", 6)
        # the hole for the eye, and under it another that nobody has asked about
        head.tube([(s * 0.52, 1.10, 0.20), (s * 0.60, 1.52, 0.16)], [0.44, 0.36], "black", 8, squash=0.74)
        head.tube([(s * 0.88, 0.75, -0.02), (s * 1.06, 1.10, -0.02)], [0.20, 0.14], "black", 7)
        head.tube([(s * 1.02, 1.03, -0.02), (s * 1.07, 1.12, -0.02)], [0.075, 0.05], "ember", 6)
        horn(head, [(s * 0.78, 0.15, 1.50), (s * 1.75, -0.35, 2.05), (s * 2.95, -0.45, 2.60), (s * 3.55, 0.25, 3.35), (s * 3.25, 1.30, 3.80), (s * 2.55, 1.95, 3.70)], [0.50, 0.47, 0.40, 0.29, 0.16, 0.02])
        horn(head, [(s * 1.05, 0.30, 0.55), (s * 1.75, 0.35, 0.50), (s * 2.25, 1.05, 0.10), (s * 2.00, 1.95, -0.25)], [0.27, 0.23, 0.14, 0.02], 7)
    # the nose that is left, the upper jaw, and what is in it
    head.tube([(0, 1.35, 0.42), (0, 1.88, 0.02), (0, 2.12, -0.22)], [0.24, 0.17, 0.10], "bone", 5)
    for s in (-1, 1):
        head.tube([(s * 0.11, 1.86, 0.02), (s * 0.13, 2.02, -0.04)], [0.085, 0.06], "black", 5)
    head.tube([(0, 0.35, -0.10), (0, 1.15, -0.22), (0, 1.80, -0.34), (0, 2.16, -0.42)], [0.72, 0.80, 0.62, 0.34], "bone", 10, squash=0.36)
    head.tube([(0, 0.35, -0.24), (0, 1.20, -0.40), (0, 1.80, -0.50)], [0.52, 0.56, 0.40], "flesh", 8, squash=0.24)
    teeth(head, [(math.sin(a) * 0.70, 0.95 + math.cos(a) * 1.10, -0.48) for a in (math.radians(-84 + 12 * k) for k in range(15))], -1, 0.88, 0.080)
    for s in (-1, 1):
        e = Part("eye." + ("r" if s > 0 else "l"), (s * 0.57, 1.40, 0.16), "head")
        e.tube([(0, -0.10, 0), (0, 0.10, 0), (0, 0.17, 0)], [0.14, 0.14, 0.06], "red", 8)
        e.tube([(0, 0.15, 0), (0, 0.19, 0)], [0.045, 0.03], "amber", 6)
        yield_parts.append(e)

    # ---- the jaw: it hangs, and there is a tongue in it that goes farther than one would like
    jaw = Part("jaw", (0, 0.25, -0.30), "head")
    for s in (-1, 1):
        jaw.tube(soft([(s * 0.98, -0.10, 0.20), (s * 1.00, 0.25, -0.28), (s * 0.86, 1.05, -0.55), (s * 0.50, 1.72, -0.70), (0, 1.95, -0.74)], 3), [0.19, 0.20, 0.20, 0.19, 0.18, 0.18, 0.18, 0.18, 0.18, 0.18, 0.19, 0.20, 0.20], "bone", 6)
        jaw.tube(soft([(s * 0.95, 0.0, 0.35), (s * 0.80, 0.35, -0.10), (s * 0.66, 0.90, -0.42)], 3), 0.07, "sinew", 5)
    jaw.tube([(0, 0.10, -0.42), (0, 0.95, -0.66), (0, 1.62, -0.76)], [0.62, 0.62, 0.40], "flesh", 8, squash=0.22)
    teeth(jaw, [(math.sin(a) * 0.72, 0.72 + math.cos(a) * 1.16, -0.60) for a in (math.radians(-78 + 13 * k) for k in range(13))], 1, 0.66, 0.075)
    tongue = Part("tongue", (0, 0.45, -0.42), "jaw")
    q = soft([(0, 0, 0, 0.30), (0, 0.75, 0.02, 0.27), (0, 1.55, -0.30, 0.22), (0, 1.95, -1.15, 0.17), (0.12, 1.80, -2.05, 0.11), (0.05, 1.95, -2.80, 0.03)], 4)
    tongue.tube([a[:3] for a in q], [a[3] * (1.0 if i % 2 else 1.10) for i, a in enumerate(q)], "sinew", 8, squash=0.72)

    larger(jaw, HEAD)
    larger(tongue, HEAD)
    for e in yield_parts:
        larger(e, HEAD)
    at = head.at.copy()
    larger(head, HEAD).at = at

    # ---- arms: as long as it is high. The hands are held out as one holds a tray, and from every finger something goes down
    out = [body, neck, head, *yield_parts, jaw, tongue]
    for s, n in ((-1, "l"), (1, "r")):
        arm = Part("arm." + n, (s * 4.05, 0.0, 8.65), "body")
        k = (s * 2.55, 0.55, -2.95)
        arm.limb((0, 0, 0), k, 0.46, 0.36, "bone", "rib", "conduit")
        arm.tube(soft([(s * 0.2, 0.45, -0.2), (s * 1.3, 0.85, -1.2), (s * 2.35, 0.80, -2.6)], 3), [0.10, 0.17, 0.24, 0.26, 0.22, 0.15, 0.08], "sinew", 6)
        arm.tube(soft([(0, -0.40, -0.1), (s * 1.0, -0.42, -1.7), (s * 2.4, 0.05, -2.9)], 3), 0.09, "cable", 5)
        fore = Part("fore." + n, k, "arm." + n)
        w = (s * 0.75, 2.95, 1.95)
        fore.tube([(-s * 0.28, -0.1, 0), (s * 0.28, 0.1, 0)], [0.42, 0.42], "rib", 9)
        fore.limb((0, 0, 0), w, 0.36, 0.24, "bone", "rib", "cable")
        fore.limb((s * 0.22, -0.05, -0.18), (w[0] + s * 0.16, w[1] - 0.10, w[2] - 0.18), 0.22, 0.16, "bone", "rib", "sinew")
        fore.tube(soft([(0, 0.3, -0.35), (s * 0.35, 1.5, 0.35), (s * 0.72, 2.75, 1.60)], 3), [0.10, 0.19, 0.23, 0.20, 0.14, 0.09, 0.05], "sinew", 6)
        hand = Part("hand." + n, w, "fore." + n)
        hand.tube([(0, -0.10, -0.05), (s * 0.02, 0.35, 0.05), (s * 0.04, 0.80, 0.02)], [0.24, 0.40, 0.44], "bone", 8, squash=0.42)
        for f in range(4):
            x = (f - 1.5) * 0.24
            l = (0.92, 1.12, 1.08, 0.86)[f]
            q = [(x + s * 0.04, 0.70, 0.04), (x * 1.5 + s * 0.05, 0.75 + l * 0.52, 0.30), (x * 1.8 + s * 0.05, 0.72 + l * 0.98, 0.22), (x * 1.9 + s * 0.05, 0.70 + l * 1.28, -0.12)]
            hand.tube(soft(q, 3), [0.10, 0.085, 0.08, 0.095, 0.075, 0.07, 0.08, 0.055, 0.035, 0.012], "bone", 6)
            tip = q[2]
            hand.tube(soft([tip, (tip[0] * 0.9, tip[1] + 0.05, tip[2] - 1.6), (tip[0] * 0.4 - s * 0.9, tip[1] - 0.6, tip[2] - 3.8), (-s * 2.6, tip[1] - 1.9, -5.6 + 0.2 * f)], 3), 0.028, "sinew" if f % 2 else "cable", 4)
        hand.tube(soft([(-s * 0.34, 0.15, 0.05), (-s * 0.62, 0.45, 0.30), (-s * 0.70, 0.85, 0.36), (-s * 0.62, 1.12, 0.12)], 3), [0.12, 0.11, 0.10, 0.095, 0.085, 0.08, 0.07, 0.05, 0.03, 0.012], "bone", 6)
        out += [arm, fore, hand]
    return out


yield_parts = []


def picture(path):
    """Something to look at while one is at it: from where one would stand in the hall."""
    import bpy
    from mathutils import Vector
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.samples, sc.cycles.use_denoising = 24, False
    sc.render.resolution_x, sc.render.resolution_y = 900, 900
    w = bpy.data.worlds.new("w")
    w.use_nodes = True
    w.node_tree.nodes["Background"].inputs[0].default_value = (0.05, 0.04, 0.08, 1)
    sc.world = w
    for at, col, much, size in (((6, 9, 14), (0.75, 0.55, 1.0), 2200, 3), ((-9, 6, 4), (0.55, 1.0, 0.65), 900, 3), ((0, 5, 2.5), (1.0, 0.3, 0.2), 500, 1), ((0, -4, 13), (0.8, 0.4, 1.0), 900, 4)):
        l = bpy.data.lights.new("l", "AREA")
        l.energy, l.color, l.size = much, col, size
        o = bpy.data.objects.new("l", l)
        o.location = at
        o.rotation_euler = (Vector((0, 0.5, 9)) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
        sc.collection.objects.link(o)
    c = bpy.data.objects.new("c", bpy.data.cameras.new("c"))
    c.location, c.data.lens = (5.5, 22.0, 5.0), 34
    c.rotation_euler = (Vector((0, 0.5, 9.0)) - Vector(c.location)).to_track_quat("-Z", "Y").to_euler()
    sc.collection.objects.link(c)
    sc.camera = c
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)


def main():
    clear()
    print(f"effigy: {save(os.path.join(OUT, 'effigy.glb'), effigy(), os.path.join(OUT, 'husk.png'))} triangles")
    if len(sys.argv) > 1:
        picture(os.path.abspath(sys.argv[1]))


if __name__ == "__main__":
    main()
