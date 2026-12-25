extends Node3D
## Turntable and contact-sheet renderer for judging characters.
## Run: godot --path godot res://scenes/studio.tscn -- mode=turn out=/tmp/x.png

var args := {}
var shots := 0


func _ready() -> void:
	for a in OS.get_cmdline_user_args():
		var kv := a.split("=", true, 1)
		args[kv[0]] = kv[1] if kv.size() > 1 else "1"
	_stage()
	match args.get("mode", "turn"):
		"turn": _turn()
		"crowd": _crowd()
		"face": _face()
	for i in 6:
		await get_tree().process_frame
	if args.has("out"):
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png(args["out"])
		get_tree().quit()


func _stage() -> void:
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(0.67, 0.79, 0.98)
	env.ambient_light_source = Environment.AMBIENT_SOURCE_DISABLED
	env.tonemap_mode = Environment.TONE_MAPPER_LINEAR
	env.ssao_enabled = true
	env.ssao_radius = 0.35
	env.ssao_intensity = 1.6
	env.ssao_light_affect = 0.4
	var we := WorldEnvironment.new()
	we.environment = env
	add_child(we)
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-46, float(args.get("sun", "152")), 0)
	sun.light_energy = 0.72
	sun.light_color = Color(1.0, 0.96, 0.88)
	sun.shadow_enabled = true
	sun.directional_shadow_max_distance = 30
	add_child(sun)
	var g := MeshInstance3D.new()
	var pm := PlaneMesh.new()
	pm.size = Vector2(60, 60)
	g.mesh = pm
	var gm := ShaderMaterial.new()
	gm.shader = load("res://shaders/ground_test.gdshader")
	g.material_override = gm
	add_child(g)


func _rig() -> NpcRig:
	var r := NpcRig.new()
	var m := ShaderMaterial.new()
	m.shader = load("res://shaders/person.gdshader")
	r.body_material = m
	var f: ShaderMaterial = m.duplicate()
	f.set_shader_parameter("shadow_relief", 0.72)
	r.face_material = f
	add_child(r)
	return r


func _camera(pos: Vector3, look: Vector3, fov: float) -> void:
	var c := Camera3D.new()
	add_child(c)
	c.fov = fov
	c.look_at_from_position(pos, look)
	c.current = true


## Front, three-quarter, side and back of the reference woman.
func _turn() -> void:
	var angles := [0.0, 38.0, 90.0, 180.0]
	for i in angles.size():
		var r := _rig()
		r.build_reference()
		r.rest_pose(0.16)
		r.position = Vector3((i - 1.5) * 1.02, 0, 0)
		# rigs face -Z; the camera sits at -Z looking back
		r.rotation_degrees.y = angles[i]
		if i == 0:
			print("triangles: ", r.triangles())
	var z := float(args.get("zoom", "1"))
	if args.has("head"):
		_camera(Vector3(0.0, 1.50, -4.6), Vector3(0, 1.36, 0), 17.0 if not args.has("narrow") else 9.0)
	else:
		_camera(Vector3(0, 1.35, -5.6 / z), Vector3(0, 0.86, 0), 26.0)


## Portraits: one face, many moods.
func _face() -> void:
	var r := _rig()
	r.build_reference()
	r.rest_pose(0.16)
	r.rotation_degrees.y = float(args.get("yaw", "0"))
	_camera(Vector3(0, 1.45, -3.0), Vector3(0, 1.40, 0), 14.0)


func _crowd() -> void:
	var tags := ["hearth", "crown", "metro", "kuro", "grau", "yuki", "deep", "salt", "ossu"]
	var s := int(args.get("seed", "1"))
	for i in 18:
		var r := _rig()
		var col := i % 9
		var row := i / 9
		var t: String = args.get("tag", tags[col])
		r.build_random(s * 100 + i, row == 1, t, randf_range(0.1, 0.95) if not args.has("wealth") else float(args["wealth"]), 20.0 + (i * 13) % 45)
		r.rest_pose(0.16)
		r.position = Vector3((col - 4) * 1.0, 0, row * 2.3)
		r.rotation_degrees.y = -14.0 + (i * 37) % 28
	_camera(Vector3(0, 2.3, -7.4), Vector3(0, 0.92, 0.6), 40.0)
