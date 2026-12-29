extends Node3D
## Opens and shuts, over and over, what the android pages open and shut, with the bodies, shaders and little windows of the game, and no world.
## -- cycles=200 seed=1 every=8 px=64 rigs=10 what=all|lift|buy|pages
var a := {}
var n := 0
var cyc := 0
var cycles := 200
var every := 8
var px := 64
var what := "all"
var rng := RandomNumberGenerator.new()
var rigs: Array[NpcRig] = []
var ground := []
var cam := Camera3D.new()
var hand := Node3D.new()
var studio := World3D.new()
var portrait := SubViewport.new()
var layer := CanvasLayer.new()
var page: Control
var near: MeshInstance3D
var near_skel: RID
var whole: MeshInstance3D
var whole_skel: RID
var t0 := 0
var made := 0
var hud: Control
var hits := 0

const NB := 99

class Glass extends SubViewport:
	var cam := Camera3D.new()
	func _init(size_: Vector2i, own := false) -> void:
		size = size_
		msaa_3d = Viewport.MSAA_4X
		render_target_update_mode = SubViewport.UPDATE_ALWAYS
		transparent_bg = true
		add_child(cam)
		cam.near = 0.05
		cam.far = 18.0
		cam.cull_mask = 2 if own else 8
		var env := Environment.new()
		env.background_mode = Environment.BG_CLEAR_COLOR
		env.tonemap_mode = Environment.TONE_MAPPER_LINEAR
		cam.environment = env

class Stand extends SubViewport:
	var cam := Camera3D.new()
	var rig := NpcRig.new()
	func _init(size_: Vector2i) -> void:
		size = size_
		own_world_3d = true
		transparent_bg = true
		msaa_3d = Viewport.MSAA_4X
		render_target_update_mode = SubViewport.UPDATE_ALWAYS
		var env := Environment.new()
		env.background_mode = Environment.BG_CLEAR_COLOR
		cam.environment = env
		add_child(cam)
		add_child(rig)
		for l: Array in [[Vector3(-2.6, 4.0, -4.0), 1.15], [Vector3(3.4, 1.4, -2.0), 0.35]]:
			var lamp := DirectionalLight3D.new()
			lamp.look_at_from_position(l[0], Vector3.ZERO)
			lamp.light_energy = l[1]
			add_child(lamp)
		var foot := MeshInstance3D.new()
		var c := CylinderMesh.new()
		c.material = StandardMaterial3D.new()
		foot.mesh = c
		foot.position.y = -0.05
		add_child(foot)
		cam.position = Vector3(0, 1.0, -3.6)
		cam.look_at_from_position(cam.position, Vector3(0, 0.8, 0))

## A page as `Screen` draws one: rows that can be pressed, pictures made while it is drawn, and a body behind glass.
class Page extends Control:
	var m: Node3D
	var kind := ""
	var face: Glass
	var stand: Stand
	var lamp := OmniLight3D.new()
	var who: NpcRig
	var pics := []
	var t := 0
	var row := Callable()
	func _init(m_: Node3D, kind_: String, who_: NpcRig) -> void:
		m = m_
		kind = kind_
		who = who_
		set_anchors_preset(PRESET_FULL_RECT)
		mouse_filter = MOUSE_FILTER_STOP
	func glass() -> void:
		face = Glass.new(Vector2i(m.px, m.px * 3 / 2))
		add_child(face)
		lamp.light_cull_mask = 8
		lamp.omni_range = 12.0
		lamp.omni_attenuation = 0.5
		face.add_child(lamp)
	func _ready() -> void:
		if kind != "meet":
			glass()
		if kind == "shop":
			stand = Stand.new(Vector2i(m.px, m.px * 3 / 2))
			add_child(stand)
			stand.rig.build_droid(m.offer())
		if who:
			m.layers(who, 1 | 8)
	func finish() -> void:
		if is_instance_valid(who):
			m.layers(who, 1)
	func _process(dt: float) -> void:
		t += 1
		if face and is_instance_valid(who):
			var at := who.global_position + Vector3(0, 0.9, 0)
			face.cam.global_transform = Transform3D(Basis.IDENTITY, at + Vector3(sin(t * 0.1), 0.2, cos(t * 0.1)) * 3.0).looking_at(at, Vector3.UP)
			var c := face.cam.global_transform
			lamp.global_position = c.origin + c.basis.x * -0.8 + c.basis.y
			lamp.light_energy = 0.5 + 0.1 * (t % 10)
		if stand:
			stand.rig.puppet(dt, {"act": "wave", "mood": {"joy": 0.3}})
			var on := t % 5 != 3
			stand.render_target_update_mode = SubViewport.UPDATE_ALWAYS if on else SubViewport.UPDATE_DISABLED
			if t % 4 == 1:
				stand.rig.build_droid(m.offer())
		queue_redraw()
	func _draw() -> void:
		draw_rect(Rect2(4, 4, 200, 120), Color(0.0, 0.12, 0.1))
		for i in 3:
			if pics.size() < 24:
				pics.append(m.picture())
		for i in pics.size():
			draw_texture_rect(pics[i], Rect2(8 + 12 * (i % 12), 8 + 14 * (i / 12), 11, 13), false)
		if pics.size() > 20:
			pics = pics.slice(12)
		if face:
			draw_texture_rect(face.get_texture(), Rect2(150, 8, 40, 60), false)
		if stand:
			draw_texture_rect(stand.get_texture(), Rect2(110, 8, 40, 60), false)
		draw_string(ThemeDB.fallback_font, Vector2(10, 110), "PICK UP %d" % t, HORIZONTAL_ALIGNMENT_LEFT, -1, 8 + t % 9)
	func _gui_input(e: InputEvent) -> void:
		if e is InputEventMouseButton and not e.pressed and row.is_valid():
			accept_event()
			row.call()

