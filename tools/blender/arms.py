"""Any weapon the gunsmith can make, as a Blender scene: its parts, its joints, its own painting, and the way it is
fired and loaded, frame by frame.

    cd rust && cargo run -p bloom_arms --example arms -- blend "Shock Stick" /tmp/stick
    python tools/blender/arms.py /tmp/stick tools/blender/scenes/shock_stick.blend [picture.png]

Works with `blender --background --python tools/blender/arms.py -- <dir> <out.blend>` as well. The game needs none of
this: it makes its weapons itself. It is for looking at one closely, for lighting one for a picture, and for trying out
what a part might look like before it is written down in `bloom_arms/src/parts`.
"""
import json
import math
import os
import sys

import bpy
from mathutils import Matrix, Quaternion, Vector

FPS = 30
# the game looks along -Z with Y up; Blender along +Y with Z up
TURN = Matrix(((1, 0, 0, 0), (0, 0, -1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))


def paint(path):
    """What it is painted with: hard pixels, holes where there is nothing, and light where the alpha says so."""
    im = bpy.data.images.load(os.path.abspath(path))
    im.pack()
    m = bpy.data.materials.new("paint")
    m.use_nodes = True
    n, link = m.node_tree.nodes, m.node_tree.links
    n.clear()
    tex = n.new("ShaderNodeTexImage")
    tex.image, tex.interpolation = im, "Closest"
    im.alpha_mode = "CHANNEL_PACKED"
    out, mix, clear = n.new("ShaderNodeOutputMaterial"), n.new("ShaderNodeMixShader"), n.new("ShaderNodeBsdfTransparent")
    skin = n.new("ShaderNodeBsdfPrincipled")
    skin.inputs["Roughness"].default_value = 0.75
    link.new(tex.outputs["Color"], skin.inputs["Base Color"])
    link.new(tex.outputs["Color"], skin.inputs["Emission Color"])
    # alpha: 0 a hole, 255 matter, 254 down to 128 shines, the lower the more
    solid, on = n.new("ShaderNodeMath"), n.new("ShaderNodeMapRange")
    solid.operation, solid.inputs[1].default_value = "GREATER_THAN", 0.25
    on.inputs["From Min"].default_value, on.inputs["From Max"].default_value = 0.996, 0.5
    on.inputs["To Min"].default_value, on.inputs["To Max"].default_value = 0.0, 6.0
    link.new(tex.outputs["Alpha"], solid.inputs[0])
    link.new(tex.outputs["Alpha"], on.inputs["Value"])
    link.new(on.outputs["Result"], skin.inputs["Emission Strength"])
    link.new(solid.outputs["Value"], mix.inputs["Fac"])
    link.new(clear.outputs["BSDF"], mix.inputs[1])
    link.new(skin.outputs["BSDF"], mix.inputs[2])
    link.new(mix.outputs["Shader"], out.inputs["Surface"])
    return m


def build(d, mat):
    """One object for each part that moves, all of them on one handle at the grip."""
    k = d["texel"]
    root = bpy.data.objects.new(d["name"], None)
    root.empty_display_size = 0.05
    bpy.context.scene.collection.objects.link(root)
    parts = {}
    for p in d["parts"]:
        me = bpy.data.meshes.new(p["bone"])
        # (a sheet has a front and a back in the same place; one of them is enough here, and two would shade each other)
        i, seen = [], set()
        for j in range(0, len(p["idx"]), 6):
            quad = p["idx"][j:j + 6]
            key = frozenset(tuple(round(c, 2) for c in p["pos"][q]) for q in quad)
            if key not in seen:
                seen.add(key)
                i += quad
        me.from_pydata([TURN.to_3x3() @ (Vector(v) * k) for v in p["pos"]], [], [i[j:j + 3] for j in range(0, len(i), 3)])
        uv = me.uv_layers.new(name="paint")
        for loop in me.loops:
            u, v = p["uv"][loop.vertex_index]
            uv.data[loop.index].uv = (u, 1.0 - v)
        me.materials.append(mat)
        me.validate()
        o = bpy.data.objects.new(p["bone"], me)
        o.parent = root
        o.rotation_mode = "QUATERNION"
        bpy.context.scene.collection.objects.link(o)
        parts[p["bone"]] = o
    for name, at in d["points"].items():
        if at:
            e = bpy.data.objects.new("at " + name, None)
            e.empty_display_type, e.empty_display_size = "SPHERE", 0.008
            e.location, e.parent = TURN.to_3x3() @ (Vector(at) * k), root
            bpy.context.scene.collection.objects.link(e)
    return root, parts


def film(d, root, parts, start=1):
    """First a shot, then loading it, one after the other on the same timeline, with a marker where each begins."""
    k, f = d["texel"], start
    scene = bpy.context.scene
    root.rotation_mode = "QUATERNION"
    for name in ("fire", "load"):
        shots = d["films"].get(name) or []
        if not shots:
            continue
        scene.timeline_markers.new(name, frame=f)
        for s in shots:
            for bone, w, x, y, z, tx, ty, tz in s["parts"]:
                o = parts.get(bone)
                if o is None:
                    continue
                m = TURN @ (Matrix.Translation(Vector((tx, ty, tz)) * k) @ Quaternion((w, x, y, z)).to_matrix().to_4x4()) @ TURN.inverted()
                o.location, o.rotation_quaternion = m.to_translation(), m.to_quaternion()
                o.keyframe_insert("location", frame=f)
                o.keyframe_insert("rotation_quaternion", frame=f)
            up, left, roll = (math.radians(a) for a in s["tip"])
            q = Matrix.Rotation(left, 4, "Y") @ Matrix.Rotation(up, 4, "X") @ Matrix.Rotation(roll, 4, "Z")
            m = TURN @ (Matrix.Translation(Vector(s["push"]) * k) @ q) @ TURN.inverted()
            root.location, root.rotation_quaternion = m.to_translation(), m.to_quaternion()
            root.keyframe_insert("location", frame=f)
            root.keyframe_insert("rotation_quaternion", frame=f)
            f += 1
        f += FPS // 2
    scene.frame_start, scene.frame_end = start, max(f, start + 1)
    scene.render.fps = FPS


def stage(root, parts):
    """A camera at its right flank, a sun, and a sky that is not black."""
    scene = bpy.context.scene
    bpy.context.view_layer.update()
    pts = [o.matrix_world @ Vector(c) for o in parts.values() for c in o.bound_box]
    lo, hi = (Vector((f(p[i] for p in pts) for i in range(3))) for f in (min, max))
    mid, size = (lo + hi) * 0.5, (hi - lo).length
    cam = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    cam.data.lens = 85
    # what is swung stands on its hilt, and wants a picture that is higher than it is wide
    tall = max(p.z for p in pts) - min(p.z for p in pts) > 1.6 * (max(p.y for p in pts) - min(p.y for p in pts))
    scene.render.resolution_x, scene.render.resolution_y = (500, 1200) if tall else (1200, 500)
    cam.location = mid + Vector((1.0, 0.45, 0.22)).normalized() * size * 2.9
    cam.rotation_euler = (mid - cam.location).to_track_quat("-Z", "Y").to_euler()
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy = 3.2
    sun.rotation_euler = (math.radians(38), math.radians(24), math.radians(20))
    for o in (cam, sun):
        scene.collection.objects.link(o)
    scene.camera = cam
    w = bpy.data.worlds.new("sky")
    w.use_nodes = True
    w.node_tree.nodes["Background"].inputs[0].default_value = (0.42, 0.46, 0.52, 1.0)
    scene.world = w


def main():
    a = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else sys.argv[1:]
    src, out = a[0], os.path.abspath(a[1])
    bpy.ops.wm.read_factory_settings(use_empty=True)
    d = json.load(open(os.path.join(src, "weapon.json")))
    root, parts = build(d, paint(os.path.join(src, "paint.png")))
    stage(root, parts)
    film(d, root, parts)
    root["maker"], root["class"] = d["maker"], d["class"]
    bpy.context.scene.frame_set(1)
    os.makedirs(os.path.dirname(out), exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=out, compress=True)
    if len(a) > 2:
        r = bpy.context.scene.render
        r.engine, r.filepath = "CYCLES", os.path.abspath(a[2])
        bpy.context.scene.cycles.samples, bpy.context.scene.cycles.device = 24, "CPU"
        bpy.ops.render.render(write_still=True)
    print("made", out, "with", len(parts), "parts and", bpy.context.scene.frame_end, "frames")


main()
