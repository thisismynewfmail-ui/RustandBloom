extends Node3D
## What weapons do to the air, to walls and to people, as it is seen and heard. What happens comes out of the simulation
## as events (`BloomWorld.happenings`), and here each of them is turned into one or two mixtures (`blaze_mixes.gd`), thrown
## somewhere, some way; from there on `BloomBlaze` moves every grain of it. In the studio the same events are made up
## (`studio_blaze.gd`), so whatever is seen there is what one sees in the game.

const Mixes := preload("res://scripts/blaze_mixes.gd")
const Harmed := preload("res://scripts/blaze_harm.gd")

const How := Mixes.How
## As the gunsmith counts them (`bloom_arms`: `Action`, `Class`, `Maker`, `Cue`).
enum Act { SLIDE, WHEEL, TOP_BREAK, AUTO, OPEN, BOLT, PUMP, LEVER, BREAK, MUZZLE, SPIN, CELL, JARS, CRANK, TANK, DRAW, WINDLASS, HAND }
enum Kind { PISTOL, REVOLVER, SMG, CARBINE, RIFLE, LONG, SHOTGUN, SCATTER, ROTARY, THUMPER, RAY, RAIL, ARC, FLAMER, EMITTER, BOW, CROSSBOW }
enum Cue { MAG_OUT, MAG_IN, BOLT_BACK, BOLT_HOME, ROUND_IN, LATCH, SHUT, CASES, PUMP_BACK, PUMP_HOME, POWDER, RAM, COCK, CELL_OUT, CELL_IN }
const MAKERS := ["hob", "verrier", "union", "quietline", "raijin", "eisenbart", "shirakawa", "cinderlock", "wrackham", "sethar", "gutter", "tarnish", "visitor", "husbandry", "elder", "nobody"]
## How large a flash each kind has.
const LARGE := {0: 1.15, 1: 1.6, 2: 1.05, 3: 1.45, 4: 2.1, 5: 2.8, 6: 2.4, 7: 3.0, 8: 1.7, 9: 1.5, 10: 1.2, 11: 2.6, 14: 0.8}
## What each load does besides (`Load`): nothing, then current, fire, cold and so on.
const LOADS := [-1, How.SHOCK, How.FIRE, How.COLD, How.ACID, How.PLASMA, How.SONIC, How.FORCE, How.TOXIN, How.BLAST, How.TOXIN]
const ELECTRIC := Color("8fd0ff")

var fx: Node
var game: Node
var world: BloomWorld
var air := BloomBlaze.new()
var harmed: CanvasLayer
var _m := {}
## what is on its way: how it hurts, its colour
var _loose := {}
var _last_mark := Vector3.INF
var _fires := []
var _zapped := []
## where current is running over the ground: how much longer, where, how much
var _earths := []
## walls that are on fire: for how much longer
var _alight := []
## what will go past one's head: in how long, from where, to where, what
var _passing := []
## who has just been struck and is not flesh: what they are cased in, and whether it has given (`_rent`)
var _iron := {}


func setup(f: Node) -> void:
	fx = f
	game = f.game
	world = f.world


func _ready() -> void:
	add_child(air)
	for k in Mixes.ALL:
		var v: Array = Mixes.ALL[k]
		if k.begins_with("flash_"):
			# (a larger one is larger, and not several)
			v = v.map(func(q): return q if q.has("more") or q["of"] in ["puff", "spark", "ember", "lamp"] else q.merged({"more": Vector3(0, 0.55, 0.3)}))
		_m[k] = air.learn(k, v)
	if game:
		harmed = Harmed.new()
		harmed.game = game
		add_child(harmed)
		air.flicker(Prefs.v["flicker"])
		Prefs.changed.connect(func(): air.flicker(Prefs.v["flicker"]))


## Throw one of the mixtures.
func _toss(mix: String, at: Vector3, way: Vector3, hue := Color.WHITE, k := 1.0, who := 0, on := 0) -> void:
	air.toss_out(_m[mix], at, way, hue, k, who, on)


## Go on throwing it, from a point or from a part of somebody, or from the end of their weapon.
func _keep(mix: String, rate: float, secs: float, at: Vector3, way := Vector3.UP, hue := Color.WHITE, k := 1.0, who := 0, part := "", late := 0.0, on := 0) -> void:
	air.keep_on(_m[mix], who, part, at, way, hue, k, rate, secs, late, on)


