extends RefCounted
## Androids on a stand, in the light and with the shaders of the game.
## tools/shot.sh /abs/out.png 1600x900 -- mode=droids class=nandroid model=0 view=round
##
## `class` is one or several of basic, fembot, nandroid, labor, misc, or `all`; `model` some of the twenty, or none for all of
## them (`cols=10`); `grade=5..0`; `wear=nanuniform:4a66c4,lobecap:f2f0ec` (`plain=1` wears nothing over the shell, otherwise a
## nandroid has her uniform on); `lose=left_arm`, `mix=torso:labor:0`. `view=round` shows each from in front, a little turned, from the side
## and from behind, and `view=25` turned so far. `at=head` comes close, `zoom` closer, `up` and `far` move the camera.
## `night=1` puts the sun out and leaves a lamp. `do=Curtsy` or any other act, `t` seconds into it, `speed` for walking, `mood=joy`.

const ALL := ["basic", "fembot", "nandroid", "labor", "misc"]


static func fill(st: Node3D, args: Dictionary) -> void:
	var classes: Array = ALL if args.get("class", "nandroid") == "all" else Array(String(args.get("class", "nandroid")).split(",", false))
	var some := Array(String(args.get("model", "")).split(",", false))
	var stand := []
	for c in classes:
		for m in (some if not some.is_empty() else range(20)):
			if args.get("view", "") == "round":
				for v in [0.0, 38.0, 90.0, 180.0]:
					stand.append([c, int(m), v])
			else:
				stand.append([c, int(m), float(args.get("view", "22"))])
	var cols := int(args.get("cols", str(mini(stand.size(), 10))))
	var rows := ceili(stand.size() / float(cols))
	var head: bool = args.get("at", "") == "head"
	var wide := float(args.get("gap", "0.62" if head else "0.98"))
	var tall := float(args.get("deep", "0.62" if head else "2.2"))
	var top := 0.0
	for i in stand.size():
		var r: NpcRig = st._rig()
		var c: String = stand[i][0]
		var o := {"class": c, "model": str(stand[i][1]), "grade": args.get("grade", "5"), "seed": args.get("seed", "1"), "lose": args.get("lose", ""), "mix": args.get("mix", "")}
		o["wear"] = args.get("wear", "nanuniform:4a66c4,lobecap:f2f0ec" if c == "nandroid" and not args.has("plain") else "")
		var what: Dictionary = r.build_droid(o)
		if stand.size() <= 24:
			print(c, " ", stand[i][1], ": ", what)
		_pose(r, args)
		# (rows stand one behind the other on steps, so that none hides the next; heads come level with each other)
		var at := Vector3(((cols - 1) * 0.5 - i % cols) * wide, (rows - 1 - i / cols) * tall, 0.0)
		if head:
			at.y += 1.45 - float(what.get("tall", 1.6)) * 0.90
		top = maxf(top, float(what.get("top", what.get("tall", 1.6))))
		r.position += at
		r.rotation.y = deg_to_rad(float(stand[i][2]))
	if args.has("night"):
		_night(st, args)
	var z := float(args.get("zoom", "1"))
	var high := (0.58 if head else maxf(top, 1.0) + 0.12) + (rows - 1) * tall
	var mid := (1.45 + 0.02 if head else maxf(top, 1.0) * 0.5) + (rows - 1) * tall * 0.5 + float(args.get("up", "0"))
	var shape: Vector2 = st.get_viewport().get_visible_rect().size
	var fov := 18.0
	var far := maxf(high, cols * wide * shape.y / shape.x) * 0.5 / tan(deg_to_rad(fov * 0.5)) * 1.03 / z
	st._camera(Vector3(0, mid + far * float(args.get("lift", "0.04")), -far), Vector3(0, mid, 0), fov)


static func _pose(r: NpcRig, args: Dictionary) -> void:
	if not (args.has("do") or args.has("speed") or args.has("stance") or args.has("mood")):
		r.rest_pose(0.16)
		return
	var o := {}
	if args.has("do"):
		o["act"] = args["do"]
	if args.has("stance"):
		o["stance"] = args["stance"]
	if args.has("mood"):
		o["mood"] = {args["mood"]: 0.9}
	if args.has("speed"):
		o["vel"] = Vector3(0, 0, -float(args["speed"]))
	for i in int(float(args.get("t", "1.2")) * 60.0):
		r.puppet(1.0 / 60.0, o)


static func _night(st: Node3D, args: Dictionary) -> void:
	for n in st.get_children():
		if n is DirectionalLight3D:
			n.light_energy = 0.03
			n.light_color = Color(0.5, 0.62, 1.0)
		if n is WorldEnvironment:
			n.environment.background_color = Color(0.012, 0.016, 0.03)
	if args["night"] != "dark":
		var l := OmniLight3D.new()
		l.position = Vector3(1.6, 2.6, -1.6)
		l.light_color = Color(1.0, 0.72, 0.42)
		l.light_energy = 1.4
		l.omni_range = 7.0
		l.shadow_enabled = true
		st.add_child(l)
