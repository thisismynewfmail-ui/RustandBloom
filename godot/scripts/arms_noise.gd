extends Node3D
## What one hears of weapons, and of the people they are used on. `Sounds` hands on to here whatever is called `arm.` or `cry.`,
## and whatever the effects want heard; how each of them is made is in `sound/arms.rs`.
##
## Nothing is made while somebody waits for it. What every fight is made of, and what every weapon there is says when it goes off,
## is made on another thread while the world is; the rest of a weapon when the first of its kind is met. Until that is ready,
## something like it stands in.

enum { BLUNT, EDGE, POINT, SHOCK, GUN, BOW, HEAVY, SHOT, CLUB, CRUSH, WHIP, FIRE, COLD, ACID, PLASMA, BEAM, SONIC, FORCE, TOXIN, BLAST }

## What somebody who was put together is cased in, as `Skin` in `life/iron.rs` counts it; and how high each class of them speaks.
const SKINS := ["porcelain", "lacquer", "casting", "plate", "sheet"]
const BOXES := [0.66, 1.10, 1.24, 0.66, 0.80]

## metres a second
const SOUND := 340.0
## How far from it a thing is as loud as it gets, metres. What is not here, 3.5
const REACH := {"touch": 7.0, "whip": 16.0, "lash": 9.0, "crunch": 6.0, "clash": 9.0, "spit": 3.2, "dry": 1.2, "dead": 1.2, "draw": 1.4, "unsheathe": 2.6, "drop": 4.0, "heave": 2.0, "burn": 6.0, "freeze": 5.0, "fizz": 4.0, "hum": 8.0,
	"sear": 7.0, "shove": 9.0, "sting": 2.5, "catch": 7.0, "cut": 4.5, "club": 5.5, "hit": 5.0, "stuck": 4.5, "skip": 7.0, "whizz": 2.5, "case": 1.8, "cases": 2.2, "with": 9.0, "string": 2.5,
	"porcelain": 7.0, "lacquer": 5.5, "casting": 5.5, "plate": 9.0, "sheet": 7.0, "skate": 7.0, "limb": 9.0, "fall": 7.0, "relay": 2.6, "servo": 2.4, "off": 3.2, "on": 3.0, "box": 3.4, "lamp": 6.0, "drip": 1.1}
## What goes on, and what that is made of: which loops, how loud each is when there is hardly any of it and when there is all there
## can be, how high, how late it comes in (1 evenly, more is later), and its reach.
const HUMS := {
	"hum": [["hum", 0.34, 0.46, 1.0, 1.03, 1.0, 1.3]],
	"charge": [["hum", 0.36, 0.70, 1.0, 1.10, 1.0, 1.6], ["crackle", 0.0, 1.8, 0.80, 1.34, 1.25, 4.0], ["whine", 0.0, 0.50, 0.55, 1.60, 1.7, 3.0]],
	"gather": [["whine", 0.08, 0.80, 0.50, 1.95, 1.0, 3.5], ["hum", 0.0, 0.8, 1.0, 1.30, 1.0, 2.0], ["crackle", 0.0, 1.0, 0.9, 1.45, 3.0, 4.0]],
	"spin": [["spin", 0.0, 1.2, 0.35, 1.15, 0.7, 5.0]],
	"draw": [["creak", 0.0, 0.60, 0.80, 1.35, 1.0, 1.4]],
	"jet": [["jet", 0.35, 1.0, 0.80, 1.05, 0.7, 7.0]],
	"arc": [["arc", 0.4, 1.3, 0.92, 1.06, 0.7, 8.0]],
	"beam": [["beam", 0.35, 0.9, 0.94, 1.04, 0.7, 6.0]],
	"wave": [["wave", 0.35, 1.0, 0.92, 1.06, 0.7, 8.0]],
	"burn": [["burn", 0.2, 1.4, 0.90, 1.05, 0.8, 4.5]],
	"acid": [["fizz", 0.10, 0.75, 0.90, 1.10, 1.0, 2.6]],
	"steam": [["steam", 0.0, 0.70, 0.85, 1.15, 1.6, 2.6]],
	"star": [["star", 0.18, 0.55, 1.0, 1.0, 1.0, 1.8]],
	"wet": [["wet", 0.18, 0.55, 1.0, 1.0, 1.0, 1.8]],
	"stone": [["stone", 0.18, 0.60, 1.0, 1.0, 1.0, 2.4]],
	"pilot": [["burn", 0.05, 0.13, 1.45, 1.45, 1.0, 1.0], ["steam", 0.02, 0.05, 1.5, 1.5, 1.0, 1.0]],
	"ears": [["ears", 0.0, 0.55, 1.0, 1.0, 1.0, 0.0]],
	"seize": [["seize", 0.45, 1.25, 0.90, 1.12, 0.8, 5.5], ["crackle", 0.10, 0.90, 0.80, 1.15, 1.4, 3.5]],
}
## Other words for the same.
const ALSO := {"prong": "charge", "coil": "gather", "fire": "burn", "fizz": "acid", "crackle": "charge", "creak": "draw"}
## What comes out in a stream: whoever says that somebody is shooting has said this too.
const STREAMS := ["jet", "arc", "beam", "wave"]
## What does not come in blows but goes on arriving: how long before it is worth hearing again in the same place, seconds
## (and a bang is told of twice: that it has gone off, and what the ground looks like now)
const LASTS := {SHOCK: 0.28, FIRE: 0.40, COLD: 0.45, ACID: 0.50, PLASMA: 0.12, BEAM: 0.34, SONIC: 0.40, BLAST: 0.06}
## What the simulation says of a blow by itself: enough, unless somebody has said it better a moment ago.
const BLOWS := ["arm.touch", "arm.crunch", "arm.lash", "arm.burn", "arm.freeze", "arm.fizz", "arm.hum", "slash", "thud", "flesh"]


