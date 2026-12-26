"""The Husbandry, modelled. Run with a Python that has `bpy`:

    python tools/blender/machines.py [name ...]

Writes godot/assets/machines/<name>.glb and the shared atlas, and keeps the .blend
scenes beside this file. Pieces are named for their joints: the game finds `hip2` or
`jaw` and moves it; nothing here is animated by hand.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import Part, atlas, clear, save  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
OUT = os.path.join(ROOT, "godot", "assets", "machines")


def arc(c, r, a, b, n, plane="yz"):
    out = []
    for i in range(n + 1):
        t = math.radians(a + (b - a) * i / n)
        u, v = math.cos(t) * r, math.sin(t) * r
        out.append((c[0] + u, c[1], c[2] + v) if plane == "xz" else ((c[0] + u, c[1] + v, c[2]) if plane == "xy" else (c[0], c[1] + u, c[2] + v)))
    return out


def shepherd():
    """It walks on three stilts and carries what it gathers inside its own ribs."""
    body = Part("body", (0, 0, 2.75))
    body.tube([(0, 0, -0.55), (0, 0, -0.30), (0, 0, 0.0), (0, 0, 0.35), (0, 0, 0.60)], [0.16, 0.34, 0.44, 0.36, 0.20], "plate", 8)
    body.tube([(0, 0, 0.05), (0, 0, 0.16)], [0.50, 0.47], "rib", 8)
    body.tube([(0, 0, 0.36), (0, 0, 0.44)], [0.40, 0.36], "brass", 8)
    body.ribs(6, -0.35, -1.45, 0.52, 0.52, "bone", 0.10, 0.042)
    body.spine([(0, -0.44, 0.35), (0, -0.52, 0.0), (0, -0.56, -0.4), (0, -0.53, -0.8), (0, -0.44, -1.2), (0, -0.30, -1.5)], 0.17)
    for s in (-1, 1):
        body.tube([(s * 0.30, 0.10, 0.30), (s * 0.55, 0.05, 0.10), (s * 0.52, -0.10, -0.40), (s * 0.25, -0.30, -0.70)], [0.05, 0.065, 0.055, 0.04], "conduit", 6)
        body.tube([(s * 0.16, 0.34, 0.15), (s * 0.30, 0.42, -0.15), (s * 0.18, 0.30, -0.45)], 0.035, "sinew", 5)
        body.box((s * 0.36, -0.22, 0.48), (0.16, 0.26, 0.30), "rust", (18, s * 14, 0), 0.7)
        body.tube([(s * 0.36, -0.30, 0.62), (s * 0.40, -0.42, 0.98), (s * 0.38, -0.40, 1.20)], [0.06, 0.055, 0.07], "rust", 6)
    body.box((0, 0.40, 0.10), (0.20, 0.06, 0.13), "tag")
    body.box((0, 0.30, -0.30), (0.34, 0.16, 0.22), "flesh", (12, 0, 0), 0.8)

    head = Part("head", (0, 0.10, 0.62), "body")
    head.spine([(0, 0, 0), (0, 0.16, 0.22), (0, 0.36, 0.40), (0, 0.58, 0.46)], 0.15)
    head.tube([(0, 0.55, 0.50), (0, 0.66, 0.50), (0, 0.86, 0.46), (0, 1.10, 0.36), (0, 1.26, 0.26)], [0.10, 0.23, 0.25, 0.17, 0.07], "bone", 8, squash=0.86)
    head.tube([(0, 0.62, 0.62), (0, 0.80, 0.72), (0, 1.00, 0.64)], [0.10, 0.16, 0.05], "plate", 6)
    for s in (-1, 1):
        head.tube([(s * 0.13, 0.98, 0.44), (s * 0.16, 1.05, 0.42)], [0.075, 0.055], "black", 6)
        head.tube([(s * 0.145, 1.02, 0.435), (s * 0.165, 1.062, 0.42)], [0.045, 0.032], "red", 6)
        head.tube([(s * 0.20, 0.72, 0.52), (s * 0.34, 0.60, 0.62), (s * 0.44, 0.40, 0.90), (s * 0.40, 0.24, 1.14)], [0.05, 0.05, 0.035, 0.012], "bone", 5)
        head.tube([(s * 0.10, 0.80, 0.28), (s * 0.12, 0.60, 0.16), (s * 0.08, 0.30, 0.08)], 0.028, "cable", 4)
    head.box((0, 1.02, 0.22), (0.22, 0.30, 0.10), "teeth", (-22, 0, 0))

    parts = [body, head]
    for i in range(3):
        a = math.radians(90 + 60 + i * 120)
        c, s = math.cos(a), math.sin(a)
        hip = Part(f"hip{i}", (c * 0.36, s * 0.36, 0.05), "body")
        hip.tube([(0, 0, -0.05), (0, 0, 0.10)], [0.17, 0.14], "rib", 8)
        k = (c * 1.02, s * 1.02, 0.62)
        hip.limb((0, 0, 0), k, 0.12, 0.09, "bone")
        hip.tube([(c * 0.10, s * 0.10, -0.14), (c * 0.6, s * 0.6, 0.10), (k[0], k[1], k[2] - 0.10)], [0.03, 0.045, 0.03], "sinew", 5)
        knee = Part(f"knee{i}", k, f"hip{i}")
        knee.tube([(0, 0, -0.10), (0, 0, 0.12)], [0.13, 0.10], "plate", 8)
        f = (c * 0.55, s * 0.55, -3.42)
        knee.limb((0, 0, 0), (f[0] * 0.86, f[1] * 0.86, f[2] * 0.86), 0.10, 0.06, "rust", "brass")
        knee.tube([(f[0] * 0.80, f[1] * 0.80, f[2] * 0.80), (f[0] * 0.93, f[1] * 0.93, f[2] * 0.93), f], [0.075, 0.06, 0.02], "chrome", 5)
        for t in (-0.5, 0.5):
            b = a + t
            knee.tube([(f[0] * 0.95, f[1] * 0.95, f[2] * 0.955), (f[0] + math.cos(b) * 0.24, f[1] + math.sin(b) * 0.24, f[2] + 0.02)], [0.04, 0.012], "bone", 4)
        parts += [hip, knee]
    for i in range(4):
        s = -1 if i % 2 == 0 else 1
        y = 0.30 if i < 2 else -0.12
        arm = Part(f"arm{i}", (s * 0.42, y, 0.20), "body")
        arm.tube([(-s * 0.06, 0, 0), (s * 0.08, 0, 0)], [0.09, 0.11], "brass", 6)
        e = (s * 0.42, 0.30, -0.55)
        arm.limb((0, 0, 0), e, 0.07, 0.05, "bone")
        fore = Part(f"fore{i}", e, f"arm{i}")
        w = (-s * 0.12, 0.42, -0.70)
        fore.limb((0, 0, 0), w, 0.055, 0.035, "chrome", "rust")
        fore.hook(w, 0.42 if i < 2 else 0.30, "chrome", 1.57)
        parts += [arm, fore]
    return parts


def thresher():
    """Something that was a harvester, remembering a dog."""
    body = Part("body", (0, 0, 0.78))
    body.spine([(0, 0.62, 0.10), (0, 0.38, 0.20), (0, 0.10, 0.22), (0, -0.20, 0.18), (0, -0.48, 0.10), (0, -0.66, 0.0)], 0.17)
    body.tube([(0, 0.62, -0.02), (0, 0.45, -0.02), (0, 0.10, -0.06), (0, -0.25, 0.0), (0, -0.55, 0.0)], [0.12, 0.24, 0.23, 0.13, 0.15], "sinew", 8)
    body.ribs(5, 0.10, -0.12, 0.27, 0.10, "bone", 0.3, 0.02)
    for i in range(5):
        y = 0.46 - i * 0.13
        for s in (-1, 1):
            body.tube([(0, y, 0.18), (s * 0.24, y - 0.02, 0.10), (s * 0.27, y - 0.05, -0.10), (s * 0.12, y - 0.07, -0.24)], [0.03, 0.03, 0.026, 0.012], "bone", 4)
    body.box((0, 0.36, 0.30), (0.30, 0.34, 0.10), "rust", (8, 0, 0), 0.8)
    body.box((0, -0.52, 0.10), (0.34, 0.26, 0.24), "plate", (-10, 0, 0), 0.8)
    for s in (-1, 1):
        body.tube([(s * 0.12, -0.20, 0.26), (s * 0.18, -0.40, 0.36), (s * 0.16, -0.62, 0.34)], [0.04, 0.05, 0.06], "rust", 6)
    head = Part("head", (0, 0.66, 0.16), "body")
    head.tube([(0, 0, 0), (0, 0.14, 0.05), (0, 0.24, 0.05)], [0.10, 0.12, 0.09], "cable", 6)
    head.tube([(0, 0.18, 0.08), (0, 0.32, 0.10), (0, 0.52, 0.05), (0, 0.74, 0.0)], [0.11, 0.17, 0.13, 0.06], "bone", 6, squash=0.7)
    head.box((0, 0.52, -0.02), (0.20, 0.40, 0.07), "teeth")
    for s in (-1, 1):
        head.tube([(s * 0.11, 0.42, 0.11), (s * 0.135, 0.47, 0.11)], [0.045, 0.03], "red", 6)
        head.tube([(s * 0.10, 0.26, 0.16), (s * 0.15, 0.12, 0.30), (s * 0.13, 0.04, 0.38)], [0.035, 0.025, 0.006], "chrome", 4)
    jaw = Part("jaw", (0, 0.24, 0.0), "head")
    jaw.box((0, 0.24, -0.06), (0.17, 0.44, 0.05), "rust", (-6, 0, 0), 0.9)
    for s in (-1, 1):
        jaw.tube([(s * 0.09, 0.05, 0.0), (s * 0.08, 0.28, -0.04), (s * 0.05, 0.46, -0.03)], [0.03, 0.025, 0.012], "bone", 4)
    saw = Part("saw", (0, 0.42, -0.02), "jaw")
    ring = arc((0, 0, 0), 0.12, 0, 360, 12)
    saw.tube([(-0.012, 0, 0), (0.012, 0, 0)], 0.125, "chrome", 12)
    for p in ring[:-1]:
        saw.box((0, p[1] * 1.12, p[2] * 1.12), (0.014, 0.05, 0.05), "chrome", (math.degrees(math.atan2(p[2], p[1])) + 30, 0, 0))
    tail = Part("tail", (0, -0.66, 0.06), "body")
    tail.spine([(0, 0, 0), (0, -0.16, 0.05), (0, -0.32, 0.14), (0, -0.46, 0.26), (0, -0.56, 0.42)], 0.09)
    tail.tube([(0, -0.55, 0.40), (0, -0.62, 0.55), (0, -0.60, 0.70)], [0.03, 0.022, 0.004], "chrome", 4)
    parts = [body, head, jaw, saw, tail]
    for i in range(4):
        s = -1 if i % 2 == 0 else 1
        front = i < 2
        y = 0.42 if front else -0.50
        hip = Part(f"hip{i}", (s * 0.22, y, 0.02), "body")
        k = (s * 0.10, -0.12 if front else 0.16, -0.34)
        hip.tube([(-s * 0.03, 0, 0.0), (s * 0.06, 0, 0)], [0.10, 0.08], "brass", 6)
        hip.limb((0, 0, 0), k, 0.085, 0.05, "plate" if front else "rust")
        knee = Part(f"knee{i}", k, f"hip{i}")
        f = (0, 0.10 if front else -0.06, -0.44)
        knee.limb((0, 0, 0), (f[0], f[1] * 0.9, f[2] * 0.9), 0.05, 0.03, "bone", "rust")
        for t in (-0.06, 0.0, 0.06):
            knee.tube([(t * 0.4, f[1] * 0.92, f[2] * 0.92), (t, f[1] + 0.13, f[2] + 0.01)], [0.022, 0.004], "chrome", 4)
        parts += [hip, knee]
    return parts


def counter():
    """An eye, and the lamp it needs."""
    body = Part("body", (0, 0, 0))
    body.tube([(0, -0.26, 0), (0, -0.16, 0), (0, 0.0, 0), (0, 0.16, 0), (0, 0.24, 0)], [0.10, 0.23, 0.29, 0.23, 0.17], "plate", 10)
    body.tube([(0, 0.20, 0), (0, 0.27, 0)], [0.20, 0.19], "brass", 10)
    body.tube([(0, 0.25, 0), (0, 0.285, 0)], [0.155, 0.12], "black", 10)
    body.tube([(0, -0.24, 0.05), (0, -0.40, 0.14), (0, -0.46, 0.30)], [0.06, 0.05, 0.07], "rust", 6)
    for i in range(6):
        a = math.tau * i / 6
        body.box((math.cos(a) * 0.27, -0.04, math.sin(a) * 0.27), (0.07, 0.20, 0.07), "rust", (0, -math.degrees(a), 0), 0.8)
    iris = Part("iris", (0, 0.27, 0), "body")
    iris.tube([(0, 0.0, 0), (0, 0.035, 0)], [0.115, 0.085], "amber", 10)
    iris.tube([(0, 0.03, 0), (0, 0.045, 0)], [0.045, 0.035], "black", 8)
    parts = [body, iris]
    for i, r in enumerate((0.42, 0.52)):
        ring = Part(f"ring{i}", (0, 0, 0), "body")
        pts = arc((0, 0, 0), r, 0, 330, 16, "xz" if i == 0 else "xy")
        ring.tube(pts, 0.022, "chrome" if i == 0 else "bone", 5)
        for p in pts[::4]:
            ring.box(p, (0.07, 0.07, 0.07), "brass")
        parts.append(ring)
    for i in range(6):
        a = math.tau * i / 6 + 0.3
        t = Part(f"cord{i}", (math.cos(a) * 0.14, math.sin(a) * 0.14 - 0.04, -0.24), "body")
        n = 0.55 + 0.25 * (i % 3)
        t.tube([(0, 0, 0), (0.02, 0, -n * 0.33), (-0.02, 0.01, -n * 0.66), (0.01, 0, -n)], [0.022, 0.018, 0.014, 0.008], "sinew" if i % 2 else "cable", 4)
        if i % 2 == 0:
            t.box((0.01, 0, -n - 0.03), (0.05, 0.012, 0.07), "tag")
        parts.append(t)
    return parts


def suture():
    """It mends. It does not ask with what."""
    body = Part("body", (0, 0, 0.86))
    body.tube([(0, -0.50, 0.12), (0, -0.36, 0.18), (0, -0.10, 0.16), (0, 0.12, 0.08), (0, 0.26, 0.0)], [0.14, 0.31, 0.30, 0.18, 0.13], "hide", 8)
    body.tube([(0, -0.40, 0.30), (0, -0.20, 0.42), (0, 0.02, 0.34)], [0.10, 0.15, 0.08], "bone", 6)
    body.box((0, -0.26, 0.10), (0.66, 0.06, 0.10), "scar")
    body.spine([(0, -0.54, 0.10), (0, -0.44, 0.40), (0, -0.22, 0.54), (0, 0.02, 0.44), (0, 0.20, 0.20)], 0.11)
    for s in (-1, 1):
        body.tube([(s * 0.18, -0.36, 0.40), (s * 0.24, -0.38, 0.62)], [0.075, 0.075], "glass", 6)
        body.tube([(s * 0.18, -0.36, 0.42), (s * 0.23, -0.375, 0.56)], [0.05, 0.05], "red" if s < 0 else "cyan", 6)
        body.tube([(s * 0.24, -0.38, 0.62), (s * 0.20, -0.10, 0.60), (s * 0.12, 0.16, 0.24)], 0.02, "sinew", 4)
    head = Part("head", (0, 0.26, 0.04), "body")
    head.tube([(0, 0, 0), (0, 0.10, 0.05), (0, 0.22, 0.05), (0, 0.30, 0.0)], [0.10, 0.14, 0.12, 0.05], "plate", 8)
    for i in range(5):
        a = math.radians(-60 + i * 30)
        head.tube([(math.sin(a) * 0.09, 0.20, 0.06 + math.cos(a) * 0.05), (math.sin(a) * 0.10, 0.25, 0.06 + math.cos(a) * 0.055)], [0.026, 0.018], "amber", 5)
    head.box((0, 0.25, -0.06), (0.12, 0.10, 0.06), "teeth")
    parts = [body, head]
    for i in range(6):
        s = -1 if i % 2 == 0 else 1
        y = 0.12 - (i // 2) * 0.24
        fan = 0.34 - (i // 2) * 0.36
        hip = Part(f"hip{i}", (s * 0.20, y, 0.06), "body")
        k = (s * 0.52, fan * 0.7, 0.42)
        hip.tube([(0, 0, 0), (s * 0.07, 0, 0.02)], [0.075, 0.06], "rib", 6)
        hip.limb((0, 0, 0), k, 0.06, 0.04, "bone")
        knee = Part(f"knee{i}", k, f"hip{i}")
        f = (s * 0.40, fan * 0.55, -1.34)
        knee.limb((0, 0, 0), (f[0] * 0.8, f[1] * 0.8, f[2] * 0.8), 0.045, 0.028, "chrome", "rust")
        knee.tube([(f[0] * 0.78, f[1] * 0.78, f[2] * 0.78), f], [0.03, 0.005], "chrome", 4)
        parts += [hip, knee]
    for i in range(2):
        s = -1 if i == 0 else 1
        arm = Part(f"arm{i}", (s * 0.13, 0.30, -0.04), "body")
        e = (s * 0.20, 0.30, 0.12)
        arm.limb((0, 0, 0), e, 0.04, 0.03, "plate")
        fore = Part(f"fore{i}", e, f"arm{i}")
        fore.limb((0, 0, 0), (-s * 0.10, 0.28, -0.26), 0.03, 0.02, "chrome", "brass")
        if i == 0:
            fore.tube([(-s * 0.10, 0.28, -0.26), (-s * 0.13, 0.38, -0.40), (-s * 0.11, 0.42, -0.54)], [0.012, 0.009, 0.002], "chrome", 4)
        else:
            fore.box((-s * 0.12, 0.34, -0.33), (0.02, 0.05, 0.22), "chrome", (28, 0, 0), 0.4)
        parts += [arm, fore]
    return parts


def heart():
    """What all the pipes lead to."""
    base = Part("base", (0, 0, 0))
    for i in range(8):
        a = math.tau * i / 8
        c, s = math.cos(a), math.sin(a)
        base.tube([(c * 5.2, s * 5.2, -6.0), (c * 4.6, s * 4.6, -3.0), (c * 3.2, s * 3.2, -1.2), (c * 2.2, s * 2.2, -0.2)], [0.55, 0.42, 0.34, 0.26], "conduit" if i % 2 else "rib", 7)
        base.tube([(c * 2.0, s * 2.0, 1.4), (c * 3.6, s * 3.6, 3.6), (c * 4.4, s * 4.4, 7.0)], [0.22, 0.32, 0.42], "bone" if i % 2 else "conduit", 6)
    base.tube([(0, 0, -5.0), (0, 0, -3.4), (0, 0, -2.6)], [1.7, 1.2, 1.5], "rust", 10)
    for i in range(12):
        a = math.tau * i / 12
        base.box((math.cos(a) * 1.55, math.sin(a) * 1.55, -2.7), (0.3, 0.5, 0.5), "brass", (0, 0, math.degrees(a)))
    core = Part("core", (0, 0, 0), "base")
    core.tube([(0.2, 0, -2.3), (0.1, 0, -1.7), (0, 0, -0.7), (-0.1, 0.1, 0.3), (0.1, 0.0, 1.1), (0.2, 0, 1.6)], [0.4, 1.15, 1.75, 1.85, 1.35, 0.6], "flesh", 10)
    for i in range(7):
        a = math.tau * i / 7
        p = []
        for j in range(7):
            z = -2.0 + j * 0.58
            r = [1.0, 1.62, 1.86, 1.94, 1.76, 1.34, 0.6][j]
            p.append((math.cos(a + j * 0.13) * r, math.sin(a + j * 0.13) * r, z))
        core.tube(p, [0.10, 0.16, 0.20, 0.20, 0.17, 0.12, 0.06], "sinew", 5)
    core.box((0, -1.86, 0.1), (0.9, 0.12, 0.6), "scar")
    parts = [base, core]
    for i in range(4):
        a = math.tau * i / 4 + 0.4
        c, s = math.cos(a), math.sin(a)
        v = Part(f"valve{i}", (c * 0.7, s * 0.7, 1.35), "base")
        v.tube([(0, 0, 0), (c * 0.15, s * 0.15, 0.7), (c * 0.7, s * 0.7, 1.5), (c * 0.9, s * 0.9, 2.6)], [0.36, 0.30, 0.34, 0.26], "sinew" if i % 2 else "flesh", 7)
        v.tube([(c * 0.12, s * 0.12, 0.55), (c * 0.2, s * 0.2, 0.75)], [0.42, 0.42], "brass", 8)
        parts.append(v)
    for i in range(2):
        r = Part(f"ring{i}", (0, 0, 0), "base")
        pts = arc((0, 0, 0), 2.5 + i * 0.45, 0, 300, 20, "xy")
        r.tube(pts, 0.10, "chrome" if i else "rust", 5)
        for p in pts[::3]:
            r.box((p[0], p[1], p[2]), (0.34, 0.34, 0.6), "plate")
        parts.append(r)
    return parts


def arm():
    """Hung from a ceiling over somewhere to lie down."""
    base = Part("base", (0, 0, 0))
    base.tube([(0, 0, 0), (0, 0, -0.10), (0, 0, -0.35)], [0.40, 0.34, 0.20], "plate", 8)
    base.tube([(0, 0, -0.08), (0, 0, -0.16)], [0.38, 0.38], "brass", 8)
    turn = Part("turn", (0, 0, -0.36), "base")
    turn.tube([(0, 0, 0.04), (0, 0, -0.18)], [0.17, 0.21], "rib", 8)
    upper = Part("upper", (0, 0, -0.18), "turn")
    upper.tube([(-0.12, 0, 0), (0.12, 0, 0)], 0.13, "brass", 8)
    upper.limb((0, 0, 0), (0, 0.95, -0.55), 0.11, 0.08, "bone")
    upper.tube([(0.08, 0.05, 0.10), (0.10, 0.5, -0.12), (0.06, 0.92, -0.42)], [0.03, 0.045, 0.03], "sinew", 5)
    fore = Part("fore", (0, 0.95, -0.55), "upper")
    fore.tube([(-0.10, 0, 0), (0.10, 0, 0)], 0.10, "plate", 8)
    fore.limb((0, 0, 0), (0, -0.15, -1.05), 0.08, 0.05, "chrome", "rust")
    wrist = Part("wrist", (0, -0.15, -1.05), "fore")
    wrist.tube([(0, 0, 0.03), (0, 0, -0.08), (0, 0, -0.14)], [0.07, 0.10, 0.06], "brass", 8)
    for i in range(4):
        a = math.tau * i / 4
        c, s = math.cos(a), math.sin(a)
        wrist.tube([(c * 0.06, s * 0.06, -0.10), (c * 0.14, s * 0.14, -0.22), (c * 0.07, s * 0.07, -0.44)], [0.016, 0.014, 0.003], "chrome", 4)
    wrist.tube([(0, 0, -0.12), (0, 0, -0.20)], [0.035, 0.03], "amber", 6)
    return [base, turn, upper, fore, wrist]


def gantry():
    """A chandelier of hooks that goes round on a rail."""
    base = Part("base", (0, 0, 0))
    for s in (-1, 1):
        base.tube([(-3.4, s * 0.45, 0), (3.4, s * 0.45, 0)], 0.08, "rust", 5)
    for i in range(7):
        base.box((-3.3 + i * 1.1, 0, 0.12), (0.16, 1.2, 0.14), "plate")
    cart = Part("carriage", (0, 0, -0.10), "base")
    cart.box((0, 0, -0.12), (0.9, 1.0, 0.24), "plate", (0, 0, 0), 0.85)
    cart.tube([(0, 0, -0.2), (0, 0, -0.62)], [0.22, 0.16], "rib", 8)
    cart.box((0, 0.42, -0.16), (0.24, 0.06, 0.15), "tag")
    for s in (-1, 1):
        cart.tube([(s * 0.3, 0, -0.1), (s * 0.36, 0.2, -0.5), (s * 0.12, 0.1, -0.66)], 0.035, "sinew", 5)
    wheel = Part("wheel", (0, 0, -0.68), "carriage")
    pts = arc((0, 0, 0), 0.95, 0, 360, 16, "xy")
    wheel.tube(pts, 0.05, "bone", 5, False)
    parts = [base, cart, wheel]
    for i in range(6):
        a = math.tau * i / 6
        wheel.tube([(0, 0, 0.06), (math.cos(a) * 0.95, math.sin(a) * 0.95, 0)], [0.05, 0.035], "rust", 4)
        h = Part(f"hook{i}", (math.cos(a) * 0.95, math.sin(a) * 0.95, 0), "wheel")
        n = 0.7 + 0.35 * (i % 2)
        for j in range(int(n / 0.12)):
            h.box((0, 0, -0.06 - j * 0.12), (0.055, 0.022, 0.11) if j % 2 else (0.022, 0.055, 0.11), "chrome")
        h.hook((0, 0, -n), 0.5, "chrome", a)
        parts.append(h)
    return parts


def maw():
    """The end of the line."""
    base = Part("base", (0, 0, 0))
    for s in (-1, 1):
        base.box((s * 1.7, 0, 1.6), (0.5, 1.4, 5.2), "rust")
        base.tube([(s * 1.7, 0.75, 0.0), (s * 1.95, 0.85, 1.8), (s * 1.6, 0.75, 3.6)], [0.14, 0.18, 0.12], "conduit", 6)
        base.spine([(s * 1.42, 0.7, -0.6), (s * 1.42, 0.78, 0.4), (s * 1.42, 0.8, 1.4), (s * 1.42, 0.76, 2.4), (s * 1.42, 0.7, 3.4)], 0.24)
    base.box((0, 0, 4.3), (4.2, 1.5, 0.5), "plate")
    for i in range(5):
        base.box((-1.4 + i * 0.7, 0.76, 4.3), (0.2, 0.1, 0.24), "red")
    upper = Part("upper", (0, 0, 3.2), "base")
    upper.box((0, 0, 0), (2.8, 1.3, 0.9), "plate", (0, 0, 0), 0.94)
    for s in (-0.8, 0.0, 0.8):
        upper.tube([(s, 0, 0.4), (s, 0, 1.4)], 0.13, "chrome", 8)
    for i in range(9):
        for y in (-0.45, 0.0, 0.45):
            upper.box((-1.2 + i * 0.3, y, -0.72), (0.22, 0.26, 0.60), "bone", (180, 0, 0), 0.12)
    lower = Part("lower", (0, 0, -0.5), "base")
    lower.box((0, 0, 0), (2.8, 1.3, 0.7), "rust")
    lower.box((0, 0, 0.36), (2.5, 1.1, 0.06), "flesh")
    for i in range(8):
        for y in (-0.22, 0.22):
            lower.box((-1.05 + i * 0.3, y, 0.55), (0.2, 0.24, 0.46), "bone", (0, 0, 0), 0.12)
    return [base, upper, lower]


def crane():
    """Scrap goes up, scrap comes down."""
    base = Part("base", (0, 0, 0))
    base.tube([(0, 0, 0), (0, 0, 0.5), (0, 0, 5.4)], [1.0, 0.6, 0.42], "rust", 8)
    turn = Part("turn", (0, 0, 5.4), "base")
    turn.tube([(0, 0, -0.1), (0, 0, 0.3)], [0.65, 0.6], "brass", 10)
    turn.box((0, -0.3, 0.9), (1.3, 1.5, 1.1), "plate", (0, 0, 0), 0.85)
    turn.box((0, 0.46, 1.0), (0.8, 0.06, 0.5), "amber")
    for s in (-1, 1):
        turn.tube([(s * 0.4, 0.3, 0.6), (s * 0.3, 2.6, 1.9), (s * 0.12, 4.8, 2.5)], [0.12, 0.10, 0.07], "bone", 5)
    for i in range(6):
        y = 0.8 + i * 0.7
        turn.tube([(-0.38, y, 0.8 + i * 0.28), (0.38, y + 0.35, 1.0 + i * 0.28)], 0.04, "rust", 4)
    drop = Part("drop", (0, 4.8, 2.4), "turn")
    for i in range(16):
        drop.box((0, 0, -0.10 - i * 0.2), (0.10, 0.04, 0.18) if i % 2 else (0.04, 0.10, 0.18), "chrome")
    claw = Part("claw", (0, 0, -3.3), "drop")
    claw.tube([(0, 0, 0.1), (0, 0, -0.2)], [0.3, 0.42], "plate", 8)
    parts = [base, turn, drop, claw]
    for i in range(5):
        a = math.tau * i / 5
        c, s = math.cos(a), math.sin(a)
        t = Part(f"tine{i}", (c * 0.34, s * 0.34, -0.2), "claw")
        t.tube([(0, 0, 0), (c * 0.40, s * 0.40, -0.35), (c * 0.34, s * 0.34, -0.80), (-c * 0.02, -s * 0.02, -1.12)], [0.08, 0.09, 0.07, 0.01], "rust", 5)
        parts.append(t)
    return parts


def sails():
    """A windmill's four arms, turning in the plane it faces."""
    hub = Part("rotor", (0, 0, 0))
    hub.tube([(0, -0.5, 0), (0, 0.2, 0), (0, 0.36, 0)], [0.16, 0.26, 0.12], "wood", 8)
    for i in range(4):
        a = math.radians(i * 90 + 8)
        c, s = math.cos(a), math.sin(a)
        q = math.degrees(a)
        hub.tube([(0, 0.05, 0), (c * 6.2, 0.05, s * 6.2)], [0.13, 0.06], "wood", 5)
        for j in range(8):
            r = 1.2 + j * 0.66
            hub.box((c * r + -s * 0.62, 0.05, s * r + c * 0.62), (0.05, 0.05, 1.3), "wood", (0, -q, 0))
        for e in (0.0, 1.24):
            hub.tube([(c * 1.2 - s * e, 0.05, s * 1.2 + c * e), (c * 5.9 - s * e, 0.05, s * 5.9 + c * e)], 0.035, "wood", 4)
        for j in range(3):
            r = 1.98 + j * 1.6
            hub.box((c * r - s * 0.62, 0.01, s * r + c * 0.62), (1.56, 0.02, 1.2), "sail", (0, -q, 0))
    return [hub]


