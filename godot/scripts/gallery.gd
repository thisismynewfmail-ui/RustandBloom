extends Node3D
## Contact sheets of furniture and workstations.
## godot --path godot res://scenes/gallery.tscn -- set=props culture=1 tier=3 page=0 out=x.png

var args := {}


func _ready() -> void:
	for a in OS.get_cmdline_user_args():
		var kv := a.split("=", true, 1)
		args[kv[0]] = kv[1] if kv.size() > 1 else "1"
	var w := BloomWorld.new()
	add_child(w)
	w.time_scale = 0.0
	w.open({"seed": 5, "view": 2})
	w.set_time(10.0, 0.8)
	w.pin_weather({"cloud": 0.1, "temp": 14.0})
	w.terrain.visible = false
	var culture := int(args.get("culture", "0"))
	var tier := int(args.get("tier", "2"))
	var names: PackedStringArray = BloomTerrain.station_names() if args.get("set", "props") == "stations" else BloomTerrain.prop_names()
	var cols := int(args.get("cols", "11"))
	var rows := int(args.get("rows", "6"))
	var first := int(args.get("page", "0")) * cols * rows
	var at := Vector3(8000, 400, 8000)
	for i in range(first, mini(names.size(), first + cols * rows)):
		var m := MeshInstance3D.new()
		m.mesh = w.terrain.model(names[i], culture, tier, i * 7 + 3, 1.0)
		add_child(m)
		var c := (i - first) % cols
		var r := (i - first) / cols
		var box := m.mesh.get_aabb()
		# small things are enlarged so they can be judged
		var s := clampf(1.5 / maxf(box.size.length(), 0.01), 0.35, 4.0)
		m.scale = Vector3.ONE * s
		m.position = at + Vector3((c - (cols - 1) * 0.5) * -1.75, (rows - 1 - r) * 1.75 - box.get_center().y * s, 0)
		m.rotation.y = deg_to_rad(float(args.get("turn", "28")))
		var l := Label3D.new()
		l.text = names[i]
		l.font_size = 22
		l.pixel_size = 0.005
		l.position = at + Vector3((c - (cols - 1) * 0.5) * -1.75, (rows - 1 - r) * 1.75 - 0.80, -0.9)
		l.rotation.y = PI
		l.modulate = Color(0.1, 0.1, 0.12)
		l.outline_size = 0
		add_child(l)
	var cam := Camera3D.new()
	add_child(cam)
	cam.projection = Camera3D.PROJECTION_ORTHOGONAL
	cam.size = rows * 1.75
	cam.far = 60.0
	cam.look_at_from_position(at + Vector3(0, (rows - 1) * 0.875 + 6.0, -14.0), at + Vector3(0, (rows - 1) * 0.875, 0))
	cam.current = true
	for i in 3:
		w.frame(0.3, cam.position)
		await get_tree().process_frame
	await RenderingServer.frame_post_draw
	get_viewport().get_texture().get_image().save_png(args.get("out", "user://gallery.png"))
	get_tree().quit()
