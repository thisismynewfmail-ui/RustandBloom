extends RefCounted
## People with weapons in their hands, side by side: the same one at several moments, or several at the same.
## tools/shot.sh /abs/out.png 1600x700 -- mode=arms class=rifle maker=cinderlock do=carry,ready,aim,fire@0.05,load@0.4

const STEP := 1.0 / 60.0


## A list out of `a,b,c`, or as many times the one there is.
static func _some(args: Dictionary, key: String, or_else: String) -> PackedStringArray:
	return String(args.get(key, or_else)).split(",", false)


static func fill(st: Node3D, args: Dictionary) -> void:
	var deeds := _some(args, "do", "carry,ready,aim,fire@0.04,load@0.3,load@0.6")
	var kinds := _some(args, "class", "rifle")
	var makers := _some(args, "maker", "")
	var stories := _some(args, "story", "")
	var seeds := _some(args, "seed", "1")
	var n := maxi(maxi(deeds.size(), kinds.size()), maxi(maxi(makers.size(), stories.size()), seeds.size()))
	var views := _some(args, "view", "30")
	var wide := float(args.get("gap", "1.5"))
	# `row=9`: no more than so many beside each other, and the rest above them
	var row := mini(int(args.get("row", "99")), n)
	var rows := ceili(n / float(row))
	for i in n:
		var r: NpcRig = st._rig()
		if args.has("who"):
			r.build_random(int(args["who"]) + (i if args.has("mixed") else 0), args.get("male", "0") == "1", args.get("tag", "metro"), 0.5, 30.0)
		else:
			r.build_reference()
		var pick := func(v: PackedStringArray) -> String: return v[mini(i, v.size() - 1)] if v.size() > 0 else ""
		var name: String = r.take_arms({"story": pick.call(stories).replace("_", " ").replace("-", ""), "maker": pick.call(makers), "class": pick.call(kinds), "grade": args.get("grade", "2"), "seed": pick.call(seeds)})
		print(i, ": ", name)
		pose(r, pick.call(deeds), args)
		r.show_arms(Vector2(1, 0))
		# (seen from in front: the first on the left)
		r.position = Vector3(((row - 1) * 0.5 - i % row) * wide, (rows - 1 - i / row) * 2.5, 0)
		r.rotation.y = deg_to_rad(float(pick.call(views)))
	var z := float(args.get("zoom", "1"))
	var up := float(args.get("up", "0.95"))
	if rows > 1:
		up += (rows - 1) * 1.25
		st._camera(Vector3(0, up, -maxf(row * wide * 0.5, rows * 2.5) * 3.9 / z), Vector3(0, up, 0), 16.0)
		return
	st._camera(Vector3(0, up + 0.45, -maxf(n * wide, 2.2) * 1.05 / z), Vector3(0, up, 0), 38.0)


## What somebody is doing, `what@seconds`, with a moment beforehand to get into it.
static func pose(r: NpcRig, deed: String, args: Dictionary) -> void:
	var v := deed.split("@")
	var what := v[0]
	var n := 0
	if what.begins_with("swing"):
		n = int(what.substr(5))
		what = "swing"
	var till := float(v[1]) if v.size() > 1 else 0.0
	var of := {"swing": 0.8, "draw": 0.7, "stow": 0.7, "clear": 2.0}.get(what, 0.0) as float
	if args.has("of"):
		of = float(args["of"])
	var at := Vector3(float(args.get("tx", "0")), float(args.get("ty", "1.3")), -float(args.get("tz", "9")))
	var o := {"gaze": at, "vel": Vector3(0, 0, -float(args.get("speed", "0")))}
	var g := {"at": at, "manner": int(args.get("manner", "0")), "sure": 0.95, "left": float(args.get("left", "0")), "charge": 0.0}
	if args.has("eye"):
		var e: PackedStringArray = args["eye"].split(":")
		g["eye"] = Vector3(float(e[0]), float(e[1]), float(e[2]))
		g["sight"] = float(args.get("sight", "0"))
	# first whatever comes before it
	var warm := {"carry": "carry", "draw": "", "stow": "ready", "admire": "carry", "puzzle": "carry", "fire": "aim", "load": "ready", "swing": "ready"}.get(what, "ready") as String
	if warm != "":
		g["what"] = warm
		for k in 70:
			g["t"] = k * STEP
			r.wield(g)
			r.puppet(STEP, o)
	g["what"] = what
	g["n"] = n
	g["of"] = of
	if what == "fire":
		g["shots"] = 1
	var steps := int(till / STEP) if v.size() > 1 else 50
	for k in steps + 1:
		g["t"] = k * STEP
		if what == "charge":
			g["charge"] = clampf(k * STEP / 0.8, 0.0, 1.0)
		r.wield(g)
		r.puppet(STEP, o)


## One's own arms, as one sees them: the eye where it is, and the longer lens.
static func own(st: Node3D, args: Dictionary) -> void:
	var r: NpcRig = st._rig()
	r.build_reference()
	r.only_arms(Vector2(1.45, 0.92))
	var name: String = r.take_arms({"story": args.get("story", "").replace("_", " "), "maker": args.get("maker", ""), "class": args.get("class", "rifle"), "grade": args.get("grade", "2"), "seed": args.get("seed", "1")})
	print(name)
	var eye := 1.52
	var b := args.duplicate()
	b["eye"] = "0:%f:0" % eye
	pose(r, args.get("do", "ready"), b)
	r.show_arms(Vector2(1.45, 0.92))
	r.position = Vector3(0, 0, 0)
	var c := Camera3D.new()
	st.add_child(c)
	c.near = 0.05
	c.fov = 90.0 * (1.0 - 0.38 * float(args.get("sight", "0")))
	c.position = Vector3(0, eye, 0)
	c.current = true
	# something to look at
	for i in 5:
		var m := MeshInstance3D.new()
		m.mesh = BoxMesh.new()
		m.position = Vector3((i - 2) * 3.0, 0.5 + (i % 2), -9.0 - i)
		st.add_child(m)