def wheel():
    """A waterwheel, its axle along the way it faces."""
    r = Part("rotor", (0, 0, 0))
    r.tube([(0, -0.9, 0), (0, 0.9, 0)], 0.16, "wood", 8)
    for y in (-0.62, 0.62):
        r.tube([(p[0], y, p[2]) for p in arc((0, 0, 0), 2.2, 0, 360, 16, "xz")], 0.09, "wood", 4, False)
        for i in range(8):
            a = math.tau * i / 8
            r.tube([(0, y, 0), (math.cos(a) * 2.2, y, math.sin(a) * 2.2)], 0.06, "wood", 4)
    for i in range(16):
        a = math.tau * i / 16
        r.box((math.cos(a) * 2.2, 0, math.sin(a) * 2.2), (0.62, 1.3, 0.06), "wood", (0, -math.degrees(a) + 14, 0))
        if i % 4 == 0:
            r.box((math.cos(a) * 0.4, 0.66, math.sin(a) * 0.4), (0.3, 0.05, 0.12), "rust", (0, -math.degrees(a), 0))
    return [r]


def winder():
    """The wheels at the head of a shaft, and the cage they let down."""
    base = Part("base", (0, 0, 0))
    for s in (-1, 1):
        base.tube([(s * 0.9, -1.4, -2.6), (s * 0.55, -0.2, 0.0)], 0.12, "rust", 5)
        base.tube([(s * 0.9, 1.4, -2.6), (s * 0.55, 0.2, 0.0)], 0.12, "rust", 5)
        base.box((s * 0.55, 0, 0), (0.24, 0.5, 0.3), "plate")
    base.box((0, 0, -2.6), (2.4, 3.2, 0.16), "plate")
    w = Part("rotor", (0, 0, 0), "base")
    w.tube([(-0.7, 0, 0), (0.7, 0, 0)], 0.10, "chrome", 8)
    for x in (-0.28, 0.28):
        w.tube([(x, p[1], p[2]) for p in arc((0, 0, 0), 1.7, 0, 360, 16)], 0.09, "rust", 5, False)
        for i in range(8):
            a = math.tau * i / 8
            w.tube([(x * 0.5, 0, 0), (x, math.cos(a) * 1.7, math.sin(a) * 1.7)], 0.045, "plate", 4)
    for i in range(16):
        a = math.tau * i / 16
        w.box((0, math.cos(a) * 1.66, math.sin(a) * 1.66), (0.56, 0.3, 0.05), "cable", (math.degrees(a) + 90, 0, 0))
    cage = Part("cage", (0, 0, -5.0), "base")
    for s in (-1, 1):
        for t in (-1, 1):
            cage.tube([(s * 0.7, t * 0.7, -1.1), (s * 0.7, t * 0.7, 1.0), (0, 0, 1.5)], 0.05, "rust", 4)
    cage.box((0, 0, -1.12), (1.6, 1.6, 0.1), "plate")
    cage.box((0, 0, 1.02), (1.6, 1.6, 0.08), "rust")
    cage.tube([(0, 0, 1.45), (0, 0, 4.4)], 0.04, "cable", 4)
    cage.box((0.74, 0, -0.3), (0.05, 1.4, 1.0), "conduit")
    cage.tube([(0, 0, 0.94), (0, 0, 0.78)], [0.08, 0.05], "amber", 6)
    return [base, w, cage]