## A player, and whom it is busy for.
class Voice:
	var node: Node
	var whose := ""
	var since := -9.0
	var loud := 0.0


var ears: Node
var game: Node
## the works, and whatever else a head has been built into: `mill_noise.gd` has all of that, and has it made here
var mill: Node3D = preload("res://scripts/mill_noise.gd").new()
var _made := {}  # a name: its takes
var _last := {}  # and which of them was heard last
var _owed := {}  # names somebody is at work on
var _instead := {}  # and what stands in for them meanwhile
var _said := {}  # what a sort of weapon says, by its numbers
var _wide: Array[Voice] = []  # for what carries
var _near: Array[Voice] = []  # for what is heard from a few steps away
var _own: Array[Voice] = []  # what is in one's own hands has no distance to come from
var _on := {}  # what goes on, by who and what
var _called := {}  # when somebody last saw to it that theirs does
var _crackling := []
var _smouldering := []
var _look_t := 0
var _late := []  # still on its way: the further off, the later
var _hands := []  # who has been shooting, and from where
var _hurt := []  # those who have not cried out yet
var _cried := {}  # until when somebody is busy doing so
var _told := []  # blows that have been heard already
var _sore := []  # and where something is still arriving
var _swung := -9.0  # when one last swung what one has in one's own hand
var _begun := false
var _t := 0.0
var _stun := 0.0  # how much of one's hearing the last shot has taken
var _open := 1.0  # how much sky there is


func _ready() -> void:
	# what is behind a wall has no edge to it, and a room gives back what is let off in it
	var dull := AudioEffectLowPassFilter.new()
	dull.cutoff_hz = 640.0
	dull.resonance = 0.4
	dull.db = AudioEffectFilter.FILTER_12DB
	_bus("Walls", dull)
	var room := AudioEffectReverb.new()
	room.room_size = 0.42
	room.damping = 0.55
	room.predelay_msec = 14.0
	room.predelay_feedback = 0.15
	room.hipass = 0.12
	room.wet = 0.30
	_bus("Rooms", room)
	# (a street full of guns is more than the last wire can carry: it gives way rather than breaks)
	if AudioServer.get_bus_effect_count(0) == 0:
		var most := AudioEffectHardLimiter.new()
		most.ceiling_db = -0.4
		AudioServer.add_bus_effect(0, most)
	for i in 14:
		_wide.append(_player3(420.0, -20.0))
	for i in 20:
		_near.append(_player3(75.0))
	for i in 8:
		var v := Voice.new()
		v.node = AudioStreamPlayer.new()
		add_child(v.node)
		_own.append(v)
	mill.arms = self
	mill.game = game
	add_child(mill)


func _exit_tree() -> void:
	BloomArt.enough()


static func _bus(n: String, e: AudioEffect) -> void:
	if AudioServer.get_bus_index(n) >= 0:
		return
	AudioServer.add_bus()
	var i := AudioServer.bus_count - 1
	AudioServer.set_bus_name(i, n)
	AudioServer.set_bus_send(i, "World")
	AudioServer.add_bus_effect(i, e)
	AudioServer.set_bus_volume_db(i, -2.5)


## Heard as far as this. What is quiet loses its edge, by so many decibels at most, whether it is quiet because it is far off or
## because it is small: so not too many, for what is small.
func _player3(far: float, dull := -7.0) -> Voice:
	var v := Voice.new()
	var p := AudioStreamPlayer3D.new()
	p.max_distance = far
	p.attenuation_model = AudioStreamPlayer3D.ATTENUATION_INVERSE_SQUARE_DISTANCE
	p.doppler_tracking = AudioStreamPlayer3D.DOPPLER_TRACKING_DISABLED
	p.attenuation_filter_cutoff_hz = 3200.0
	p.attenuation_filter_db = dull
	p.process_physics_priority = 10000  # (`Sounds.TURN`)
	v.node = p
	add_child(p)
	return v


# ------------------------------------------------------------- having them ready

func _order(names: PackedStringArray) -> void:
	var v := PackedStringArray()
	for n in names:
		if not _made.has(n) and not _owed.has(n):
			_owed[n] = true
			v.append(n)
	if v.size() > 0:
		BloomArt.prepare(v)


## What is finished is put away, a little at a time.
func _fetch(most: int) -> void:
	if _owed.is_empty():
		return
	var v: Array = BloomArt.prepared(most)
	for i in range(0, v.size(), 3):
		if not _made.has(v[i]):
			_made[v[i]] = []
		_made[v[i]].append(v[i + 2])
		if _made[v[i]].size() >= (1 if v[i].begins_with("arm.on.") else 3):
			_owed.erase(v[i])
			# (and there may be something more like the rest now)
			_instead.clear()


## One take of it, never the same twice running. If there is none yet it is sent for, and whatever is most like it will do.
func _take(n: String) -> AudioStream:
	if not _made.has(n):
		if not _instead.has(n):
			_order([n])
			_instead[n] = _like(n)
		n = _instead[n]
		if n == "":
			return null
	var v: Array = _made[n]
	var k: int = randi() % v.size() if v.size() < 2 or not _last.has(n) else (int(_last[n]) + 1 + randi() % (v.size() - 1)) % v.size()
	_last[n] = k
	return v[k]


## The same for whoever only wants it if it is there.
func ready_made(n: String) -> AudioStream:
	return _take(n) if _made.has(n) else null