## Say it to whoever makes the noises, if they know the word.
func _ear(what: String, a: Array) -> bool:
	if game and game.ears and game.ears.arms.has_method(what):
		game.ears.arms.callv(what, a)
		return true
	return false


func _process(dt: float) -> void:
	if game and game.player:
		var p = game.player
		air.own(p.cam.global_transform, p.hand.transform, p.third > 0 or p.hovering, p.hold)
		go(dt, p.cam.global_transform)


## One frame of all of it. The studio calls this by itself, with a clock of its own.
func go(dt: float, eye: Transform3D) -> void:
	_zapped.clear()
	air.step(dt, world, eye)
	_fires = _fires.filter(func(f): f[1] -= dt; return f[1] > 0.0)
	for q in _earths:
		q[0] -= dt
		if randf() < dt * 16.0:
			air.along_ground(world, q[1], q[2], ELECTRIC, q[3], q[4])
	_earths = _earths.filter(func(q): return q[0] > 0.0)
	if game == null:
		return
	var v = air.fallen()
	if v != null:
		for q in v:
			if not _ear("fall", [q[0], q[1], q[3]]) and q[2] > 0.25:
				game.ears.at("metal" if q[0] != "paper" else "click", q[1], q[2] * 0.10, 1.9)
	for q in _passing:
		q[0] -= dt
		if q[0] <= 0.0:
			_ear("whizz", [q[1], q[2], q[3]])
	_passing = _passing.filter(func(q): return q[0] > 0.0)
	# whatever burns goes on being heard, and whatever is being eaten through (as somebody other than whoever it is: their
	# weapon has its own things to say)
	var ill = air.ailing()
	if ill != null:
		for q in ill:
			if q[2] > 0.05:
				_ear("hum", [q[0] + 1000000, "burn", q[1], q[2]])
			if q[3] > 0.05:
				_ear("hum", [q[0] + 1000000, "acid", q[1], q[3]])
			if q[4] > 0.0:
				_ear("hum", [q[0] + 1000000, "seize", q[1], q[4]])
			if q[5] > 0.05 and randf() < dt * (0.4 + 1.6 * q[5]):
				game.ears.at("arm.spit", q[1], 0.25 + 0.4 * q[5])
	for i in _alight.size():
		_alight[i][0] -= dt
		_ear("hum", [-1 - i, "burn", _alight[i][1], clampf(_alight[i][0] * 0.5, 0.0, 0.4)])
	_alight = _alight.filter(func(q): return q[0] > 0.0)


# ------------------------------------------------------------- what has happened

## Something has happened. True if that was all there was to do about it.
func take(e: Dictionary) -> bool:
	match e["kind"]:
		"fired": _fired(e)
		"loosed": _loosed(e)
		"bounced":
			air.bounce(e["id"], e["at"], e["vel"])
			_toss("do_lead", e["at"], Vector3.UP)
			_ear("fall", ["mag", e["at"]])
		"landed": _landed(e)
		"arced": _arced(e)
		"burst": _burst(e)
		"scar": _scar(e)
		"strike": _struck(e)
		"rent": _rent(e)
		"leak":
			_toss("leak" if e["amount"] > 0.3 else "drip", e["at"], e["dir"], e["hue"], 0.6 + 0.8 * float(e["amount"]))
			if game and e["amount"] < 0.2 and randf() < 0.35:
				game.ears.at("arm.iron.drip", e["at"], 0.4)
			return false
		"sound":
			if e["name"] == "arm.iron.lamp":
				_toss("lamp_goes", e["at"], Vector3.UP)
			return false
		"worked": _worked(e)
		"shot": air.line(1, e["from"], e["to"], Color("ffe0a0"), 0.010, 1.6, 260.0, 3.0, 0.0, 0)
		"spark": _toss("hit_metal", e["at"], Vector3.UP)
		"hurt":
			if harmed:
				harmed.hurt(e)
			return false
		_: return false
	return true