def drill():
    """It has been going down for longer than anyone has been counting."""
    base = Part("base", (0, 0, 0))
    base.tube([(0, 0, 0.6), (0, 0, 0.0), (0, 0, -0.8)], [2.2, 2.4, 1.5], "plate", 12)
    for i in range(6):
        a = math.tau * i / 6
        c, s = math.cos(a), math.sin(a)
        base.tube([(c * 2.2, s * 2.2, 0.2), (c * 2.6, s * 2.6, -2.0), (c * 1.8, s * 1.8, -4.2)], [0.16, 0.2, 0.12], "conduit" if i % 2 else "bone", 6)
    turn = Part("rotor", (0, 0, -0.8), "base")
    turn.tube([(0, 0, 0), (0, 0, -9.0)], 0.62, "chrome", 10)
    for i in range(10):
        turn.tube([(0, 0, -0.6 - i * 0.85), (0, 0, -0.86 - i * 0.85)], [0.74, 0.70], "brass" if i % 3 == 0 else "rust", 10)
    for k in range(3):
        a0 = math.tau * k / 3
        pts = []
        for i in range(22):
            a = a0 + i * 0.52
            r = 0.7 + min(i, 10) * 0.10
            pts.append((math.cos(a) * r, math.sin(a) * r, -8.6 - i * 0.30))
        turn.tube(pts, [0.22] * 18 + [0.19, 0.15, 0.10, 0.03], "rust", 5)
        for p in pts[2::3]:
            turn.box(p, (0.34, 0.34, 0.42), "teeth")
    turn.tube([(0, 0, -9.0), (0, 0, -12.0), (0, 0, -15.4)], [0.62, 0.9, 0.06], "plate", 8)
    for i in range(8):
        a = math.tau * i / 8
        turn.tube([(math.cos(a) * 0.95, math.sin(a) * 0.95, -11.6), (math.cos(a + 0.5) * 0.9, math.sin(a + 0.5) * 0.9, -12.8), (math.cos(a + 1.0) * 0.35, math.sin(a + 1.0) * 0.35, -14.6)], [0.05, 0.12, 0.03], "bone", 4)
    for i in range(4):
        a = math.tau * i / 4
        turn.box((math.cos(a) * 0.64, math.sin(a) * 0.64, -2.0), (0.14, 0.14, 0.4), "ember", (0, 0, math.degrees(a)))
    return [base, turn]