func _like(n: String) -> String:
	# (nothing in the works is like anything else in it: a bell is not to stand in for a finger)
	if n.begins_with("arm.mill.") or n.begins_with("arm.on.mill."):
		return ""
	var q := n.split(".")
	for k in range(q.size() - 1, 1, -1):
		var head := ".".join(q.slice(0, k))
		if _made.has(head):
			return head
		for m in _made:
			if m.begins_with(head + "."):
				return m
	return ""


## How a weapon is heard, from what is known of it (`brief` in `arms.rs`).
func _says(w: Dictionary) -> Dictionary:
	if not w.has("class"):
		return {}
	var quiet: bool = float(w.get("noise", 1.0)) < 0.7 * float(w.get("base", 1.0))
	var k := "%d %d %d %s" % [w["class"], w["maker"], w["how"], quiet]
	if not _said.has(k):
		_said[k] = BloomArt.report(w["class"], w["maker"], w["how"], quiet)
		_order(_said[k].get("kit", PackedStringArray()))
	return _said[k]


func _process(dt: float) -> void:
	_t += dt
	if not _begun and (game.making or game.playing):
		_begun = true
		_order(BloomArt.commotion(int(game.newborn.get("culture", 0))))
		_order(PackedStringArray(["swish", "slash", "thud", "flesh", "wood", "stone", "metal", "glass", "steam"]))
	_fetch(3 if game.playing else 30)
	_stun = move_toward(_stun, 0.0, dt * 0.45)
	if not game.playing:
		_cried.clear()
		_called.clear()
	elif game.player:
		_idle_hands()
		var ring: float = maxf(float(game.hud.me.get("ring", 0.0)), (_stun - 0.7) * 1.4)
		if ring > 0.02:
			hum(0, "ears", ear(), minf(ring, 1.0))
	for i in range(_late.size() - 1, -1, -1):
		if _late[i][0] <= _t:
			var q: Array = _late.pop_at(i)
			_give(_wide, q[1], q[2], q[3], q[4], q[5], q[6], q[7], q[8])
	for i in range(_hurt.size() - 1, -1, -1):
		if _cry(_hurt[i]) or _t - _hurt[i]["t"] > 0.25:
			_hurt.remove_at(i)
	_going_on(dt)


# ------------------------------------------------------------- players

func ear() -> Vector3:
	var cam := get_viewport().get_camera_3d()
	return cam.global_position if cam else Vector3.ZERO


## A player for something: a free one; or the oldest of whoever has `most` of them already; or the faintest of all, if this is louder.
func _voice(pool: Array[Voice], whose: String, most: int, loud: float) -> Voice:
	var free: Voice = null
	var mine: Voice = null
	var faint: Voice = null
	var least := loud
	var n := 0
	for v in pool:
		if not v.node.playing:
			free = v
			continue
		if v.whose == whose:
			n += 1
			if mine == null or v.since < mine.since:
				mine = v
		var l := v.loud * exp((v.since - _t) * 2.5)
		if l < least:
			least = l
			faint = v
	if n >= most:
		return mine
	return free if free else faint


## Have it heard from somewhere. `reach` is how far from it one may be without its being any quieter; beyond that, what is loud goes
## on for as long as sound does in the open, and what is small is lost among everything else.
func _give(pool: Array[Voice], n: String, at_: Vector3, loud: float, reach: float, pitch: float, whose: String, most: int, bus: String) -> Voice:
	var carries := reach >= 8.0 and pool == _wide
	var here := loud * minf(1.0, pow(reach / maxf(ear().distance_to(at_), 0.01), 1.0 if carries else 2.0))
	if here < 0.003:
		return null
	var v := _voice(pool, whose, most, here)
	var s := _take(n) if v else null
	if s == null:
		return null
	var p: AudioStreamPlayer3D = v.node
	p.stream = s
	p.global_position = at_
	p.unit_size = reach
	p.attenuation_model = AudioStreamPlayer3D.ATTENUATION_INVERSE_DISTANCE if carries else AudioStreamPlayer3D.ATTENUATION_INVERSE_SQUARE_DISTANCE
	# (what comes from somewhere is a third quieter in both ears than what comes from nowhere)
	p.volume_db = linear_to_db(clampf(loud * 1.4, 0.01, 2.0))
	# (and however near one comes, it is no louder than it is)
	p.max_db = p.volume_db
	p.pitch_scale = clampf(pitch, 0.3, 3.0)
	p.bus = bus
	p.play()
	_busy(v, whose, here)
	return v


## The same in one's own hands.
func _mine(n: String, loud: float, pitch: float, whose: String, most: int, bus := "World") -> Voice:
	var v := _voice(_own, whose, most, loud)
	var s := _take(n) if v else null
	if s == null:
		return null
	var p: AudioStreamPlayer = v.node
	p.stream = s
	# (while nobody mixes, for this one may be playing yet: `Door` in `sounds.gd`)
	AudioServer.lock()
	p.volume_db = linear_to_db(clampf(loud, 0.01, 1.4))
	p.bus = _room() if bus == "World" and _open < 0.3 else bus
	AudioServer.unlock()
	p.pitch_scale = clampf(pitch, 0.3, 3.0)
	p.play()
	_busy(v, whose, loud)
	return v


func _busy(v: Voice, whose: String, loud: float) -> void:
	v.whose = whose
	v.since = _t
	v.loud = loud


static func _what(n: String) -> String:
	return n.get_slice(".", 2 if n.begins_with("arm.iron.") else 1)


## Has whatever this is been told better already?
func told(n: String, p: Vector3) -> bool:
	return not _told.is_empty() and (n in BLOWS or n.begins_with("arm.iron.") and (_what(n) in SKINS or n == "arm.iron.skate")) and _heard(p)