## One's own shot, in the frame in which the finger has come down: the weapon, the end of it, and which way that looks.
func flash(weapon: Dictionary, at: Vector3, way: Vector3, charge := 0.0) -> void:
	_flash(weapon, at, way, 1, charge)


func _flash(w: Dictionary, at: Vector3, way: Vector3, who: int, charge := 0.0) -> void:
	var c: int = w["class"]
	var act: int = w["action"]
	var hue: Color = w["hue"]
	var maker: int = w["maker"]
	if not _ear("shot", [w, at, who == 1, charge]) and game:
		var n := "rifle" if w["how"] == How.HEAVY else ("shotgun" if w["pellets"] > 3 else ("zap" if act in [Act.CELL, Act.JARS] else ("bow" if act in [Act.DRAW, Act.WINDLASS] else "pistol")))
		if who == 1:
			game.sound(n, 0.8)
		else:
			game.ears.at(n, at, 1.0)
	match c:
		Kind.BOW, Kind.CROSSBOW:
			return
		Kind.ARC:
			_toss("spit", at, way, hue if w["load"] > 0 else ELECTRIC, 0.7, who)
			return
		Kind.FLAMER:
			_toss("do_beam", at, way, Mixes.FIRE, 0.6, who)
			return
		Kind.EMITTER:
			_toss("flash_light", at, way, hue, 0.5, who)
			return
		Kind.THUMPER:
			_toss("thoomp", at, way, hue, 1.0, who)
	var k: float = LARGE.get(c, 1.0)
	if maker == 4 and w.get("load", 0) == 0:
		# (theirs is never quite yellow)
		hue = hue.lerp(ELECTRIC, 0.72)
	_toss("flash_" + MAKERS[maker], at, way, hue, k, who)
	_toss("flash_light", at, way, hue, 0.7 + 0.3 * k if maker != 3 else 0.25, who)
	var port := _end(who, at, 2)
	var side := way.cross(Vector3.UP).normalized()
	match maker:
		4:
			for i in 3:
				var out := (way * randf_range(0.1, 0.9) + side.rotated(way.normalized(), randf() * TAU)).normalized()
				air.leap(PackedVector3Array([at, at + out * randf_range(0.10, 0.24) * sqrt(k)]), 0, hue, 0.12, 0.09)
		7:
			# it has to go somewhere
			for s in [-1.0, 1.0]:
				_toss("vent", port, side * s + way * 0.35 + Vector3.UP * 0.15, Color.WHITE, (0.5 + 0.35 * k) * (0.45 if who == 1 else 1.0))
		10:
			if randf() < 0.35:
				_toss("pan", port, Vector3.UP, hue, 0.9)
	if act == Act.MUZZLE:
		_toss("powder", at, way, hue, k * 0.5, who)
		_toss("pan", port, Vector3.UP + side * 0.4, hue)
	elif w["how"] in [How.GUN, How.HEAVY, How.SHOT] and c != Kind.RAIL:
		_keep("barrel_smoke", 5.0 + 5.0 * k, 1.5, at, Vector3.UP, Color.WHITE, 0.8 + 0.3 * k, who, "end", 0.10)
	match act:
		Act.SLIDE, Act.AUTO, Act.OPEN, Act.SPIN:
			_eject(w, who)


## Current in the ground, for as long as there is any: if it conducts there at all.
func _earth(at: Vector3, normal: Vector3, k: float, wet: bool, secs: float) -> void:
	if air.along_ground(world, at, normal, ELECTRIC, k, wet):
		_earths.append([secs, at, normal, k, wet])


## Which of the cases it is, out of the side of it.
func _eject(w: Dictionary, who: int, down := false) -> void:
	var mix := ""
	match int(w["class"]):
		Kind.PISTOL, Kind.SMG, Kind.REVOLVER: mix = "case_short"
		Kind.CARBINE, Kind.RIFLE: mix = "case_long"
		Kind.LONG: mix = "case_large"
		Kind.ROTARY: mix = "case_belt"
		Kind.SHOTGUN: mix = ["hull", "hull_blue", "hull_green"][int(w["maker"]) % 3]
		Kind.THUMPER: mix = "bomb_case"
		_: return
	air.eject(world, _m[mix], who, 1.0, down)


