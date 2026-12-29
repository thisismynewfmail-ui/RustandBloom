extends Node3D
# what does the engine do with numbers that are none, when it really draws?  -- what=<case>
var n := 0
var what := ""
var cam: Camera3D
var sub: SubViewport
var scam: Camera3D
var rect: Control
var box: MeshInstance3D
var lamp: OmniLight3D
var skel: RID
class C extends Control:
	var bad := Vector2.ZERO
	var what := ""
	var tex: Texture2D
	func _process(_d): queue_redraw()
	func _draw():
		draw_rect(Rect2(10, 10, 50, 50), Color.RED)
		if tex: draw_texture_rect(tex, Rect2(70, 10, 100, 100), false)
		match what:
			"line": draw_polyline(PackedVector2Array([Vector2(0, 0), bad, Vector2(50, 90)]), Color.GREEN, 3.4, true)
			"circle": draw_circle(bad, 3.4, Color.GREEN, false, 1.6, true)
			"rect": draw_rect(Rect2(bad, Vector2(20, 20)), Color.GREEN)
			"texrect": draw_texture_rect(tex, Rect2(bad, Vector2(20, 20)), false)
			"set": draw_set_transform(bad, 0.1); draw_rect(Rect2(0, 0, 20, 20), Color.GREEN); draw_set_transform(Vector2.ZERO)
			"string": draw_string(ThemeDB.fallback_font, bad, "hello", HORIZONTAL_ALIGNMENT_LEFT, 90, 20, Color.WHITE)
func _ready():
	for a in OS.get_cmdline_user_args(): what = a.get_slice("=", 1)
	cam = Camera3D.new(); add_child(cam); cam.position = Vector3(0, 1, 4)
	box = MeshInstance3D.new(); box.mesh = BoxMesh.new(); add_child(box)
	for i in 30:
		var m := MeshInstance3D.new(); m.mesh = SphereMesh.new(); m.position = Vector3(i % 6 - 3, -1, -i / 6); add_child(m)
	var l := DirectionalLight3D.new(); l.shadow_enabled = true; l.rotation_degrees = Vector3(-50, 30, 0); add_child(l)
	lamp = OmniLight3D.new(); lamp.shadow_enabled = true; lamp.position = Vector3(1, 2, 1); add_child(lamp)
	var env := WorldEnvironment.new(); env.environment = Environment.new(); env.environment.background_mode = Environment.BG_SKY; env.environment.sky = Sky.new(); env.environment.sky.sky_material = ProceduralSkyMaterial.new(); env.environment.ssao_enabled = true; env.environment.glow_enabled = true; add_child(env)
	sub = SubViewport.new(); sub.size = Vector2i(200, 200); sub.msaa_3d = Viewport.MSAA_4X; sub.transparent_bg = true; sub.render_target_update_mode = SubViewport.UPDATE_ALWAYS; add_child(sub)
	scam = Camera3D.new(); sub.add_child(scam); scam.position = Vector3(0, 1, 5)
	rect = C.new(); rect.tex = sub.get_texture(); add_child(rect); rect.size = Vector2(300, 200)
	print("case ", what)
func _process(_d):
	n += 1
	if n == 20:
		var bad := Vector3(NAN, 0, 0)
		match what:
			"cam_pos": scam.global_transform = Transform3D(Basis.IDENTITY, bad)
			"cam_all": scam.global_transform = Transform3D(Basis(Vector3(NAN, NAN, NAN), Vector3(NAN, NAN, NAN), Vector3(NAN, NAN, NAN)), Vector3(NAN, NAN, NAN))
			"cam_zero": scam.global_transform = Transform3D(Basis(Vector3.ZERO, Vector3.ZERO, Vector3.ZERO), Vector3.ZERO)
			"cam_inf": scam.global_transform = Transform3D(Basis.IDENTITY, Vector3(INF, INF, INF))
			"cam_far": scam.global_transform = Transform3D(Basis.IDENTITY, Vector3(1e30, 1e30, 1e30))
			"cam_main": cam.global_transform = Transform3D(Basis(Vector3(NAN, NAN, NAN), Vector3(NAN, NAN, NAN), Vector3(NAN, NAN, NAN)), Vector3(NAN, NAN, NAN))
			"fov": scam.fov = NAN
			"look": scam.look_at(Vector3(NAN, NAN, NAN))
			"box": box.global_transform = Transform3D(Basis.IDENTITY, bad)
			"box_far": box.global_transform = Transform3D(Basis.IDENTITY, Vector3(1e30, 0, 0))
			"box_inf": box.global_transform = Transform3D(Basis.IDENTITY, Vector3(INF, 0, 0))
			"aabb": box.custom_aabb = AABB(Vector3(NAN, NAN, NAN), Vector3(NAN, NAN, NAN))
			"aabb_big": box.custom_aabb = AABB(Vector3(3e38, 3e38, 3e38), Vector3(-6e38, -6e38, -6e38))
			"lamp": lamp.global_position = bad
			"lamp_range": lamp.omni_range = NAN
			"lamp_energy": lamp.light_energy = NAN
			"bones", "bones_inf":
				var a := []; a.resize(Mesh.ARRAY_MAX)
				a[Mesh.ARRAY_VERTEX] = PackedVector3Array([Vector3(0, 0, 0), Vector3(1, 0, 0), Vector3(0, 1, 0)]); a[Mesh.ARRAY_NORMAL] = PackedVector3Array([Vector3.BACK, Vector3.BACK, Vector3.BACK])
				a[Mesh.ARRAY_BONES] = PackedInt32Array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]); a[Mesh.ARRAY_WEIGHTS] = PackedFloat32Array([1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]); a[Mesh.ARRAY_INDEX] = PackedInt32Array([0, 1, 2])
				var m := ArrayMesh.new(); m.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, a); box.mesh = m
				skel = RenderingServer.skeleton_create(); RenderingServer.skeleton_allocate_data(skel, 1); RenderingServer.instance_attach_skeleton(box.get_instance(), skel)
			_: rect.what = what; rect.bad = Vector2(NAN, NAN)
	if n > 20 and skel.is_valid():
		var v := NAN if what == "bones" else INF
		RenderingServer.skeleton_bone_set_transform(skel, 0, Transform3D(Basis(Vector3(v, v, v), Vector3(v, v, v), Vector3(v, v, v)), Vector3(v, v, v)))
	if n == 40:
		print("case ", what, " survived")
		get_tree().quit()