## Is that something to be said here? Whatever is called `arm.` or `cry.` is; and what has been told better a moment ago is
## not said again. (`Sounds` asks before it says anything. `flat`: it has no place, and is only heard.)
func takes(n: String, p: Vector3, loud := 1.0, pitch := 1.0, flat := false) -> bool:
	if not flat and told(n, p):
		return true
	if n.begins_with("arm.mill."):
		mill.once(n, p, loud, pitch)
		return true
	if n.begins_with("arm.") or n.begins_with("cry."):
		at(n, p, loud, pitch)
		return true
	if n == "swish" and not flat:
		swung(p)
	return false


## Anything by its name: what the simulation asks for by itself comes this way.
func at(n: String, p: Vector3, loud := 1.0, pitch := 1.0) -> void:
	var d := ear().distance_to(p)
	if n == "arm.dry" and d < 0.8 and _flat_in_hand():
		n = "arm.dead"
	elif n == "arm.heave":
		swung(p)
	var k := _what(n)
	if d < 0.8:
		_mine(n, loud * 0.8, pitch * randf_range(0.96, 1.05), k, 3)
	else:
		_give(_near, n, p, loud, REACH.get(k, 3.5), pitch * randf_range(0.95, 1.06), k, 5, _bus_for(p, d))


## Something is swung in one's own hand. The end of a whip has a word to add to that, a moment later and some way off.
func swung(p: Vector3) -> void:
	if not game.playing or not game.player or ear().distance_to(p) >= 0.8:
		return
	_swung = _t
	if _says(game.player._trig.get("weapon", {})).get("blow", "") == "arm.lash":
		var cam := get_viewport().get_camera_3d()
		_late.append([_t + 0.44, "arm.whip", cam.global_position - cam.global_basis.z * 3.0, 0.9, REACH["whip"], randf_range(0.95, 1.06), "whip", 2, _room() if _open < 0.3 else "World"])


## Is what is in one's own hand something that hums, and has it run out?
func _flat_in_hand() -> bool:
	var w: Dictionary = game.player._trig.get("weapon", {}) if game.playing and game.player else {}
	return w.get("how", -1) == SHOCK and not w.get("flies", true)


func _bus_for(p: Vector3, d: float) -> String:
	return "Walls" if d > 2.5 and _walled(p, d) else (_room() if _open < 0.3 else "World")


## Which sort of room it is that one has round one: a room, or the works.
func _room() -> String:
	return "Hall" if mill.inside() else "Rooms"


func _walled(p: Vector3, d: float) -> bool:
	if d > 70.0 or not game.playing or game.world == null:
		return false
	var from := ear()
	return game.world.clear_to(from, (p - from) / d, d) < d - 1.1


# ------------------------------------------------------------- going off

## Whoever is shooting over there. Nobody says who they are, but they do not go far between two shots.
func _whose(p: Vector3, w: Dictionary) -> Dictionary:
	_hands = _hands.filter(func(h): return _t - h["t"] < 2.5)
	for h in _hands:
		if h["class"] == w.get("class", -1) and h["maker"] == w.get("maker", -1) and h["at"].distance_to(p) < 2.6:
			h["at"] = p
			return h
	var h := {"key": "%d" % randi(), "class": w.get("class", -1), "maker": w.get("maker", -1), "at": p, "t": -9.0, "asked": -9.0, "walled": false}
	_hands.append(h)
	return h


## A weapon goes off. What has been held back until it had gathered itself (`charge`, 0 to 1) is lower for it, and louder.
func shot(w: Dictionary, at_: Vector3, own: bool, charge := 0.0) -> void:
	var r := _says(w)
	if not r.has("near"):
		return
	var noise: float = w.get("noise", 60.0)
	var with := int(w.get("load", 0))
	var more := clampf(charge, 0.0, 1.0) if r["held"] == "gather" else 0.0
	var pitch: float = r["pitch"] * randf_range(0.97, 1.03) * (1.0 - 0.14 * more)
	if own:
		var loud := clampf(0.42 + noise / 170.0 + 0.2 * more, 0.42, 1.1)
		if r["on"] != "":
			# so fast that it is one sound, for as long as the finger is down
			if not _keep("me", r["on"], at_, loud, 0.30, 6.0):
				_mine(r["near"], loud * 0.8, pitch, "me", 1)
		else:
			_mine(r["near"], loud, pitch, "me", r["most"])
			if with > 0:
				_mine("arm.with.%d" % with, loud * 0.55, randf_range(0.95, 1.06), "with", 2)
		if noise > 45.0:
			_stun = minf(1.0, _stun + (noise - 40.0) / 210.0)
		return
	var from := ear()
	var d := from.distance_to(at_)
	if d > noise * 5.0:
		return
	var h := _whose(at_, w)
	var quick: bool = _t - h["t"] < 0.22
	h["t"] = _t
	if _t - h["asked"] > 0.4:
		h["asked"] = _t
		h["walled"] = d > 2.5 and _walled(at_, d)
	var bus := "Walls" if h["walled"] else (_room() if _open < 0.3 and d < 15.0 else "World")
	var reach := clampf(noise * 0.25, 1.4, 30.0)
	if r["on"] != "":
		if not _keep(h["key"], r["on"], at_, 1.0, 0.34, reach):
			_give(_wide, r["near"], at_, 0.8, reach, pitch, h["key"], 1, bus)
		return
	# the edge of it is lost on the way, and the houses have their say
	var far := smoothstep(26.0, 80.0, d) if r["far"] != "" else 0.0
	if quick:
		far = roundf(far)
	if far < 0.97:
		_soon(d, [r["near"], at_, cos(far * PI * 0.5) * (1.0 + 0.25 * more), reach, pitch, h["key"], r["most"], bus])
	if far > 0.03:
		_soon(d, [r["far"], at_, sin(far * PI * 0.5), reach * 1.25, pitch, h["key"] + "far", r["most"], bus])
	if with > 0 and d < 25.0:
		_soon(d, ["arm.with.%d" % with, at_, 0.5, reach * 0.6, randf_range(0.95, 1.06), h["key"] + "with", 1, bus])