## Where the end of somebody's weapon is, which way it looks, and where cases come out: 0, 1, 2.
func _end(who: int, or_else: Vector3, which := 0) -> Vector3:
	var v: Array = air.ends(world, who)
	return v[which] if v.size() > 0 else or_else


## Where everything that is there at once has got to.
func _fired(e: Dictionary) -> void:
	var w: Dictionary = e["weapon"]
	var by: int = e["by"]
	var at := _end(by, e["from"])
	var ends: Array = e["ends"]
	var hue: Color = w["hue"]
	var c: int = w["class"]
	var how: int = w["how"]
	if by != 1:
		var way: Vector3 = (ends[0]["at"] - at).normalized() if ends.size() > 0 else Vector3.ZERO
		if way == Vector3.ZERO:
			way = _end(by, Vector3.FORWARD, 1)
		_flash(w, at, way, by, e["charge"])
	var from := at
	var last := -1.0
	for q in ends:
		var to: Vector3 = q["at"]
		if c == Kind.RAIL:
			air.line(2, from, to, hue, 0.030, 2.6, 0.0, 0.0, 0.30, 0)
			air.string(_m["rail_ring"], from, to, 0.85, 320.0, hue, 1.0)
			air.string(_m["rail_glyph"], from, to, 0.30, 320.0, hue, 1.0)
			if q["who"] > 0 or q["on"] > 0:
				_toss("beam_light", to, (from - to).normalized(), hue, 1.6)
		elif how == How.BEAM or c == Kind.EMITTER:
			air.line(3, from, to, hue, 0.026, 1.7, 0.0, 0.0, 0.17, by if last < 0.0 else 0)
			if q["who"] > 0 or q["on"] > 0:
				_toss("beam_light", to, (from - to).normalized(), hue)
		elif how in [How.GUN, How.HEAVY, How.SHOT]:
			var thin := how == How.SHOT
			air.line(1, from, to, hue.lerp(Color.WHITE, 0.2), 0.006 if thin else (0.013 if how == How.HEAVY else 0.010), 1.2 if thin else 1.9, 230.0, 1.4 if thin else 3.4, 0.0, 0)
		else:
			air.line(2, from, to, hue, 0.020, 1.8, 0.0, 0.0, 0.10, 0)
		# what goes through one, or off a wall, begins there again
		if last >= 0.0 and to.distance_to(at) < last:
			from = at
		else:
			last = to.distance_to(at)
			if w["pellets"] <= 1:
				from = to
		_besides(w, q, hue)
		if q["who"] == 0 and q["on"] > 0 and not how in [How.GUN, How.HEAVY, How.SHOT, How.BEAM, How.SHOCK]:
			# (what a wall gets from lead, light and current comes with the mark it leaves: `_scar`)
			_harm(how, to, q["normal"], hue, 0.9, q["on"])
	if by != 1 and game and ends.size() > 0 and how in [How.GUN, How.HEAVY, How.SHOT]:
		var ear: Vector3 = game.player.cam.global_position
		if Geometry3D.get_closest_point_to_segment(ear, at, ends[0]["at"]).distance_to(ear) < 2.4:
			_ear("whizz", [at, ends[0]["at"], how])


## What it was loaded with does its own to whatever it arrives in.
func _besides(w: Dictionary, q: Dictionary, hue: Color) -> void:
	var how: int = LOADS[clampi(w.get("load", 0), 0, LOADS.size() - 1)]
	if how < 0 or how == w["how"] or (q["who"] == 0 and q["on"] == 0):
		return
	var k: float = 0.5 if w["pellets"] > 2 else 0.7
	_harm(how, q["at"], q["normal"], hue, k, q["on"])
	if q["who"] > 0 and how == How.SHOCK:
		air.crawl(q["who"], "chest", hue, 0.35, 0.5)


