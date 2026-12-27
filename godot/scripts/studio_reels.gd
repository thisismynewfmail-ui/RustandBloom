extends RefCounted
## Somebody is struck, and is shown at several moments after it, side by side.
## tools/shot.sh /abs/out.png 1600x700 -- mode=reels how=shock part=forearm_l t=0.05,0.2,0.6,1.5,3 holding=rifle
##
## `how` (any of the harms) and `part` (`forearm_l`, `thigh_r`, `chest`, `head`; from behind `back`, `loins`, `seat`, `nape`) may
## be lists: then there is a row of people for each, one behind the other. `power` is what a weapon has, `round` and `down`
## where on the part, `mark=1` leaves the wound on them, `stance=sit`, `do=aim`, `view`, `speed`, `male=1`, `who=7` for anybody.
## `how=none` strikes nobody: for what goes on by itself, `alight=1`, `chill=1`, `ring=1`, `cringe=1`, `limp_al=1`...
## `own=1` shows one's own arms, as one sees them, at the first of the moments.
##
## `droid=nandroid` (`model`, `grade`, `lose`, `mix`, `wear`) does it to somebody who was put together, and `fit=0.7` is current that has
## hold of them and is not letting go. The whole of it, with somebody in there, is to be had in the game: `studio_range.gd`.

const STEP := 1.0 / 60.0
const EYE := Vector3(0, 1.52, 0)
const WOES := ["limp_al", "limp_ar", "limp_ll", "limp_lr", "alight", "chill", "acid", "ring", "cringe", "fit", "smoke", "torn_neck", "torn_al", "torn_ar", "torn_ll", "torn_lr"]


static func _some(args: Dictionary, key: String, or_else: String) -> PackedStringArray:
	return String(args.get(key, or_else)).split(",", false)


static func fill(st: Node3D, args: Dictionary) -> void:
	var hows := _some(args, "how", "shock")
	var parts := _some(args, "part", "forearm_l")
	var times := _some(args, "t", "0.05,0.2,0.6,1.5,3")
	if args.has("own"):
		_own(st, args, hows[0], parts[0], float(times[0]))
		return
	var rows := maxi(hows.size(), parts.size())
	var n := times.size()
	var wide := float(args.get("gap", "1.25"))
	var deep := float(args.get("deep", "2.4"))
	for j in rows:
		var how := hows[mini(j, hows.size() - 1)]
		var part := parts[mini(j, parts.size() - 1)]
		for i in n:
			var r: NpcRig = st._rig()
			if args.has("droid"):
				var o := {"class": args["droid"], "seed": args.get("seed", "1"), "wear": args.get("wear", "nanuniform,lobecap" if args["droid"] == "nandroid" else "")}
				for k in ["model", "grade", "lose", "mix", "holes", "soot"]:
					if args.has(k):
						o[k] = args[k]
				r.build_droid(o)
			elif args.has("who"):
				r.build_random(int(args["who"]), args.get("male", "0") == "1", args.get("tag", "metro"), 0.5, 30.0)
			else:
				r.build_reference()
			_arm(r, args)
			play(r, how, part, float(times[i]), args)
			r.show_arms(Vector2(1, 0))
			# (seen from in front: the first on the left)
			r.position += Vector3(((n - 1) * 0.5 - i) * wide, 0, j * deep)
			r.rotation.y = deg_to_rad(float(args.get("view", "25")))
	var z := float(args.get("zoom", "1"))
	if rows == 1:
		var up := float(args.get("up", "0.78"))
		st._camera(Vector3(0, up + 0.40, -maxf(n * wide * 0.66, 3.0) / z), Vector3(0, up, 0), 38.0)
	else:
		var far := maxf(n * wide * 0.80, rows * deep * 0.84) / z
		st._camera(Vector3(0, 0.62 * far, -0.92 * far), Vector3(0, 0.45, (rows - 1) * deep * 0.40), 38.0)


static func _arm(r: NpcRig, args: Dictionary) -> void:
	if args.has("holding"):
		r.take_arms({"class": args["holding"], "maker": args.get("maker", ""), "grade": args.get("grade", "2"), "seed": args.get("seed", "1")})


static func _own(st: Node3D, args: Dictionary, how: String, part: String, till: float) -> void:
	var lens := Vector2(1.45, 0.92)
	var r: NpcRig = st._rig()
	r.build_reference()
	r.only_arms(lens)
	_arm(r, args)
	play(r, how, part, till, args)
	r.show_arms(lens)
	var c := Camera3D.new()
	st.add_child(c)
	c.near = 0.05
	c.fov = 90.0
	c.position = EYE
	c.current = true


## One person: a moment to stand in, the blow, and so many seconds after it.
static func play(r: NpcRig, how: String, part: String, till: float, args: Dictionary) -> void:
	var o := {"gaze": Vector3(0.2, 1.45, -3.0), "stance": args.get("stance", "stand"), "seat": 0.45 if args.get("stance", "") == "sit" else 0.0}
	var g := {"at": Vector3(0, 1.3, -9), "sure": 0.95, "manner": int(args.get("manner", "0")), "what": args.get("do", "carry")}
	if args.has("own"):
		g["eye"] = EYE
	var woe := {}
	for k in WOES:
		if args.has(k):
			woe[k] = float(args[k])
	if how == "none":
		r.suffer(woe)
	for k in 80:
		g["t"] = k * STEP
		r.wield(g)
		r.puppet(STEP, o)
	var force := 0.4
	if how != "none":
		var d := {"how": how, "part": part, "power": float(args.get("power", "32")), "mark": float(args.get("mark", "0"))}
		for k in ["round", "down"]:
			if args.has(k):
				d[k] = float(args[k])
		force = r.hurt_with(d)
		r.suffer(woe)
	var mood := {"pain": minf(force * 1.2, 1.0), "fear": 0.5, "surprise": 0.7}
	if how == "none":
		mood = {"fear": maxf(float(args.get("cringe", "0")) * 0.8, 0.15)}
	o["mood"] = mood
	o["vel"] = Vector3(0, 0, -float(args.get("speed", "0")))
	var t := 0.0
	while t < till:
		t += STEP
		if mood.has("surprise"):
			mood["surprise"] = maxf(0.7 - t * 0.5, 0.0)
		g["t"] = 80 * STEP + t
		r.wield(g)
		r.puppet(STEP, o)