## It comes when it comes: a street away one sees it first.
func _soon(d: float, q: Array) -> void:
	if d > 9.0:
		_late.append([_t + d / SOUND] + q)
	else:
		_give(_wide, q[0], q[1], q[2], q[3], q[4], q[5], q[6], q[7])


## Something goes off where it has landed.
func burst(how: int, at_: Vector3, size := 2.5) -> void:
	if _still(BLAST, at_, true):
		return
	var d := ear().distance_to(at_)
	var reach := clampf(14.0 + size * 5.0, 14.0, 40.0)
	var pitch := clampf(1.18 - size * 0.06, 0.8, 1.15) * randf_range(0.96, 1.04)
	var bus := "Walls" if d > 2.5 and _walled(at_, d) else "World"
	var far := smoothstep(45.0, 130.0, d)
	if far < 0.97:
		_soon(d, ["arm.burst" if how == BLAST else "arm.burst.%d" % how, at_, cos(far * PI * 0.5), reach, pitch, "burst", 3, bus])
	if far > 0.03:
		_soon(d, ["arm.far.3", at_, sin(far * PI * 0.5), reach * 1.2, pitch, "burst far", 2, bus])
	if d < 14.0:
		_stun = minf(1.0, _stun + (1.0 - d / 14.0) * (0.7 if bus == "Walls" else 1.3))


## A bullet, a blade or whatever it is meets a wall: what it is made of, how hard. (What goes off does not need a wall for that, and
## its force is how many metres across it is.)
func hit(how: int, block: int, at_: Vector3, force := 0.5) -> void:
	if how == BLAST:
		burst(how, at_, force)
		return
	var d := ear().distance_to(at_)
	if d > 60.0 or block <= 0 or _still(how, at_, true):
		return
	var on := String(BloomArt.stuff(block))
	var loud := clampf(0.45 + force * 0.5, 0.35, 1.1)
	var n := ""
	var most := 3
	match how:
		GUN, HEAVY, SHOT:
			var heavy := on in ["flesh", "wood", "stone", "metal"] and how == HEAVY
			n = "arm.hit.%s.1" % on if heavy else ("arm.hit.%s.0" % on if on in ["flesh", "wood", "stone", "metal"] else "arm.hit." + on)
			most = 2 if how == SHOT else 4
			loud *= 0.7 if how == SHOT else 1.0
			if on in ["stone", "metal"] and randf() < (0.10 if how == SHOT else 0.34):
				_give(_near, "arm.skip", at_, loud * 0.8, REACH["skip"], randf_range(0.82, 1.2), "skip", 2, "World")
		BOW:
			n = "arm.stuck." + {"plaster": "stone", "glass": "stone", "leaves": "soil", "cloth": "soil"}.get(on, on)
		EDGE, POINT, WHIP:
			n = {"stone": "arm.clash", "metal": "arm.clash", "glass": "arm.hit.glass", "wood": "arm.stuck.wood"}.get(on, "arm.hit." + on)
		SHOCK:
			n = "arm.spit"
		FIRE:
			n = "arm.catch" if on in ["wood", "leaves", "cloth"] and force > 0.6 else "arm.burn"
			loud *= 0.45
			most = 1
		COLD:
			n = "arm.freeze"
			most = 2
		ACID:
			n = "arm.fizz"
			most = 2
		PLASMA, BEAM:
			n = "arm.sear"
			most = 2
		SONIC, FORCE:
			n = "arm.shove"
			most = 2
		TOXIN:
			n = "arm.sting"
		_:
			n = "arm.hit.%s.1" % on if on in ["flesh", "wood", "stone", "metal"] else "arm.hit." + on
	_give(_near, n, at_, loud, REACH.get(_what(n), 5.0), randf_range(0.92, 1.09), "hit %s" % _what(n), most, _bus_for(at_, d))


## And what it does to somebody. `w` is the weapon, if one knows; if one does not, and has just swung one's own, it will have been that.
func flesh(how: int, at_: Vector3, force := 0.5, w := {}) -> void:
	if w.is_empty() and _t - _swung < 1.2 and game.player and ear().distance_to(at_) < 4.5:
		var own: Dictionary = game.player._trig.get("weapon", {})
		if own.get("how", -1) == how or how == BLUNT and own.get("flies", false):
			w = own
	var again := _heard(at_)
	_told.append([at_, _t])
	if again or _still(how, at_, false):
		# (a load of shot is one blow, and not eight)
		return
	var with: String = _says(w).get("blow", "")
	var n := "arm.hit.flesh.0"
	var loud := clampf(0.75 + force * 0.5, 0.65, 1.3)
	match how:
		SHOCK: n = "arm.touch"
		EDGE: n = with if with.begins_with("arm.cut.") else ("arm.cut.0" if force < 0.3 else "arm.cut.1")
		POINT: n = "arm.cut.3"
		HEAVY: n = "arm.hit.flesh.1"
		SHOT: n = "arm.hit.flesh.2"
		BOW: n = "arm.stuck.flesh"
		CLUB: n = with if with.begins_with("arm.club.") else ["arm.club.0", "arm.club.2", "arm.club.3"].pick_random()
		BLUNT: n = with if with == "arm.club.3" else "arm.club.0"
		CRUSH: n = "arm.crunch" if force > 0.3 else "arm.club.1"
		WHIP: n = "arm.lash"
		FIRE: n = "arm.burn"
		COLD: n = "arm.freeze"
		ACID: n = "arm.fizz"
		PLASMA, BEAM: n = "arm.sear"
		SONIC: n = "arm.hum"
		FORCE, BLAST: n = "arm.shove"
		TOXIN: n = "arm.sting"
	if how == BLUNT:
		loud *= 0.7
	var d := ear().distance_to(at_)
	if d < 0.9:
		_mine(n, loud * 0.8, randf_range(0.94, 1.07), "flesh", 3)
	else:
		_give(_near, n, at_, loud, REACH.get(_what(n), 5.0), randf_range(0.93, 1.08), "flesh", 5, _bus_for(at_, d))