## What is always there and keeps the last picture it had been given.
class Always extends Control:
	var pic: Texture2D
	func _draw() -> void:
		draw_rect(Rect2(0, 150, 60, 20), Color(0, 0, 0, 0.4))
		if pic:
			draw_texture_rect(pic, Rect2(2, 152, 14, 16), false)

func offer() -> Dictionary:
	var c: String = ["basic", "fembot", "nandroid", "labor", "misc"][rng.randi() % 5]
	return {"class": c, "model": str(rng.randi() % 20), "grade": str(rng.randi() % 6), "seed": str(rng.randi() % 5000), "lose": ["", "", "left_arm", "torso"][rng.randi() % 4], "mix": "", "wear": "nanuniform:4a66c4,lobecap:f2f0ec" if c == "nandroid" else ""}

func picture() -> ImageTexture:
	made += 1
	var i := Image.create_empty(96, 120, false, Image.FORMAT_RGBA8)
	i.fill(Color(rng.randf(), rng.randf(), rng.randf(), 0.9))
	i.generate_mipmaps()
	return ImageTexture.create_from_image(i)

func body_of(r: NpcRig) -> MeshInstance3D:
	for c in r.get_children():
		if c is MeshInstance3D:
			return c
	return null

func layers(r: NpcRig, m: int) -> void:
	var b := body_of(r)
	if b:
		b.layers = m

func new_rig(at: Vector3) -> NpcRig:
	var r := NpcRig.new()
	add_child(r)
	r.position = at
	r.build_droid(offer())
	r.rest_pose(0.16)
	rigs.append(r)
	return r

## The same body once more: as `NpcRig::twin` does it.
func twin(of: NpcRig, old: MeshInstance3D, skel: RID, to: Node, lay: int, shadow: int) -> Array:
	var rs := RenderingServer
	if not skel.is_valid():
		skel = rs.skeleton_create()
		rs.skeleton_allocate_data(skel, NB)
	if old == null:
		old = MeshInstance3D.new()
		old.layers = lay
		old.set_instance_shader_parameter("inset", Vector2(0.6, 0.92))
		old.set_instance_shader_parameter("wash", Vector4())
		old.cast_shadow = shadow as GeometryInstance3D.ShadowCastingSetting
		to.add_child(old)
	var b := body_of(of)
	if b and b.mesh:
		old.mesh = b.mesh
		for i in b.mesh.get_surface_count():
			old.set_surface_override_material(i, b.get_surface_override_material(i))
		rs.instance_attach_skeleton(old.get_instance(), skel)
		old.custom_aabb = b.custom_aabb
	for i in NB:
		rs.skeleton_bone_set_transform(skel, i, Transform3D(Basis.IDENTITY, Vector3(0, 0.001 * i, 0)))
	return [old, skel]