## A little of whatever it is, against anything.
func _harm(how: int, at: Vector3, normal: Vector3, hue: Color, k: float, on := 0) -> void:
	match how:
		How.SHOCK: _toss("spit", at, normal, hue if hue != Color.WHITE else ELECTRIC, k, 0, on)
		How.FIRE: _toss("do_fire", at, normal, hue, k, 0, on)
		How.COLD: _toss("do_cold", at, normal, hue, k, 0, on)
		How.ACID: _toss("do_acid", at, normal, hue, k, 0, on)
		How.PLASMA: _toss("do_plasma", at, normal, hue, k, 0, on)
		How.BEAM: _toss("do_beam", at, normal, hue, k, 0, on)
		How.SONIC: _toss("do_sonic", at, normal, hue, k, 0, on)
		How.FORCE: _toss("do_force", at, normal, hue, k, 0, on)
		How.TOXIN: _toss("do_toxin", at, normal, hue, k, 0, on)
		How.BLAST: _toss("backfire", at, normal, hue, k, 0, on)


# ------------------------------------------------------------- what takes its time

func _loosed(e: Dictionary) -> void:
	var w: Dictionary = e["weapon"]
	var by: int = e["by"]
	var hue: Color = w["hue"]
	var how: int = w["how"]
	var at := _end(by, e["from"])
	# what it looks like, what it leaves behind it, how often, how large
	var a: Array
	match how:
		How.BOW, How.POINT: a = ["quarrel" if w["class"] == Kind.CROSSBOW else "arrow", "", 0.0, 1.0]
		How.BLAST: a = ["bomb", "trail_smoke", 46.0, 1.0]
		How.FIRE: a = ["", "tongue_fire", 46.0, 1.0]
		How.COLD: a = ["shard", "trail_cold", 80.0, 1.0]
		How.ACID: a = ["glob", "trail_acid", 60.0, 1.0]
		How.TOXIN: a = ["glob", "trail_toxin", 60.0, 0.7]
		How.SONIC: a = ["", "trail_sonic", 58.0, 1.0]
		How.FORCE: a = ["", "trail_force", 44.0, 1.0]
		How.SHOCK: a = ["ball", "trail_shock", 90.0, 0.9]
		_: a = ["ball", "trail_ball", 100.0, 1.0]
	var load: int = LOADS[clampi(w.get("load", 0), 0, LOADS.size() - 1)]
	if how in [How.BOW, How.POINT] and load >= 0:
		# an arrow with something on the end of it
		a[1] = {How.FIRE: "trail_smoke", How.COLD: "trail_cold", How.ACID: "trail_acid", How.TOXIN: "trail_toxin", How.SHOCK: "trail_shock"}.get(load, "")
		a[2] = 30.0
	_loose[e["id"]] = [how, hue, load]
	if _loose.size() > 300:
		_loose.clear()
	if by != 1 and game and how != How.FIRE:
		var vel: Vector3 = e["vel"]
		var ear: Vector3 = game.player.cam.global_position
		var t: float = (ear - e["from"]).dot(vel) / maxf(vel.length_squared(), 1.0)
		if t > 0.05 and t < 3.0 and (e["from"] + vel * t).distance_to(ear) < 4.0 and _passing.size() < 8:
			_passing.append([t, e["from"], e["from"] + vel * (t + 0.5), how])
	air.fly(e["id"], by, a[0], e["from"], e["vel"], e["fall"], at, hue, a[3], _m[a[1]] if a[1] != "" else -1, a[2])


func _landed(e: Dictionary) -> void:
	var v: Vector3 = air.land(world, e["id"], e["at"], e["normal"], e["who"])
	var q: Array = _loose.get(e["id"], [How.GUN, Color.WHITE, -1])
	_loose.erase(e["id"])
	var how: int = q[0]
	if e["on"] == 0 and e["who"] == 0:
		return
	if how in [How.BOW, How.POINT]:
		_toss("do_lead", e["at"], e["normal"])
		if q[2] >= 0:
			_harm(q[2], e["at"], e["normal"], q[1], 0.7, e["on"])
	elif e["who"] > 0 and how != How.BLAST:
		_harm(how, e["at"], -v.normalized(), q[1], 0.9)
	elif how != How.BLAST:
		_harm(how, e["at"], e["normal"], q[1], 1.0, e["on"])