## The same for whoever was put together. What they are cased in is heard (`skin`), and whether it has given; over it whatever it was
## that did it, as far as that has anything to say for itself. Nothing in this sounds of flesh.
func iron(how: int, skin: int, at_: Vector3, force := 0.5, gives := false) -> void:
	var again := _heard(at_)
	_told.append([at_, _t])
	if again or _still(how, at_, false):
		return
	var d := ear().distance_to(at_)
	var loud := clampf(0.75 + force * 0.5, 0.65, 1.3)
	var with := ""
	if _t - _swung < 1.2 and game.player and d < 4.5:
		with = _says(game.player._trig.get("weapon", {})).get("blow", "")
	var own := ""
	var knock := true
	match how:
		SHOCK, FIRE, COLD, ACID, SONIC, TOXIN:
			# (what has no weight to it makes itself heard only by what comes of it)
			own = {SHOCK: "arm.touch", FIRE: "arm.burn", COLD: "arm.freeze", ACID: "arm.fizz", SONIC: "arm.hum", TOXIN: "arm.sting"}[how]
			knock = gives
		PLASMA, BEAM: own = "arm.sear"
		FORCE, BLAST: own = "arm.shove"
		GUN, SHOT, BOW: own = "arm.hit.metal.0" if skin >= 2 else ""
		HEAVY: own = "arm.hit.metal.1"
		CLUB, BLUNT: own = with if with.begins_with("arm.club.") else ""
		CRUSH: own = "arm.club.1"
		WHIP: own = "arm.whip"
	var n := "arm.iron.%s.%d" % [SKINS[skin], 1 if gives else 0]
	if skin == 3 and how in [EDGE, POINT, WHIP] and not gives:
		n = "arm.iron.skate"
	for q in ([[n, loud], [own, loud * 0.6]] if knock else [[own, loud]]):
		if q[0] == "":
			continue
		if d < 0.9:
			_mine(q[0], q[1] * 0.8, randf_range(0.94, 1.07), "iron", 4)
		else:
			_give(_near, q[0], at_, q[1], REACH.get(_what(q[0]), 5.0), randf_range(0.93, 1.08), "iron", 6, _bus_for(at_, d))


## Is one still hearing the last of it, here or close by?
func _still(how: int, p: Vector3, wall: bool) -> bool:
	if not LASTS.has(how):
		return false
	_sore = _sore.filter(func(q): return _t - q[2] < 0.5)
	if _sore.any(func(q): return q[0] == how and q[3] == wall and _t - q[2] < LASTS[how] and q[1].distance_to(p) < (3.5 if how == BLAST else 1.6)):
		return true
	_sore.append([how, p, _t, wall])
	return false


## Has this one been heard already?
func _heard(p: Vector3) -> bool:
	_told = _told.filter(func(q): return _t - q[1] < 0.10)
	return _told.any(func(q): return q[0].distance_to(p) < 0.9)


## Somebody's hands at work: the name of a cue (`Cue::sound`), and on what, if one knows.
func works(n: String, w: Dictionary, at_: Vector3) -> void:
	var pitch: float = _says(w).get("size", 1.0) * randf_range(0.96, 1.04)
	if n.begins_with("arm.case."):
		n = "arm.cases.%d" % (1 if w.get("how", GUN) == SHOT else 0)
		pitch = randf_range(0.94, 1.08)
	elif n.begins_with("arm.") and w.has("maker"):
		n = "%s.0.%d" % [n, w["maker"]]
	var d := ear().distance_to(at_)
	if not n.begins_with("arm."):
		ears.at(n, at_, 0.4)
	elif d < 0.9:
		_mine(n, 0.62, pitch, "works", 3)
	else:
		_give(_near, n, at_, 0.85, 2.4, pitch, "works%d" % (int(at_.x + at_.z) % 5), 2, _bus_for(at_, d))


## One goes past. Between two people shooting at each other one hears where it went, and not only where it came from.
func whizz(from: Vector3, to: Vector3, how := GUN) -> void:
	var here := ear()
	var d := to - from
	var l := d.length()
	if l < 4.0:
		return
	var k := (here - from).dot(d) / (l * l)
	if k * l < 4.0 or k >= 1.0:
		return
	var p := from + d * k
	var off := p.distance_to(here)
	if off > 3.4:
		return
	if off < 0.4:
		p = here + (p - here).normalized() * 0.4 if off > 0.01 else here + Vector3(0.4, 0, 0)
	var n := "arm.whizz.%d" % {GUN: 0, HEAVY: 0, SHOT: 1, BOW: 2}.get(how, 3)
	_give(_near, n, p, clampf(1.15 - off / 3.4, 0.15, 1.0), REACH["whizz"], randf_range(0.9, 1.12), "whizz", 3, "World")