def lens():
    """What a lighthouse keeps burning."""
    r = Part("rotor", (0, 0, 0))
    r.tube([(0, 0, -0.9), (0, 0, -0.7)], [0.9, 0.8], "brass", 10)
    r.tube([(0, 0, 0.7), (0, 0, 0.95)], [0.8, 0.4], "brass", 10)
    r.tube([(0, 0, -0.4), (0, 0, 0.4)], [0.22, 0.22], "amber", 8)
    for i in range(6):
        a = math.tau * i / 6
        c, s = math.cos(a), math.sin(a)
        r.tube([(c * 0.75, s * 0.75, -0.7), (c * 0.75, s * 0.75, 0.7)], 0.05, "brass", 5)
    for s in (-1, 1):
        for k in (0.62, 0.44, 0.26):
            r.tube([(p[0], s * (0.66 + 0.02 / k), p[2]) for p in arc((0, 0, 0), k, 0, 360, 12, "xz")], 0.05, "glass", 4, False)
        r.tube([(0, s * 0.66, 0), (0, s * 0.72, 0)], [0.2, 0.14], "glass", 8)
    return [r]


def engine():
    """A locomotive, two carriages behind it."""
    b = Part("body", (0, 0, 0))
    b.box((0, 0.4, 0.75), (2.0, 7.4, 0.36), "plate")
    b.tube([(0, 4.2, 1.85), (0, 3.6, 1.85), (0, 0.2, 1.85)], [0.78, 0.86, 0.86], "rust", 10)
    b.tube([(0, 4.2, 1.85), (0, 4.36, 1.85)], [0.6, 0.55], "brass", 10)
    b.tube([(0, 4.3, 2.5), (0, 4.5, 2.5)], [0.2, 0.22], "amber", 8)
    b.tube([(0, 3.3, 2.5), (0, 3.3, 3.2), (0, 3.3, 3.5)], [0.24, 0.22, 0.34], "black", 8)
    b.tube([(0, 1.8, 2.6), (0, 1.8, 3.0)], [0.34, 0.26], "brass", 8)
    b.box((0, -1.6, 2.2), (2.1, 2.6, 2.6), "rust")
    b.box((0, -1.6, 3.6), (2.4, 3.0, 0.18), "black")
    for s in (-1, 1):
        b.box((s * 1.06, -1.4, 2.6), (0.04, 1.3, 0.8), "amber")
        b.tube([(s * 0.9, 3.9, 1.4), (s * 0.95, 1.0, 1.35), (s * 0.95, -0.4, 1.5)], 0.06, "brass", 5)
    b.box((0, 4.5, 0.5), (1.9, 0.5, 0.7), "plate", (30, 0, 0), 0.6)
    parts = [b]
    for i in range(6):
        s = -1 if i % 2 == 0 else 1
        y = 3.0 - (i // 2) * 2.3
        w = Part(f"wheel{i}", (s * 0.92, y, 0.62), "body")
        w.tube([(-s * 0.07, 0, 0), (s * 0.07, 0, 0)], 0.62, "black", 12)
        w.tube([(s * 0.06, 0, 0), (s * 0.12, 0, 0)], 0.16, "brass", 6)
        for k in range(6):
            a = math.tau * k / 6
            w.tube([(s * 0.08, 0, 0), (s * 0.08, math.cos(a) * 0.52, math.sin(a) * 0.52)], 0.04, "rust", 4)
        parts.append(w)
    rod = Part("rod", (0, 0, 0.62), "body")
    for s in (-1, 1):
        rod.tube([(s * 1.08, 3.1, 0.3), (s * 1.08, -1.7, 0.3)], 0.06, "chrome", 4)
    parts.append(rod)
    for c in range(2):
        y = -6.4 - c * 7.2
        car = Part(f"car{c}", (0, y, 0), "body")
        car.box((0, 0, 0.75), (2.0, 6.6, 0.3), "plate")
        car.box((0, 0, 2.1), (2.1, 6.4, 2.4), "wood" if c == 0 else "rust")
        car.box((0, 0, 3.4), (2.4, 6.8, 0.2), "black")
        car.box((0, 3.6, 0.75), (0.3, 0.8, 0.2), "black")
        for s in (-1, 1):
            for k in range(4):
                car.box((s * 1.06, -2.3 + k * 1.55, 2.45), (0.04, 0.95, 0.8), "amber" if c == 0 else "dark")
            for k in (-2.2, 2.2):
                car.tube([(s * 0.85, k, 0.42), (s * 0.98, k, 0.42)], 0.42, "black", 10)
        parts.append(car)
    return parts


ALL = {f.__name__: f for f in (shepherd, thresher, counter, suture, heart, arm, gantry, maw, crane, sails, wheel, winder, drill, lens, engine)}


def main():
    os.makedirs(OUT, exist_ok=True)
    os.makedirs(os.path.join(ROOT, "tools", "blender", "scenes"), exist_ok=True)
    pic = os.path.join(OUT, "husk.png")
    atlas(pic)
    for n in [a for a in sys.argv[1:] if a in ALL] or ALL:
        clear()
        print(f"{n}: {save(os.path.join(OUT, n + '.glb'), ALL[n](), pic)} triangles")


if __name__ == "__main__":
    main()