func land() -> void:
	var rs := RenderingServer
	var arr := BoxMesh.new().get_mesh_arrays()
	for i in 60:
		var m := rs.mesh_create()
		rs.mesh_add_surface_from_arrays(m, RenderingServer.PRIMITIVE_TRIANGLES, arr)
		var inst := rs.instance_create2(m, get_world_3d().scenario)
		rs.instance_set_transform(inst, Transform3D(Basis.from_scale(Vector3(8, 1, 8)), Vector3((i % 16 - 8) * 8, -0.5 - (i % 3) * 0.1, (i / 16 - 5) * 8)))
		rs.instance_geometry_set_visibility_range(inst, 0.0, 18.0 + i % 40, 0.0, 6.0, RenderingServer.VISIBILITY_RANGE_FADE_DISABLED)
		rs.instance_geometry_set_cast_shadows_setting(inst, RenderingServer.SHADOW_CASTING_SETTING_SHADOWS_ONLY if i % 5 == 0 else RenderingServer.SHADOW_CASTING_SETTING_ON)
		ground.append([m, inst])

## A piece of ground is built anew, as one does who has walked on.
func dig() -> void:
	var rs := RenderingServer
	var i := rng.randi() % ground.size()
	rs.free_rid(ground[i][1])
	rs.free_rid(ground[i][0])
	var m := rs.mesh_create()
	rs.mesh_add_surface_from_arrays(m, RenderingServer.PRIMITIVE_TRIANGLES, BoxMesh.new().get_mesh_arrays())
	var inst := rs.instance_create2(m, get_world_3d().scenario)
	rs.instance_set_transform(inst, Transform3D(Basis.from_scale(Vector3(8, 1, 8)), Vector3((i % 16 - 8) * 8, -0.5 - (i % 3) * 0.1, (i / 16 - 5) * 8)))
	rs.instance_geometry_set_visibility_range(inst, 0.0, 18.0 + i % 40, 0.0, 6.0, RenderingServer.VISIBILITY_RANGE_FADE_DISABLED)
	ground[i] = [m, inst]

func _ready() -> void:
	t0 = Time.get_ticks_msec()
	RenderingServer.directional_shadow_atlas_set_size(256, true)
	for s in OS.get_cmdline_user_args():
		a[s.get_slice("=", 0)] = s.get_slice("=", 1)
	cycles = int(a.get("cycles", "200"))
	every = int(a.get("every", "8"))
	px = int(a.get("px", "64"))
	what = a.get("what", "all")
	rng.seed = int(a.get("seed", "1"))
	add_child(cam)
	cam.near = 0.05
	cam.far = 900.0
	cam.cull_mask = 1 | 4
	cam.position = Vector3(0, 1.6, 6)
	cam.add_child(hand)
	cam.current = true
	var env := Environment.new()
	env.background_mode = Environment.BG_SKY
	env.sky = Sky.new()
	env.sky.sky_material = ProceduralSkyMaterial.new()
	env.ambient_light_source = Environment.AMBIENT_SOURCE_DISABLED
	env.reflected_light_source = Environment.REFLECTION_SOURCE_DISABLED
	env.fog_enabled = true
	env.glow_enabled = true
	env.adjustment_enabled = true
	var we := WorldEnvironment.new()
	we.environment = env
	add_child(we)
	for i in 2:
		var l := DirectionalLight3D.new()
		l.rotation_degrees = Vector3(-50 - 20 * i, 30 + 90 * i, 0)
		l.shadow_enabled = i == 0
		l.directional_shadow_mode = DirectionalLight3D.SHADOW_ORTHOGONAL
		l.directional_shadow_max_distance = 30.0
		add_child(l)
	land()
	portrait.size = Vector2i(px, px * 3 / 2)
	portrait.transparent_bg = true
	portrait.world_3d = studio
	portrait.msaa_3d = Viewport.MSAA_4X
	portrait.positional_shadow_atlas_size = 0
	add_child(portrait)
	var fc := Camera3D.new()
	fc.cull_mask = 2
	fc.position = Vector3(0, 1, 3)
	portrait.add_child(fc)
	var own := NpcRig.new()
	portrait.add_child(own)
	own.build_random(5, true, "", 0.5, 0.3)
	layers(own, 2)
	for i in int(a.get("rigs", "10")):
		new_rig(Vector3((i % 5 - 2) * 1.1, 0, -float(i / 5) * 1.4))
	add_child(layer)
	hud = Always.new()
	layer.add_child(hud)
	hud.set_anchors_preset(Control.PRESET_FULL_RECT)
	hud.mouse_filter = Control.MOUSE_FILTER_IGNORE
	print("ready after ", Time.get_ticks_msec() - t0, " ms, ", RenderingServer.get_video_adapter_name(), ", bones ", NB)

