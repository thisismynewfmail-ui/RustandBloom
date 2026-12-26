"""A small modelling kit for the Husbandry: bone, sinew, rust and chrome.

Everything is flat-shaded and low in polygons, textured from one pixel atlas at the
game's own density of 32 texels to the metre. Blender's +Y is the way a machine faces.
"""
import math
import random

import bpy  # first: the others live inside it
import bmesh
import numpy as np
from mathutils import Matrix, Vector

TILE, COLS, ROWS = 64, 8, 4
DENSITY = 32.0  # texels to a metre
NAMES = [
    "rust", "plate", "chrome", "bone", "rib", "sinew", "flesh", "cable",
    "teeth", "hide", "wood", "sail", "brass", "black", "glass", "conduit",
    "amber", "red", "cyan", "ember", "eye", "dark", "scar", "tag",
]


# ------------------------------------------------------------- the atlas

def _noise(rng, n, cell):
    g = rng.random((n // cell + 1, n // cell + 1))
    g[-1, :], g[:, -1] = g[0, :], g[:, 0]
    y, x = np.mgrid[0:n, 0:n] / cell
    iy, ix = y.astype(int), x.astype(int)
    fy, fx = y - iy, x - ix
    fy, fx = fy * fy * (3 - 2 * fy), fx * fx * (3 - 2 * fx)
    return (g[iy, ix] * (1 - fx) + g[iy, ix + 1] * fx) * (1 - fy) + (g[iy + 1, ix] * (1 - fx) + g[iy + 1, ix + 1] * fx) * fy


def _mix(a, b, t):
    t = np.clip(t, 0, 1)[..., None]
    return np.array(a) * (1 - t) + np.array(b) * t


def atlas(path):
    from PIL import Image
    out = np.zeros((ROWS * TILE, COLS * TILE, 4), np.uint8)
    y, x = np.mgrid[0:TILE, 0:TILE]
    for k, name in enumerate(NAMES):
        r = np.random.default_rng(k * 97 + 5)
        fine, mid, big = r.random((TILE, TILE)), _noise(r, TILE, 8), _noise(r, TILE, 16)
        shine = 255
        if name == "rust":
            c = _mix((72, 38, 26), (150, 78, 40), mid * 0.7 + big * 0.5 - 0.1) * (0.85 + 0.25 * fine[..., None])
            c[(fine > 0.93)] = (188, 108, 58)
        elif name == "plate":
            c = _mix((44, 44, 52), (70, 68, 76), mid) * (0.92 + 0.12 * fine[..., None])
            edge = (x % 32 < 1) | (y % 32 < 1)
            c[edge] *= 0.55
            c[((x % 32 - 4) ** 2 + (y % 32 - 4) ** 2) < 3] = (128, 122, 128)
            c = np.where((big > 0.62)[..., None], _mix(c, (120, 62, 36), (big - 0.62) * 3), c)
            shine = 235
        elif name == "chrome":
            c = _mix((70, 76, 92), (206, 212, 226), 0.5 + 0.5 * np.sin(x * 0.55 + mid * 5.0)) * (0.92 + 0.1 * fine[..., None])
            shine = 225
        elif name == "bone":
            c = _mix((168, 150, 120), (226, 214, 188), mid * 0.8 + 0.3) * (0.94 + 0.08 * fine[..., None])
            c[(fine > 0.965)] = (120, 98, 74)
        elif name == "rib":
            band = np.abs((y % 8) - 3.5) / 3.5
            c = _mix((118, 104, 92), (30, 24, 28), band) * (0.9 + 0.15 * fine[..., None])
        elif name == "sinew":
            c = _mix((62, 16, 22), (142, 44, 46), 0.5 + 0.5 * np.sin(x * 0.9 + np.sin(y * 0.2) * 2 + mid * 4)) * (0.88 + 0.18 * fine[..., None])
        elif name == "flesh":
            c = _mix((150, 66, 68), (206, 120, 112), mid) * (0.94 + 0.08 * fine[..., None])
            vein = np.abs(_noise(r, TILE, 16) - 0.5) < 0.035
            c[vein] = (112, 30, 46)
        elif name == "cable":
            c = _mix((18, 16, 20), (46, 42, 50), 0.5 + 0.5 * np.sin((x + y) * 1.57)) * (0.9 + 0.1 * fine[..., None])
            shine = 235
        elif name == "teeth":
            t = np.abs((x % 8) - 3.5) / 4.0
            c = np.where((y % 32 > 6 + t * 18)[..., None], (60, 22, 26), (222, 210, 180)) * (0.92 + 0.1 * fine[..., None])
        elif name == "hide":
            c = _mix((176, 128, 104), (204, 160, 134), mid) * (0.95 + 0.06 * fine[..., None])
            seam = (np.abs(y % 32 - 16) < 1) & (x % 6 < 4)
            c[seam] = (48, 30, 30)
        elif name == "wood":
            c = _mix((104, 70, 42), (150, 106, 66), 0.5 + 0.5 * np.sin(x * 0.8 + mid * 3)) * (0.9 + 0.14 * fine[..., None])
            c[(y % 32 < 1)] *= 0.6
        elif name == "sail":
            c = _mix((206, 196, 168), (236, 228, 206), mid) * (0.96 + 0.05 * fine[..., None])
            c[(x % 16 < 1) | (y % 16 < 1)] *= 0.86
        elif name == "brass":
            c = _mix((120, 84, 34), (214, 166, 84), mid * 0.9) * (0.9 + 0.14 * fine[..., None])
            shine = 228
        elif name == "black" or name == "dark":
            c = _mix((14, 12, 16), (32, 28, 34), mid) * (0.9 + 0.1 * fine[..., None])
        elif name == "glass":
            c = _mix((150, 190, 200), (214, 236, 240), mid)
            shine = 222
        elif name == "conduit":
            c = _mix((56, 46, 44), (104, 88, 78), 0.5 + 0.5 * np.sin(y * 1.57)) * (0.9 + 0.12 * fine[..., None])
        elif name == "scar":
            c = _mix((132, 58, 60), (178, 100, 92), mid)
            c[np.abs(x - 32 + np.sin(y * 0.3) * 4) < 3] = (84, 22, 34)
        elif name == "tag":
            c = np.full((TILE, TILE, 3), (226, 200, 60), float)
            bars = r.random(TILE) > 0.5
            c[(y % 32 > 8) & (y % 32 < 24) & bars[x]] = (24, 20, 22)
        elif name == "eye":
            d = np.hypot(x % 32 - 15.5, y % 32 - 15.5)
            c = np.zeros((TILE, TILE, 3))
            c[:] = (236, 226, 208)
            c[d < 12] = (232, 150, 40)
            c[d < 9] = (255, 200, 90)
            c[d < 5] = (16, 8, 10)
            shine = 120
        else:
            hot = {"amber": ((255, 176, 70), (255, 226, 150)), "red": ((226, 34, 30), (255, 110, 80)), "cyan": ((60, 220, 220), (190, 255, 250)), "ember": ((150, 40, 20), (255, 140, 50))}[name]
            c = _mix(hot[0], hot[1], mid)
            shine = 120
        cx, cy = (k % COLS) * TILE, (k // COLS) * TILE
        out[cy:cy + TILE, cx:cx + TILE, :3] = np.clip(c, 0, 255)
        out[cy:cy + TILE, cx:cx + TILE, 3] = shine
    Image.fromarray(out, "RGBA").save(path)


# ------------------------------------------------------------- pieces

class Part:
    """One rigid piece of a machine, built about its own joint."""

    def __init__(self, name, at=(0, 0, 0), parent=None):
        self.name, self.at, self.parent = name, Vector(at), parent
        self.bm = bmesh.new()
        self.uv = self.bm.loops.layers.uv.new("uv")
        self.rng = random.Random(name)

    # every face is laid flat on its tile, wherever on it there is room
    def _paint(self, faces, tile):
        k = NAMES.index(tile)
        ox, oy = (k % COLS) * TILE, (k // COLS) * TILE
        for f in faces:
            f.smooth = False
            n = f.normal if f.normal.length > 0 else Vector((0, 0, 1))
            up = Vector((0, 0, 1)) if abs(n.z) < 0.9 else Vector((0, 1, 0))
            u = up.cross(n).normalized()
            v = n.cross(u).normalized()
            pts = [(l.vert.co.dot(u) * DENSITY, -l.vert.co.dot(v) * DENSITY) for l in f.loops]
            x0, y0 = min(p[0] for p in pts), min(p[1] for p in pts)
            w, h = max(p[0] for p in pts) - x0, max(p[1] for p in pts) - y0
            s = min(1.0, (TILE - 1) / max(w, 1e-3), (TILE - 1) / max(h, 1e-3))
            if tile in ("eye", "teeth", "tag"):
                jx = jy = 0.5
            else:
                jx = 0.5 + self.rng.random() * (TILE - 1 - w * s)
                jy = 0.5 + self.rng.random() * (TILE - 1 - h * s)
            for l, p in zip(f.loops, pts):
                l[self.uv].uv = ((ox + jx + (p[0] - x0) * s) / (COLS * TILE), 1.0 - (oy + jy + (p[1] - y0) * s) / (ROWS * TILE))

    def box(self, at, size, tile, turn=(0, 0, 0), taper=1.0):
        q = Matrix.Rotation(math.radians(turn[2]), 3, "Z") @ Matrix.Rotation(math.radians(turn[1]), 3, "Y") @ Matrix.Rotation(math.radians(turn[0]), 3, "X")
        v = []
        for z in (-0.5, 0.5):
            t = taper if z > 0 else 1.0
            for x, y in ((-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)):
                v.append(self.bm.verts.new(Vector(at) + q @ Vector((x * size[0] * t, y * size[1] * t, z * size[2]))))
        fs = [self.bm.faces.new([v[i] for i in ix]) for ix in ((3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7))]
        self.bm.normal_update()
        self._paint(fs, tile)
        return self

    def tube(self, path, radius, tile, sides=6, caps=True, squash=1.0):
        """A pipe along points. `radius` is a number or one for each point."""
        path = [Vector(p) for p in path]
        rad = radius if isinstance(radius, (list, tuple)) else [radius] * len(path)
        rings, side = [], None
        for i, p in enumerate(path):
            d = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
            if side is None:
                side = d.cross(Vector((0, 0, 1)) if abs(d.z) < 0.9 else Vector((0, 1, 0))).normalized()
            side = (side - d * side.dot(d)).normalized()
            up = d.cross(side)
            rings.append([self.bm.verts.new(p + (side * math.cos(a) + up * math.sin(a) * squash) * rad[i]) for a in (math.tau * (k + 0.5) / sides for k in range(sides))])
        fs = []
        for a, b in zip(rings, rings[1:]):
            for k in range(sides):
                fs.append(self.bm.faces.new((a[k], a[(k + 1) % sides], b[(k + 1) % sides], b[k])))
        if caps:
            fs.append(self.bm.faces.new(rings[0][::-1]))
            fs.append(self.bm.faces.new(rings[-1]))
        self.bm.normal_update()
        self._paint(fs, tile)
        return self

    def limb(self, a, b, r0, r1, tile="bone", knob="rib", cable="cable"):
        """A long bone with a swollen end, a ribbed collar and a cable down the back."""
        a, b = Vector(a), Vector(b)
        d = b - a
        mid = [a + d * t for t in (0.0, 0.10, 0.22, 0.5, 0.8, 0.92, 1.0)]
        self.tube(mid, [r0 * 0.8, r0 * 1.15, r0 * 0.75, (r0 + r1) * 0.42, r1 * 0.72, r1 * 1.1, r1 * 0.8], tile, 6)
        self.tube([a + d * 0.24, a + d * 0.31], [r0 * 0.98, r0 * 0.9], knob, 6)
        back = d.cross(Vector((1, 0, 0))).normalized() * (r0 + 0.03)
        self.tube([a + back * 0.4, a + d * 0.3 + back, a + d * 0.7 + back * 0.9, b + back * 0.3], max(r1 * 0.28, 0.022), cable, 4)
        return self

    def spine(self, path, size, tile="bone", every=1):
        """Vertebrae threaded along points, each with its spur."""
        path = [Vector(p) for p in path]
        for i in range(0, len(path) - 1, every):
            a, b = path[i], path[i + 1]
            d = (b - a).normalized()
            q = d.to_track_quat("Z", "Y").to_matrix()
            e = [math.degrees(x) for x in q.to_euler("XYZ")]
            s = size * (1.0 - 0.35 * i / len(path))
            self.box((a + b) * 0.5, (s, s * 0.8, (b - a).length * 0.72), tile, e, 0.86)
            back = q @ Vector((0, -1, 0))
            self.box((a + b) * 0.5 + back * s * 0.75, (s * 0.28, s * 0.9, (b - a).length * 0.34), tile, e, 0.5)
        self.tube(path, size * 0.24, "cable", 5)
        return self

    def hook(self, at, size, tile="chrome", turn=0.0):
        at = Vector(at)
        c, s = math.cos(turn), math.sin(turn)
        pts = []
        for i in range(9):
            a = math.pi * (0.5 - 1.42 * i / 8)
            x = math.cos(a) * size * 0.42
            pts.append(at + Vector((c * x, s * x, -size * 0.95 + math.sin(a) * size * 0.42)))
        self.tube([at, at + Vector((0, 0, -size * 0.5))] + pts, [size * 0.07] * 5 + [size * 0.075, size * 0.07, size * 0.055, size * 0.035, size * 0.02, size * 0.006], tile, 5)
        return self

    def ribs(self, n, z0, z1, wide, deep, tile="bone", gap=0.18, r=0.04):
        """A cage: pairs of ribs curving round from the back."""
        for i in range(n):
            t = i / max(n - 1, 1)
            z = z0 + (z1 - z0) * t
            k = math.sin(math.pi * (0.18 + 0.72 * t))
            for s in (-1, 1):
                p = []
                for j in range(7):
                    a = math.pi * (0.5 + (1.0 - gap) * j / 6)
                    p.append((s * -math.cos(a) * wide * k * (1 if j else 0.2), -math.sin(a) * deep * k, z - 0.10 * j / 6 * (z1 - z0)))
                self.tube(p, [r * 1.2, r * 1.1, r, r, r * 0.9, r * 0.7, r * 0.3], tile, 4)
        return self


def clear():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def save(path, parts, picture):
    """Hang the pieces on one another and write them out."""
    mat = bpy.data.materials.new("husk")
    mat.use_nodes = True
    img = bpy.data.images.load(picture, check_existing=True)
    tex = mat.node_tree.nodes.new("ShaderNodeTexImage")
    tex.image, tex.interpolation = img, "Closest"
    bsdf = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    mat.node_tree.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    made = {}
    for p in parts:
        me = bpy.data.meshes.new(p.name)
        p.bm.to_mesh(me)
        p.bm.free()
        me.materials.append(mat)
        o = bpy.data.objects.new(p.name, me)
        bpy.context.scene.collection.objects.link(o)
        if p.parent:
            o.parent = made[p.parent]
        o.location = p.at
        made[p.name] = o
    tris = sum(len(f.vertices) - 2 for o in made.values() for f in o.data.polygons)
    bpy.ops.wm.save_as_mainfile(filepath=path.replace(".glb", ".blend").replace("/godot/assets/machines/", "/tools/blender/scenes/"), compress=True)
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", export_yup=True, export_apply=True, export_normals=True, export_image_format="NONE", export_materials="PLACEHOLDER", export_animations=False)
    return tris
