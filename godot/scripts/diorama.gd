class_name Diorama
extends SubViewportContainer
## The scene behind the title: a chapel something has grown through, and a person who
## knows they are being looked at.

var view := SubViewport.new()
var cam := Camera3D.new()
var rig: NpcRig
var set_piece: BloomDiorama

var _t := 0.0
var _act := ""
var _act_t := 2.0
var _mood := {"joy": 0.25, "calm": 0.4}
var _cursor := Vector2(0.5, 0.5)
var _poke := 0.0
var _lamp := OmniLight3D.new()
var _spot := Vector3(1.75, 1.0, 1.9)
var _who := ""  # how whoever stands there looks


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	stretch = true
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	show_behind_parent = true


func setup(likeness: Dictionary) -> void:
	view.own_world_3d = true
	view.msaa_3d = Viewport.MSAA_4X
	add_child(view)
	view.add_child(cam)
	cam.fov = 44.0
	cam.current = true
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(0.20, 0.17, 0.34)
	env.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	env.glow_enabled = true
	env.glow_intensity = 0.5
	env.fog_enabled = true
	env.fog_light_color = Color(0.26, 0.20, 0.36)
	env.fog_light_energy = 0.8
	env.fog_density = 0.030
	env.fog_sky_affect = 0.0
	cam.environment = env
	set_piece = BloomDiorama.new()
	view.add_child(set_piece)
	set_piece.build()
	var moon := DirectionalLight3D.new()
	moon.light_color = Color(0.66, 0.74, 1.0)
	moon.light_energy = 1.7
	# in through the broken window, toward whoever is looking
	moon.look_at_from_position(Vector3(-4, 14, -20), Vector3(1.5, 1, 1.5))
	moon.shadow_enabled = true
	moon.directional_shadow_max_distance = 40.0
	view.add_child(moon)
	_lamp.light_color = Color(1.0, 0.62, 0.36)
	_lamp.omni_range = 7.5
	_lamp.light_energy = 1.8
	_lamp.position = Vector3(0.4, 3.0, 3.9)
	view.add_child(_lamp)
	# petals, and flakes of rust, coming down together
	for k in 2:
		var p := CPUParticles3D.new()
		p.amount = 46
		p.lifetime = 9.0
		p.preprocess = 9.0
		p.emission_shape = CPUParticles3D.EMISSION_SHAPE_BOX
		p.emission_box_extents = Vector3(8, 0.5, 6)
		p.position = Vector3(1, 7, -4)
		p.direction = Vector3(0.6, -1, 0.1)
		p.gravity = Vector3(0.05, -0.22, 0.0)
		p.initial_velocity_min = 0.3
		p.initial_velocity_max = 0.7
		p.angular_velocity_min = -120
		p.angular_velocity_max = 120
		p.particle_flag_rotate_y = true
		var q := QuadMesh.new()
		q.size = Vector2(0.06, 0.06) if k == 0 else Vector2(0.035, 0.035)
		var m := StandardMaterial3D.new()
		m.albedo_color = Color(0.98, 0.60, 0.72) if k == 0 else Color(0.55, 0.25, 0.12)
		m.cull_mode = BaseMaterial3D.CULL_DISABLED
		q.material = m
		p.mesh = q
		view.add_child(p)
	rig = NpcRig.new()
	view.add_child(rig)
	rig.position = _spot
	recast(likeness)


func recast(likeness: Dictionary) -> void:
	_who = likeness.get("look", "")
	if _who == "" or not rig.wear_likeness(_who):
		_who = BloomWorld.sketch({"seed": Time.get_ticks_msec() * 7 + 11, "culture": randi() % 9, "male": false, "age": 23.0})
		rig.wear_likeness(_who)
	_act = "wave"
	_act_t = 1.6
	_mood = {"joy": 0.6, "surprise": 0.2}


## The same person again, as people are drawn now.
func redraw() -> void:
	rig.wear_likeness(_who)


## Follow the pointer, get bored, be pleased, be cross.
func look_at_cursor(at: Vector2, dt: float) -> void:
	_t += dt
	_act_t -= dt
	_poke = maxf(_poke - dt, 0.0)
	var speed := (at - _cursor).length() / maxf(dt, 0.001)
	_cursor = _cursor.lerp(at, 1.0 - exp(-dt * 7.0))
	cam.position = Vector3(0.45 + (_cursor.x - 0.5) * 0.35, 2.35 - (_cursor.y - 0.3) * 0.2 + sin(_t * 0.35) * 0.02, 5.6)
	cam.look_at(Vector3(0.62 + (_cursor.x - 0.5) * 0.2, 2.18, 0.0))
	_lamp.light_energy = 1.8 + 0.2 * sin(_t * 7.0) * sin(_t * 3.1)
	if _act_t <= 0.0:
		var r := randf()
		if speed > 2.2:
			_act = "facepalm"
			_mood = {"anger": 0.35, "surprise": 0.3}
			_act_t = 1.6
		elif r < 0.45:
			_act = ""
			_mood = {"calm": 0.5, "joy": randf() * 0.5}
			_act_t = randf_range(2.5, 6.0)
		else:
			_act = ["stretch", "hand_on_hip", "yawn", "wave", "scratch_head", "fold_arms", "shrug"][randi() % 7]
			_mood = {"joy": randf() * 0.6, "calm": 0.3}
			_act_t = randf_range(1.6, 3.4)
	# where the pointer is, a little way in front of them
	var v := Vector2(view.size)
	var p := Vector2(_cursor.x, _cursor.y) * Vector2(v.x, v.x)
	var o := cam.project_ray_origin(p)
	var d := cam.project_ray_normal(p)
	var gaze := o + d * 2.6
	rig.puppet(dt, {"pos": Vector3(rig.position.x, 0, rig.position.z), "yaw": PI + 0.35, "act": _act, "gaze": gaze - Vector3(0, 1, 0), "mood": _mood, "wind": Vector3(0.6, 0, 0.2)})
	rig.rotation.y = PI + 0.35