func open(kind: String, who: NpcRig) -> Page:
	page = Page.new(self, kind, who)
	layer.add_child(page)
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	return page

func shut() -> void:
	var p := page
	page = null
	if p:
		p.finish()
		p.visible = false
		p.name = "shut"
		p.set_process(false)
		p.queue_free()
	Input.mouse_mode = Input.MOUSE_MODE_CAPTURED

## PICK UP: out of a lamp or a rack; the page goes, the doll goes from where it was, and one has it in one's hands.
func lift() -> void:
	hits += 1
	var p: Page = page
	var who: NpcRig = p.who
	hud.pic = p.pics[0] if not p.pics.is_empty() else null
	hud.queue_redraw()
	shut()
	if not is_instance_valid(who):
		return
	var v := twin(who, near, near_skel, hand, 1, 0)
	near = v[0]
	near_skel = v[1]
	near.position = Vector3(0.1, -1.4, -1.0)
	v = twin(who, whole, whole_skel, self, 2, 1)
	whole = v[0]
	whole_skel = v[1]
	if rng.randi() % 2:
		layers(who, 8)
	else:
		who.visible = false
	var tw := who
	get_tree().create_timer(0.05).timeout.connect(func() -> void:
		if is_instance_valid(tw) and rigs.has(tw):
			rigs.erase(tw)
			tw.queue_free()
			new_rig(Vector3(rng.randf_range(-3, 3), 0, rng.randf_range(-3, 1))))

## BUY: the page goes, one more is there, and its own page opens by itself in the same moment.
func buy() -> void:
	hits += 1
	shut()
	var r := new_rig(Vector3(rng.randf_range(-3, 3), 0, rng.randf_range(-3, 1)))
	var p := open("droid", r)
	p.row = shut
	if rigs.size() > int(a.get("rigs", "10")) + 4:
		var o: NpcRig = rigs.pop_front()
		o.queue_free()

func click() -> void:
	for down in [true, false]:
		var e := InputEventMouseButton.new()
		e.button_index = MOUSE_BUTTON_LEFT
		e.pressed = down
		e.position = Vector2(100, 90)
		e.global_position = e.position
		Input.parse_input_event(e)

func _process(dt: float) -> void:
	n += 1
	if n % 3 == 0:
		for r in rigs:
			if is_instance_valid(r):
				r.puppet(dt * 3.0, {"act": "wave", "speed": 0.6, "mood": {"joy": 0.3}})
	if n % 7 == 0:
		dig()
	portrait.render_target_update_mode = SubViewport.UPDATE_ALWAYS if (n / 40) % 2 == 0 else SubViewport.UPDATE_DISABLED
	if near:
		near.visible = (n / 11) % 3 != 0
	if n < 12:
		print("picture ", n, " at ", Time.get_ticks_msec() - t0, " ms")
		return
	var s := n % every
	if s == 0:
		if page:
			click()
		else:
			var who: NpcRig = rigs[rng.randi() % rigs.size()] if not rigs.is_empty() else null
			var k: String = ["meet", "droid", "shop"][rng.randi() % 3] if what == "all" else {"lift": "droid", "buy": "shop", "pages": "droid"}[what]
			var p := open(k, who)
			p.row = {"meet": lift, "droid": lift, "shop": buy}[k] if what != "pages" else shut
			cyc += 1
			if cyc < 10 or cyc % 10 == 0:
				print(cyc, " cycles, ", hits, " pressed, ", n, " pictures, ", rigs.size(), " bodies, ", made, " little pictures, ", Time.get_ticks_msec() - t0, " ms, objects ", Performance.get_monitor(Performance.OBJECT_COUNT), ", video MB ", int(Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED) / 1048576))
			if cyc >= cycles:
				print("through: ", cyc, " cycles, ", hits, " pressed, ", n, " pictures")
				get_tree().quit()