func _arced(e: Dictionary) -> void:
	var p: PackedVector3Array = e["path"]
	var by: int = e["by"]
	var hue: Color = e["weapon"]["hue"] if e["weapon"]["load"] > 0 else ELECTRIC
	p[0] = _end(by, p[0])
	if by != 1:
		_flash(e["weapon"], p[0], (p[1] - p[0]).normalized() if p.size() > 1 else Vector3.FORWARD, by)
	air.leap(p, by, hue, clampf(e["force"] * 0.5, 0.35, 1.0), 0.17)
	for i in range(1, p.size()):
		if randf() < 0.45:
			_toss("spit", p[i], (p[i - 1] - p[i]).normalized(), hue, 0.6)


# ------------------------------------------------------------- where it arrives

func _burst(e: Dictionary) -> void:
	var size: float = e["size"]
	var at: Vector3 = e["at"]
	if size < 1.0:
		_toss("backfire", at, Vector3.UP, Color.WHITE, 1.0)
		_ear("burst", [e["how"], at, size])
		return
	var k := clampf(size / 3.0, 0.5, 2.0)
	# what it throws up it takes from the ground, if there is any; in the air there is nothing for it to run along
	var under = air.under(world, at)
	var low: bool = under.x > 0.0 and under.y < 0.4 * size
	_toss("blast", at, Vector3.UP, Color.WHITE, k, 0, int(under.x))
	if low:
		var floor_: Vector3 = at + Vector3.DOWN * (under.y - 0.06)
		_toss("blast_low", floor_, Vector3.UP, Color.WHITE, k, 0, int(under.x))
		for i in int(2 + size):
			var out := Vector3(randf_range(-1, 1), 0.02, randf_range(-1, 1)) * size * 0.4
			_keep("wall_fire", 16.0, randf_range(0.8, 2.6), floor_ + out, Vector3.UP, Color.WHITE, 0.9, 0, "", 0.15)
	else:
		_toss("blast_high", at, Vector3.UP, Color.WHITE, k)
	if game:
		var far: float = game.player.cam.global_position.distance_to(at)
		if not _ear("burst", [e["how"], at, size]):
			game.ears.at("thunder", at, 1.0, 1.6)
		if far < size * 5.0:
			game.player.jolt(6.0 * (1.0 - far / (size * 5.0)))
			if harmed:
				harmed.shake(1.0 - far / (size * 5.0))


## By what it was, what is left on a wall: the mark, how large, how long it lasts. (What lead leaves goes by the block.)
const SCARS := {
	How.EDGE: ["cut", 0.55, 120.0], How.CLUB: ["crack", 0.42, 100.0], How.BLUNT: ["crack", 0.30, 80.0], How.CRUSH: ["crack", 0.80, 130.0], How.WHIP: ["lash", 0.60, 60.0], How.SHOCK: ["burns", 0.40, 100.0],
	How.FIRE: ["scorch", 0.62, 110.0], How.COLD: ["frost", 0.80, 22.0], How.ACID: ["acid", 0.42, 100.0], How.PLASMA: ["seared", 0.34, 110.0], How.BEAM: ["seared", 0.17, 60.0], How.SONIC: ["rings", 0.70, 60.0],
	How.FORCE: ["rings", 0.95, 80.0], How.TOXIN: ["stain", 0.50, 50.0], How.BLAST: ["scorch", 1.0, 160.0],
}
const HOLES := {"stone": "hole", "wood": "pit", "metal": "dent", "glass": "star", "soil": "crater", "flesh": "pit"}