## Something small comes down: `case` (or `brass`), `hull` (`paper`), `mag`, `cell`, or 0 to 3; a `bomb` that has not gone off yet; and on what
## block, if one knows.
func fall(kind, at_: Vector3, on := -1) -> void:
	var k: int = kind if kind is int else {"paper": 1, "hull": 1, "mag": 2, "bomb": 2, "cell": 3}.get(String(kind), 0)
	if kind is String and kind == "bomb":
		_give(_near, "arm.case.2", at_, 1.0, 5.0, randf_range(0.70, 0.80), "case", 5, "World")
		return
	var floor_ := 0
	if on > 0:
		match String(BloomArt.stuff(on)):
			"wood": floor_ = 1
			"soil", "cloth", "leaves", "flesh": floor_ = 2
			"metal": floor_ = 3
			"water":
				_give(_near, "arm.hit.water", at_, 0.12, 1.5, 1.7, "case", 4, "World")
				return
	var n := "arm.case.%d.%d" % [k, floor_] if floor_ == 2 and k < 2 or k == 0 and floor_ > 0 else "arm.case.%d" % k
	_give(_near, n, at_, 0.7 if k < 2 else 0.8, REACH["case"], randf_range(0.90, 1.12), "case", 5, _room() if _open < 0.3 else "World")


# ------------------------------------------------------------- what goes on

## Something goes on for as long as this is called, every frame; it stops by itself. Who it belongs to, what (`HUMS`), where, and
## how much of it there is, 0 to 1.
func hum(id: int, kind: String, at_: Vector3, level: float) -> void:
	_called[id] = _t
	kind = ALSO.get(kind, kind)
	if kind in STREAMS and _streaming(at_):
		return
	if id == 1 and kind in ["gather", "charge"] and game.playing and game.player:
		# (what is held back in one's own hand is known better here: it might be a bow)
		kind = _says(game.player._trig.get("weapon", {})).get("held", kind)
		if kind == "" or kind == "draw" and level > 0.99:
			return
	_hum(id, kind, at_, level)


## Is there something coming out of somebody's weapon just here already? Then it goes on for a moment longer.
func _streaming(p: Vector3) -> bool:
	for k in _on:
		var q: Dictionary = _on[k]
		if q["shot"] and q["at"].distance_to(p) < 3.0:
			q["till"] = maxf(q["till"], _t + 0.12)
			q["at"] = p
			return true
	return false


func _hum(id: int, kind: String, at_: Vector3, level: float) -> void:
	for h in HUMS.get(kind, HUMS["hum"]):
		var k := pow(clampf(level, 0.0, 1.0), h[5])
		_keep("%d" % id, "arm.on." + h[0], at_, lerpf(h[1], h[2], k), 0.17, h[6], lerpf(h[3], h[4], k), kind)


## What is in one's own hands is heard though nobody should ask for it, and so is whatever crackles in somebody else's, and whoever
## is alight.
func _idle_hands() -> void:
	var me: Node = game.player
	# (and by the way: the rest of what it has to say is wanted soon)
	var r := _says(me._trig.get("weapon", {}))
	var hold: Dictionary = me.hold
	if r.size() > 0 and hold.get("arm", false) and _t - _called.get(1, -9.0) > 0.3:
		var k: float = maxf(hold.get("charge", 0.0), me._trig.get("spin", 0.0))
		var full := int(hold.get("load", 0)) > 0
		if r["held"] != "" and k > 0.04 and full:
			# (a bow that is drawn as far as it goes has no more to say)
			if r["held"] != "draw" or k < 0.99:
				_hum(1, r["held"], me.muzzle(), k)
		elif r["rest"] != "" and (full or not r["rest"] in ["hum", "pilot"]):
			_hum(1, r["rest"], me.muzzle(), 1.0)
		if float(hold.get("heat", 0.0)) > 0.5:
			_hum(1, "steam", me.muzzle(), (float(hold["heat"]) - 0.5) * 2.0)
	_look_t -= 1
	if _look_t <= 0:
		_look_t = 3
		_crackling = game.world.sparks()
		var v = game.world.smouldering()
		if v != null:
			_smouldering = v
	for q in _crackling:
		if q.size() > 3 and int(q[3]) != 1 and _t - _called.get(int(q[3]), -9.0) > 0.3:
			_hum(int(q[3]), "charge", (q[0] + q[1]) * 0.5, q[2])
	for q in _smouldering:
		if q[2] > 0.12:
			_hum(q[0], "burn", q[1], q[2])
		if q[3] > 0.12:
			_hum(q[0], "acid", q[1], q[3])


## Keep a loop going for a moment longer. True if it was going already.
func _keep(whose: String, n: String, at_: Vector3, loud: float, for_: float, reach: float, pitch := 1.0, kind := "") -> bool:
	var k := "%s %s %s" % [whose, kind, n]
	var was := _on.has(k)
	if not was:
		var d := ear().distance_to(at_)
		if loud < 0.01 or _on.size() >= 26 or reach > 0.0 and loud * pow(reach / maxf(d, reach), 2.0) < 0.006:
			return false
		var s := _take(n)
		if s == null:
			return false
		var p: Node
		if reach > 0.0:
			p = _player3(90.0).node
			p.unit_size = reach
			p.volume_db = -60.0
			p.max_db = -60.0
			p.global_position = at_
		else:
			p = AudioStreamPlayer.new()
			add_child(p)
			p.volume_db = -60.0
		p.bus = "World"
		p.stream = s
		p.pitch_scale = pitch
		p.play(randf() * s.get_length() * 0.9)
		_on[k] = {"node": p, "now": 0.0, "shot": kind == ""}
	var q: Dictionary = _on[k]
	q["at"] = at_
	q["loud"] = loud
	q["pitch"] = pitch
	q["till"] = _t + for_
	return was


