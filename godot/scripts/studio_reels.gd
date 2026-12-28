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
## hold of them and is not letting go. `whole=14.6/11.2` is one touch of a baton from beginning to end: for so many seconds it has hold of
## her, and for so many more there is nobody in. With somebody in there it is to be had in the game: `studio_range.gd`.
## `droid` and `whole` may be lists as well; and `t` and `lose` one list for each row, with a semicolon between them.

const STEP := 1.0 / 60.0
const EYE := Vector3(0, 1.52, 0)
const WOES := ["limp_al", "limp_ar", "limp_ll", "limp_lr", "alight", "chill", "acid", "ring", "cringe", "fit", "smoke", "torn_neck", "torn_al", "torn_ar", "torn_ll", "torn_lr"]


static func _some(args: Dictionary, key: String, or_else: String) -> PackedStringArray:
	return String(args.get(key, or_else)).split(",", false)


static func fill(st: Node3D, args: Dictionary) -> void:
	var hows := _some(args, "how", "shock")
	var parts := _some(args, "part", "forearm_l")
	var when := String(args.get("t", "0.05,0.2,0.6,1.5,3")).split(";", false)
	var times := when[0].split(",", false)
	if args.has("own"):
		_own(st, args, hows[0], parts[0], float(times[0]))
		return
	var made := _some(args, "droid", "")
	var spans := _some(args, "whole", "")
	var less := String(args.get("lose", "")).split(";", false)
	var rows := maxi(maxi(maxi(hows.size(), parts.size()), maxi(made.size(), spans.size())), maxi(when.size(), less.size()))
	var n := 0
	for w in when:
		n = maxi(n, w.split(",", false).size())
	var wide := float(args.get("gap", "1.25"))
	var deep := float(args.get("deep", "2.4"))
	for j in rows:
		var how := hows[mini(j, hows.size() - 1)]
		var part := parts[mini(j, parts.size() - 1)]
		times = when[mini(j, when.size() - 1)].split(",", false)
		for i in times.size():
			var r: NpcRig = st._rig()
			if not made.is_empty():
				var c := made[mini(j, made.size() - 1)]
				var o := {"class": c, "seed": args.get("seed", "1"), "wear": args.get("wear", "nanuniform,lobecap" if c == "nandroid" else "")}
				for k in ["model", "grade", "mix", "holes", "soot"]:
					if args.has(k):
						o[k] = args[k]
				if not less.is_empty() and less[mini(j, less.size() - 1)] != "none":
					o["lose"] = less[mini(j, less.size() - 1)]
				r.build_droid(o)
			elif args.has("who"):
				r.build_random(int(args["who"]), args.get("male", "0") == "1", args.get("tag", "metro"), 0.5, 30.0)
			else:
				r.build_reference()
			_arm(r, args)
			if not spans.is_empty():
				_whole(r, spans[mini(j, spans.size() - 1)], float(times[i]), args)
			else:
				play(r, how, part, float(times[i]), args)
			r.show_arms(Vector2(1, 0))
			# (seen from in front: the first on the left)
			r.position += Vector3(((times.size() - 1) * 0.5 - i) * wide, 0, j * deep)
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


## Current, from the touch to the time when she can stand again: as `life/spark.rs` has it happen, and with nobody in there to say so.
static func _whole(r: NpcRig, whole: String, till: float, args: Dictionary) -> void:
	var span := whole.split("/")
	var fit := float(span[0])
	var dark := float(span[1]) if span.size() > 1 else 0.0
	var slack := float(args.get("slack", "0.85"))
	var o := {"gaze": Vector3(0.2, 1.45, -3.0), "stance": "stand"}
	for k in 80:
		r.puppet(STEP, o)
	r.hurt_with({"how": "shock", "part": args.get("part", "chest"), "power": 0.1})
	var t := 0.0
	while t < till:
		t += STEP
		var held := t < fit
		var out := t - fit
		var limp := 0.0 if held else maxf(slack - 0.022 * maxf(out - dark, 0.0), 0.0)
		r.suffer({"fit": float(args.get("fit", "0.75")) if held else 0.0, "smoke": clampf(t / fit, 0.0, 0.45) if held else maxf(0.45 - out / 70.0, 0.0), "limp_al": limp, "limp_ar": limp * 0.92, "limp_ll": limp * 0.80, "limp_lr": limp * 0.86})
		o["dark"] = 1.0 if not held and out < dark else 0.0
		o["boot"] = maxf(dark - out, 0.0) if not held else 0.0
		o["stance"] = "down" if not held and dark > 0.0 and out < dark + 0.4 else "stand"
		o["shock"] = 0.8 if held else maxf(0.8 - out * 0.22, 0.0)
		o["mood"] = {"pain": 0.9, "fear": 0.8} if held else {"fear": 0.6, "sadness": 0.4}
		r.puppet(STEP, o)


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