func _scar(e: Dictionary) -> void:
	var how: int = e["how"]
	var on: int = e["on"]
	var at: Vector3 = e["at"]
	var n: Vector3 = e["normal"]
	var size: float = e["size"]
	var of: String = BloomBlaze.made_of(on)
	if how != How.BLAST and not _ear("hit", [how, on, at, clampf(size, 0.2, 1.0)]) and game and not how in [How.FIRE, How.BEAM]:
		game.ears.at({"soil": "soil", "wood": "wood", "metal": "metal", "glass": "glass", "leaves": "leaves", "flesh": "flesh"}.get(of, "stone"), at, 0.5)
	var hard := how in [How.GUN, How.HEAVY, How.SHOT, How.BOW, How.POINT, How.EDGE, How.CLUB, How.CRUSH, How.BLUNT]
	# what it throws up is thrown up by the block
	if hard:
		_toss("hit_" + of, at, n, Color.WHITE, clampf(0.45 + 0.55 * size, 0.4, 1.7) * (0.5 if how == How.SHOT else 1.0), 0, on)
	elif how == How.BEAM or how == How.SHOCK:
		_harm(how, at, n, Color.WHITE if how == How.SHOCK else Color("ffd0a0"), 0.8, on)
	if of in ["water", "leaves"]:
		if how == How.SHOCK:
			_earth(at, n, 1.0, true, 0.5)
		return
	if how == How.SHOCK:
		_earth(at, n, 0.7, of == "metal" or air.wet() > 0.15, 0.3)
	elif how == How.FIRE:
		# it licks at the wall it has got to, a few tongues at a time and not everywhere at once
		if _fires.any(func(f): return f[0].distance_to(at) < 0.34):
			return
		_fires.append([at, 0.7])
		var secs := randf_range(1.0, 2.0) + size
		_keep("wall_fire", 26.0, secs, at + n * 0.05, n * 0.5 + Vector3.UP, Color.WHITE, 1.1)
		if _alight.size() < 4:
			_alight.append([secs, at])
		_keep("wall_light", 9.0, 1.4, at + n * 0.1, n)
	elif how == How.ACID:
		_keep("wall_fizz", 9.0, 4.0, at, n)
	elif how == How.COLD:
		_keep("wall_cold", 6.0, 5.0, at, n)
	var kind: String
	var wide: float
	var lasts: float
	if how in [How.GUN, How.HEAVY, How.SHOT, How.BOW, How.POINT]:
		kind = HOLES.get(of, "hole")
		wide = (0.11 + 0.10 * size) * (0.75 if how == How.SHOT else 1.0) * (1.8 if of == "glass" else (1.35 if of == "soil" else 1.0))
		lasts = 140.0
	else:
		var s: Array = SCARS[how]
		kind = "crater" if of == "soil" and how in [How.CLUB, How.CRUSH, How.BLUNT, How.EDGE] else s[0]
		wide = size * 1.7 if how == How.BLAST else s[1] * (0.75 + 0.35 * size)
		lasts = s[2]
	if how in [How.BEAM, How.FIRE]:
		if _last_mark.distance_to(at) < wide * 0.35:
			return
		_last_mark = at
	air.mark(world, kind, at, n, on, wide, BloomBlaze.tone(on), lasts * randf_range(0.8, 1.2))


## Something has been struck that is not flesh, or has come away from whoever it was a part of. This is told before the blow itself:
## what flies off them goes by what they are cased in, and `_struck` knows by it that there is nobody there who bleeds.
func _rent(e: Dictionary) -> void:
	var at: Vector3 = e["at"]
	var out: Vector3 = -(e["dir"] as Vector3)
	out = out.normalized() if out.length() > 0.01 else Vector3.UP
	var how: int = e["how"]
	var force: float = e["force"]
	var who: int = e["who"]
	if e["off"]:
		_toss("limb_off", at, (Vector3.UP * 0.5 - out).normalized(), e["hue"], 1.0)
		air.crawl(who, e["part"], ELECTRIC, 0.7, 0.6)
		_keep("smoulder", 7.0, 3.5, at, Vector3.UP, Color.WHITE, 0.8, 0, "", 0.1)
		return
	_iron[who] = [e["skin"], e["gives"]]
	var mix := "iron_" + String(Mixes.SKINS[e["skin"]])
	if how in [How.BLUNT, How.EDGE, How.POINT, How.GUN, How.BOW, How.HEAVY, How.SHOT, How.CLUB, How.CRUSH, How.WHIP, How.FORCE, How.BLAST] or e["gives"]:
		_toss(mix + ("_gives" if e["gives"] else ""), at, out, e["hue"], 0.6 + 0.7 * force)
	if e["gives"] or how in [How.GUN, How.HEAVY, How.SHOT, How.POINT, How.BEAM, How.PLASMA] and force > 0.3:
		_toss("iron_short", at, out, ELECTRIC, 0.5 + 0.6 * force)


