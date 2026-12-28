extends RefCounted
## Machines by themselves, in the dark they stand in, at so many moments side by side, with real androids in them:
## godot --path godot res://scenes/studio.tscn -- mode=mill make=undoer [option=0 seed=1 variant=0 house=0 long=6 much=.5 kind=0] [t=0.5,2,4] [cols=3] [yaw=28] [pitch=10]
## [far=8.5] [high=2.4] [gap=9] [plain=1] out=/tmp/x.png
## Whoever is in it: [droid=nandroid|basic|fembot|labor|misc|none model=0 who=1 grade=4 has=63 wear=nanuniform:4a66c4,lobecap] [mood=fear:0.8,pain:0.3] [fight=.7 awake=1 charge=.9 talk=0]
## Without `out` and with play=1 it goes on, over and over, for whoever has a screen: [spin=6] degrees a second round it; the arrow keys go round it, nearer and farther.

const NUMBERS := ["option", "seed", "variant", "house", "long", "has", "tall", "grade", "cruel", "fight", "much", "idle", "awake", "kind", "many", "place", "state", "model", "who", "charge", "talk", "glad", "fear", "cross", "mute", "pain", "before"]
const WORDS := ["droid", "wear", "mood", "coat"]


static func fill(st: Node3D, a: Dictionary) -> void:
	var make := str(a.get("make", "cuber"))
	var play := a.has("play")
	var times: Array = [0.0] if play else Array(str(a.get("t", "0.5,3,6")).split(",")).map(func(v): return float(v))
	var gap := float(a.get("gap", "9"))
	var cols := int(a.get("cols", str(times.size())))
	var o := {}
	for k in NUMBERS:
		if a.has(k): o[k] = float(a[k])
	for k in WORDS:
		if a.has(k): o[k] = str(a[k])
	for c in st.get_children():
		if c is DirectionalLight3D: (c as DirectionalLight3D).visible = a.has("plain")
		if c is WorldEnvironment: (c as WorldEnvironment).environment.background_color = Color(0.02, 0.012, 0.008)
		if c is WorldEnvironment: (c as WorldEnvironment).environment.glow_enabled = true
	if not a.has("plain"):
		_house(st, cols, gap, ceili(float(times.size()) / cols))
	var all: Array[MillShow] = []
	for i in times.size():
		var m := MillShow.new()
		st.add_child(m)
		m.position = Vector3((i % cols - (cols - 1) * 0.5) * gap, 0, (i / cols) * 14.0)
		var secs: float = m.set_up(make, o)
		if i == 0: print("it takes %.1f s" % secs)
		var by := m.position
		m.lamp(Vector3(4.0, 1.5, -4.0), Color(1.0, 0.55, 0.18) if not a.has("plain") else Color(1, 1, 1), 15.0)
		m.lamp(Vector3(-4.0, 6.0, -2.0), Color(0.9, 0.75, 0.5) if not a.has("plain") else Color(1, 1, 1), 13.0)
		if i == 0 and not a.has("plain"): m.hall()
		if not play: m.moment(times[i])
		all.append(m)
	var v: Vector4 = MillShow.view(make)
	var yaw := deg_to_rad(float(a.get("yaw", str(v.y))))
	var pitch := deg_to_rad(float(a.get("pitch", str(v.z))))
	var far := float(a.get("far", str(v.w))) * maxf(1.0, cols * 0.62)
	var to := Vector3(0, float(a.get("high", str(v.x))), 0)
	var at := func(yaw: float, far: float) -> Vector3: return to + Vector3(sin(yaw) * cos(pitch), sin(pitch), -cos(yaw) * cos(pitch)) * far
	st._camera(at.call(yaw, far), to, float(a.get("fov", "45")))
	if not play:
		return
	var cam := st.get_viewport().get_camera_3d()
	while is_instance_valid(st) and not a.has("out"):
		await st.get_tree().process_frame
		var dt := minf(st.get_process_delta_time(), 0.25)
		yaw += deg_to_rad(float(a.get("spin", "0"))) * dt + Input.get_axis("ui_left", "ui_right") * dt
		far *= 1.0 - Input.get_axis("ui_down", "ui_up") * dt * 0.6
		cam.look_at_from_position(at.call(yaw, far), to)
		for m in all:
			m.go_on(dt * float(a.get("speed", "1")))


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
