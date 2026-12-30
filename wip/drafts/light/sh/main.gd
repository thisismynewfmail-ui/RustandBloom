extends Node3D
# every shader that is named, on a card before the camera, for two pictures: whoever does not compile says so
func _ready() -> void:
	var cam := Camera3D.new()
	add_child(cam)
	cam.position = Vector3(0, 0, 6)
	var x := -4.0
	for n in OS.get_cmdline_user_args():
		var s = load("res://shaders/" + n)
		if s == null:
			print("NOT THERE: ", n)
			continue
		var m := ShaderMaterial.new()
		m.shader = s
		if n in ["mill_embers.gdshader", "mill_shaft.gdshader", "mill_halo.gdshader"]:
			var mm := MultiMesh.new()
			mm.transform_format = MultiMesh.TRANSFORM_3D
			mm.use_custom_data = n == "mill_shaft.gdshader"
			mm.use_colors = n == "mill_shaft.gdshader"
			mm.mesh = BoxMesh.new() if n == "mill_shaft.gdshader" else QuadMesh.new()
			mm.instance_count = 60
			for i in 60:
				mm.set_instance_transform(i, Transform3D(Basis(Vector3(4, 0, 0), Vector3(-6, -8, 0), Vector3(0, 0, 4)), Vector3(3, 4, 0)))
				if n == "mill_shaft.gdshader":
					mm.set_instance_color(i, Color(1, 0.8, 0.6))
					mm.set_instance_custom_data(i, Color(4, 9, 0.05 if i == 0 else 0.0, 1))
			var q := MultiMeshInstance3D.new()
			q.multimesh = mm
			q.material_override = m
			q.custom_aabb = AABB(Vector3(-1e4, -1e4, -1e4), Vector3(2e4, 2e4, 2e4))
			add_child(q)
		else:
			var q := MeshInstance3D.new()
			q.mesh = QuadMesh.new()
			q.material_override = m
			q.position = Vector3(x, 0, 0)
			add_child(q)
			x += 1.2
	var l := OmniLight3D.new()
	add_child(l)
	l.position = Vector3(0, 2, 3)
	for i in 4: await get_tree().process_frame
	await RenderingServer.frame_post_draw
	get_viewport().get_texture().get_image().save_png("res://out.png")
	print("drawn")
	get_tree().quit()