## A body has been struck: what flies off it, and what goes on on it for a while.
func _struck(e: Dictionary) -> void:
	var at: Vector3 = e["at"]
	if at == Vector3.ZERO:
		return
	var how: int = e["how"]
	var force: float = e["force"]
	var who: int = e["who"]
	var out: Vector3 = -(e["dir"] as Vector3)
	out = out.normalized() if out.length() > 0.01 else Vector3.UP
	var iron: Array = _iron.get(who, [])
	_iron.erase(who)
	if iron.size() > 0:
		_ear("iron", [how, iron[0], at, force, iron[1]])
	elif not _ear("flesh", [how, at, force]) and game and how == How.SHOCK:
		game.ears.at("zap", at, 0.8)
	if force > 0.05 or how in [How.SHOCK, How.WHIP, How.FIRE, How.ACID]:
		_ear("cry", [who, how, force, at])
	if who == 1 and game and game.player.third == 0 and not game.player.hovering:
		# (one does not see oneself being struck: one sees one's hands, and the rest is `blaze_harm.gd`)
		if how == How.SHOCK:
			air.crawl(1, "right forearm", ELECTRIC, clampf(0.5 + force, 0.5, 1.2), 0.5 + force)
			_toss("prong", _end(1, at), Vector3.UP, ELECTRIC, 4.0, 1)
		return
	match how:
		How.SHOCK:
			var k := clampf(0.55 + force * 0.6, 0.5, 1.2)
			_toss("touch", at, out + Vector3.UP * 0.35, ELECTRIC, k)
			air.crawl(who, e["part"], ELECTRIC, k, 0.55 + 1.3 * k)
			# where it went in goes on smoking
			_keep("singe", 9.0, 2.6 + 1.6 * k, at, Vector3.UP, Color.WHITE, 0.9, who, e["part"], 0.18)
			_earth(at, Vector3.ZERO, k, air.wet() > 0.15, 0.3 + 0.5 * k)
			for q in _zapped:
				if q[0] != who and q[1].distance_to(at) < 3.4:
					air.leap(PackedVector3Array([q[1], at]), 0, ELECTRIC, 0.6, 0.22)
			_zapped.append([who, at])
		How.WHIP:
			var side := out.cross(Vector3.UP).normalized()
			var slant := (side + Vector3.UP * randf_range(-0.5, 0.5)).normalized() * 0.30
			var k: float = Prefs.v["blood"] if iron.is_empty() else 0.0
			if k > 0.05:
				air.string(_m["mist"], at - slant + out * 0.05, at + slant + out * 0.05, 0.035, 0.0, Color.WHITE, 0.5 + 0.5 * k)
			_toss("crackle_air", at + out * 0.05, out)
		How.EDGE: _toss("do_edge", at, out, Color.WHITE, 0.8 + 0.4 * force)
		How.POINT: _toss("do_point", at, out)
		How.BLUNT, How.CLUB, How.CRUSH: _toss("do_blunt", at, out, Color.WHITE, 0.7 + 0.8 * force)
		How.GUN, How.HEAVY, How.SHOT: _toss("do_lead", at, out)
		How.BOW, How.BLAST: pass
		_:
			_harm(how, at, out, {How.FIRE: Mixes.FIRE, How.COLD: Mixes.FROST, How.ACID: Mixes.SOUR, How.TOXIN: Mixes.VENOM}.get(how, Color("ffe6c0")), 0.6 + 0.6 * force)
			if how in [How.PLASMA, How.BEAM, How.FIRE]:
				_keep("singe", 7.0, 2.0 + 2.0 * force, at, Vector3.UP, Color.WHITE, 1.0, who, e["part"], 0.2)


## Somebody's hands at a weapon: what falls out of it.
func _worked(e: Dictionary) -> void:
	var by: int = e["by"]
	var w: Dictionary = e.get("weapon", {})
	if not _ear("works", [e["name"], w, e["at"]]) and game:
		game.ears.at(e["name"], e["at"], 0.5)
	if w.is_empty():
		return
	match int(e["cue"]):
		Cue.BOLT_BACK, Cue.PUMP_BACK:
			if w["action"] in [Act.BOLT, Act.PUMP, Act.LEVER]:
				_eject(w, by)
		Cue.CASES:
			for i in clampi(w["full"], 1, 8):
				_eject(w, by, true)
		Cue.MAG_OUT, Cue.CELL_OUT:
			air.drop_mag(by, 0.10 * float(w.get("reload", 2.0)))
