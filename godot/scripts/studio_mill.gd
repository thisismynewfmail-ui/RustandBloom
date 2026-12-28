extends RefCounted
## Machines by themselves, in the dark they stand in, at so many moments side by side:
## godot --path godot res://scenes/studio.tscn -- mode=mill make=cuber [option=0 seed=1 variant=0 house=0 long=6] [t=0.5,2,4] [cols=3] [yaw=28] [pitch=10]
## [far=8.5] [high=2.4] [gap=9] [plain=1] out=/tmp/x.png


static func fill(st: Node3D, a: Dictionary) -> void:
	var times: Array = Array(str(a.get("t", "0.5,3,6")).split(",")).map(func(v): return float(v))
	var gap := float(a.get("gap", "9"))
	var cols := int(a.get("cols", str(times.size())))
	var o := {}
	for k in ["option", "seed", "variant", "house", "long", "has", "tall", "grade", "cruel", "fight", "much", "idle", "awake"]:
		if a.has(k): o[k] = float(a[k])
	for c in st.get_children():
		if c is DirectionalLight3D: (c as DirectionalLight3D).visible = a.has("plain")
		if c is WorldEnvironment: (c as WorldEnvironment).environment.background_color = Color(0.02, 0.012, 0.008)
		if c is WorldEnvironment: (c as WorldEnvironment).environment.glow_enabled = true
	if not a.has("plain"):
		_house(st, cols, gap, ceili(float(times.size()) / cols))
	for i in times.size():
		var m := MillShow.new()
		st.add_child(m)
		m.position = Vector3((i % cols - (cols - 1) * 0.5) * gap, 0, (i / cols) * 14.0)
		var secs: float = m.set_up(str(a.get("make", "cuber")), o)
		if i == 0: print("it takes %.1f s" % secs)
		var by := m.position
		m.lamp(by + Vector3(4.0, 1.5, -4.0), Color(1.0, 0.55, 0.18) if not a.has("plain") else Color(1, 1, 1), 15.0)
		m.lamp(by + Vector3(-4.0, 6.0, -2.0), Color(0.9, 0.75, 0.5) if not a.has("plain") else Color(1, 1, 1), 13.0)
		if i == 0 and not a.has("plain"): m.hall()
		m.moment(times[i])
	var yaw := deg_to_rad(float(a.get("yaw", "28")))
	var pitch := deg_to_rad(float(a.get("pitch", "10")))
	var far := float(a.get("far", "8.5")) * maxf(1.0, cols * 0.62)
	var to := Vector3(0, float(a.get("high", "2.4")), 0)
	st._camera(to + Vector3(sin(yaw) * cos(pitch), sin(pitch), -cos(yaw) * cos(pitch)) * far, to, float(a.get("fov", "45")))


## A floor and a wall of plate, that have the light of the works on them (`works_test.gdshader`), instead of the lawn of the studio.
static func _house(st: Node3D, cols: int, gap: float, rows: int) -> void:
	for c in st.get_children():
		if c is MeshInstance3D: c.visible = false
	var mat := ShaderMaterial.new()
	mat.shader = load("res://shaders/works_test.gdshader")
	var wide := cols * gap + 26.0
	for i in rows + 1:
		var m := MeshInstance3D.new()
		var b := BoxMesh.new()
		b.size = Vector3(wide, 1.0, rows * 14.0 + 26.0) if i == 0 else Vector3(wide, 14.0, 0.5)
		m.mesh = b
		m.material_override = mat
		m.position = Vector3(0, -0.5, rows * 7.0 - 12.0) if i == 0 else Vector3(0, 7.0, (i - 1) * 14.0 + 3.0)
		st.add_child(m)