func _going_on(dt: float) -> void:
	# (while a window has stopped the world nothing in it goes on)
	var still: bool = game.playing and game.busy() and game.screen.stops
	for k in _on.keys():
		var q: Dictionary = _on[k]
		var p: Node = q["node"]
		var want: float = q["loud"] if _t <= q["till"] and not still else 0.0
		q["now"] = lerpf(q["now"], want, 1.0 - exp(-dt * (26.0 if want > q["now"] else 13.0)))
		if want <= 0.0 and q["now"] < 0.004:
			p.queue_free()
			_on.erase(k)
			continue
		var db := linear_to_db(maxf(q["now"], 0.001))
		if absf(p.volume_db - db) > 0.0005:
			AudioServer.lock()
			p.volume_db = db
			AudioServer.unlock()
		if p is AudioStreamPlayer3D:
			p.max_db = p.volume_db
			p.global_position = p.global_position.lerp(q["at"], 1.0 - exp(-dt * 25.0))
		p.pitch_scale = clampf(lerpf(p.pitch_scale, q["pitch"], 1.0 - exp(-dt * 16.0)), 0.2, 4.0)


# ------------------------------------------------------------- people

## It was somebody. They say so as soon as the world has a moment to tell what sort of throat they have.
func cry(who: int, how: int, force: float, at_: Vector3) -> void:
	if _hurt.any(func(q): return q["who"] == who) or _t < _cried.get(who, 0.0):
		return
	_hurt.append({"who": who, "how": how, "force": force, "at": at_, "t": _t})
	ears.hush(who, 0.3)
	if game.hud:
		game.hud.broken_off(who)


func _cry(q: Dictionary) -> bool:
	if not game.playing or game.world == null:
		return true
	var who: int = q["who"]
	if _t < _cried.get(who, 0.0):
		return true
	var a: Dictionary = game.world.throat(who)
	if a.is_empty():
		return false
	var force: float = q["force"]
	var n := "hit"
	if a["last"] and a["grown"]:
		n = "last"
	elif not a["awake"]:
		return true
	else:
		match q["how"]:
			SHOCK: n = "shock"
			FIRE, PLASMA, BEAM, ACID: n = "burn"
			COLD: n = "cold"
			WHIP: n = "lash"
			TOXIN, SONIC: n = "choke"
			BLUNT, CLUB, CRUSH, FORCE, BLAST: n = "gut" if force > 0.3 or randf() < 0.3 else "hit"
			EDGE, POINT: n = "cut" if force > 0.18 else "hit"
			_: n = "cut" if force > 0.55 and randf() < 0.4 else ("gut" if randf() < 0.15 else "hit")
	var high: float = a["high"]
	var box := int(a.get("iron", -1))
	if box >= 0:
		return _grille(q, box, high, a["last"])
	# a man's, a woman's, a child's: whichever is nearest is turned up or down to fit
	var z := 0 if high < 0.86 else 1
	if not a["grown"]:
		# they are startled, and that is all one hears of it
		n = "start"
		z = 2
	var pitch := clampf(high / [0.66, 1.12, 1.42][z], 0.74, 1.30) * randf_range(0.97, 1.03)
	var loud := clampf(0.55 + force * 0.55, 0.5, 1.1) if a["grown"] else 0.5
	_cried_out(q, "cry.%s.%d" % [n, z], loud, pitch, a["last"])
	return true


## And the same out of a box with a loudspeaker in it: by the class of whoever it was. There is no throat in there, and none is ever
## asked for.
func _grille(q: Dictionary, box: int, high: float, last: bool) -> bool:
	var force: float = q["force"]
	var n := "hit"
	if last:
		n = "last"
	else:
		match q["how"]:
			SHOCK: n = "shock"
			FIRE, PLASMA, BEAM, ACID: n = "burn"
			COLD: n = "cold"
			EDGE, POINT, WHIP: n = "cut" if force > 0.18 else "hit"
			TOXIN: n = "start"
			_: n = "cut" if force > 0.6 and randf() < 0.4 else "hit"
	_cried_out(q, "cry.iron.%d.%s" % [box, n], clampf(0.6 + force * 0.55, 0.55, 1.15), clampf(high / BOXES[box], 0.86, 1.16) * randf_range(0.98, 1.02), last)
	return true


func _cried_out(q: Dictionary, n: String, loud: float, pitch: float, last: bool) -> void:
	var who: int = q["who"]
	var v: Voice
	if who == 1:
		v = _mine(n, loud * 0.6, pitch, "cry", 1, "Voices")
	else:
		var h: Vector3 = game.world.head_of(who)
		var p: Vector3 = h if h != Vector3.ZERO else q["at"]
		var d := ear().distance_to(p)
		v = _give(_near, n, p, loud, 6.5, pitch, "cry %d" % who, 1, "Walls" if d > 2.5 and _walled(p, d) else "Voices")
	if v and v.node.stream:
		var lasts: float = v.node.stream.get_length() / pitch * 0.72
		_cried[who] = _t + (60.0 if last else lasts)
		# (whatever they were about to say has to wait)
		ears.hush(who, lasts)


## How little one hears just now of anything that is not loud, 0 to 1.
func deaf() -> float:
	return _stun


## And how much is left of wind and rain and voices for a while after a shot: of everything but one's own heart.
func dulls(n: String) -> float:
	return 1.0 - 0.8 * _stun if n != "heart" else 1.0


## The air round one's ears: how open the sky is.
func air(open: float) -> void:
	_open = open
