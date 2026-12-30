extends Node3D
## What one hears of the works, and of whatever else a head has been built into: everything that is called `arm.mill.` or `arm.on.mill.`.
## How each of them is made, and how loud, is in `sound/arms/mill.rs`.
##
## Sixteen things may happen at once and fourteen go on, and no more of either; and of one sort only so many. The nearest and the loudest win. Nobody hears more
## than that at once, and a hall in which one hears everything is only a noise.
##
## Whoever knows what the machines are about says so, every frame, or ten times a second (`told` in `bloom_godot/src/mill_ear.rs`):
##   `hear(cues, hums, soon)`  cues: [name, at, loud, pitch], each of them once.
##                       hums: [key, name, at, loud, pitch], all there are just now. A key stays the same for as long as the thing goes on. What is not
##                       said again has been switched off, and runs down in its own time; and so does everything, if nobody says anything any more.
##                       soon: names of what is coming in the next few seconds, so that it can be made.
##   `place(where)`      where the ear is: `mill` of what `air` says (`bloom_godot/src/ask.rs`): `in` 0 outside .. 1 in the halls, `at` the top of the shaft, `far`
##                       metres to it, `deep` how far down one is, `run` how much of the works is running, `hour`; `clock`, if the works has one of its own, and
##                       `hooter`, how many seconds ago that went, if it is near enough for anybody to know.
##   `wanted(names)`     these are going to be asked for: have them made.
##   `once(name, at, loud, pitch)`  one by itself.

const ONCE := 16
const ON := 14
## Players that are only there to finish what they were saying when somebody louder came.
const SPARE := 6
## metres a second
const SOUND := 340.0
## So many megabytes of what has been made are kept. What nobody has wanted for the longest time goes first; it takes a tenth of a second to make it again.
const KEEP := 40.0

## How far from it one hears a thing as loud as it is, metres: what lies at the edge of what one can hear at all; what is small; what is not here, 4; and what the house
## hears. All that has more than seven carries as far as sound carries, and what has less is lost among everything else.
const REACH := {
	"petal": 1.4, "brush": 1.4, "pen": 1.4, "weep": 1.4, "feel": 1.4, "leaf": 1.6, "carbon": 1.6, "unstick": 1.6, "filament": 1.8, "solder": 1.8, "whisper": 1.8, "rustle": 1.8, "hush": 2.0, "roller": 1.8, "needles": 1.8,
	"paper": 1.8, "lampgas": 1.6, "lamp": 1.8, "wire": 2.4, "stir": 1.8, "breath": 3.0, "gut": 2.2, "clockwork": 1.8, "ticker": 2.0, "drip": 2.2, "simmer": 2.2, "gasring": 2.2, "vein": 2.4, "reels": 2.4, "wheel": 2.6, "wires": 3.5,
	"tap": 2.6, "tick": 1.8, "relay": 2.0, "button": 2.0, "finger": 2.0, "knuckle": 2.4, "felt": 2.4, "comb": 2.0, "snip": 2.6, "snick": 2.2, "key": 3.0, "lens": 2.2, "root": 2.4, "thread": 2.2, "coin": 2.6, "coins": 3.0, "note": 3.0,
	"ticket": 2.6, "tag": 2.6, "strip": 2.2, "slot": 2.2, "type": 2.4, "home": 2.6, "print": 2.8, "chalk": 2.4, "port": 2.4, "draw": 2.4, "plug": 2.8, "unplug": 2.8, "eye": 2.4, "scan": 3.0, "needle": 2.4, "bead": 2.6, "knot": 2.2,
	"pot": 2.6, "reed": 2.8, "plate": 2.8, "pane": 2.6, "bar": 3.0, "ring": 4.0, "drum": 3.4, "drawer": 3.4, "punch": 3.0, "servo": 3.2, "lullaby": 3.5, "last": 3.0, "copy_wake": 4.0, "murmur": 3.5, "song": 4.0,
	"clip": 9.0, "latch": 6.0, "unlatch": 5.0, "gate": 9.0, "hook_home": 8.0, "strain": 6.0, "tear": 10.0, "groan": 12.0, "give": 10.0, "taut": 9.0, "whip": 7.5, "press": 8.0, "press_home": 15.0, "stroke": 12.0, "ram": 7.0, "bite": 11.0,
	"bitebig": 17.0, "crack": 13.0, "crunch": 9.0, "jaw": 9.0, "shred_catch": 12.0, "take": 9.0, "chew": 11.0, "stall": 12.0, "reverse": 11.0, "hammer": 15.0, "blow": 24.0, "dry": 20.0, "anvil": 13.0, "roll": 10.0, "fold": 8.0, "stamp": 6.0,
	"saw_start": 7.0, "saw_stop": 6.0, "vent": 8.0, "gush": 6.0, "sink": 8.0, "dinner": 15.0, "swallow": 9.0, "jet": 7.0, "quench": 12.0, "strike": 9.0, "roar": 12.0, "arc_start": 7.0, "fuse": 10.0, "breaker_off": 12.0, "breaker_on": 12.0,
	"magnet_on": 14.0, "magnet_off": 17.0, "stop": 18.0, "start": 18.0, "hooter": 34.0, "bell": 15.0, "bell_line": 11.0, "threebells": 15.0, "trial": 8.0, "door_steel": 15.0, "door": 11.0, "in": 10.0, "switch_rail": 10.0, "carrier_stop": 9.0,
	"hoist": 8.0, "ladle_tip": 13.0, "pour_start": 12.0, "slag": 8.0, "bail": 10.0, "dropload": 14.0, "petals": 13.0, "ringout": 12.0, "ram4": 8.0, "cube_out": 9.0, "cube_drop": 12.0, "stack": 9.0, "chute": 8.0, "tumble": 10.0,
	"stripfall": 7.5, "clang": 17.0, "let": 13.0, "lift": 7.5, "bars": 9.0, "beat": 12.0, "lean": 8.0, "tube": 7.0, "zing": 6.0, "run": 6.0, "turn": 8.0,
	"far": 26.0, "still": 6.0,
	"monday": 36.0, "tuesday": 36.0, "teeth": 14.0, "tock": 9.0, "gulp": 9.0,
	"burst": 7.5, "clank": 8.0, 
	"tin": 5.0, "alarm": 8.0, "crackle": 3.0, "label": 2.0, "switch": 3.0, "bell_one": 5.0, "crumble": 6.0, "cut": 5.0,
	"glass": 2.0, "hose": 8.0, "squelch": 3.0, "neck": 3.0, "cord": 3.0, "slide": 5.0, "lung": 3.0, "hums": 2.5,
	"desk_bell": 9.0, "glove": 2.4, "prise": 2.8, "lining": 3.0, "chatter": 6.5, "peck": 3.0, "glint": 1.8, "knives": 4.5, "caught": 8.0, "perch": 3.5, "hoard": 4.0, "watches": 1.6,
	"heart": 15.0, "furnace": 13.0, "pour": 11.0, "jaws": 15.0, "shredder": 13.0, "shake": 10.0, "crane": 12.0, "bridge": 13.0, "water": 9.0, "wash": 7.5, "grind": 8.0, "saw": 7.0, "weld": 7.0, "pump": 6.0, "fan": 7.5, "belt": 5.0,
	"rail": 5.0, "chainrun": 6.0, "magnet": 11.0, "flywheel": 9.0, "growl": 9.0, "shafts": 9.0, "capstan": 7.0, "winch": 6.0, "steamwait": 8.0, "choir": 16.0, "organ": 8.0,
}
## How many of one sort one hears at once; what is not here, 3.
const MOST := {"tap": 4, "clamp": 4, "bolt": 3, "vent": 3, "servo": 3, "steam": 2, "belt": 2, "rail": 2, "hum": 2, "furnace": 2, "blow": 2, "hooter": 1, "stop": 1, "start": 1, "heart": 1, "choir": 1, "far": 3, "gut": 2, "lullaby": 2, "clip": 2, "bell": 2, "water": 1, "wash": 2, "groan": 2, "roar": 2, "pour": 2}
## How long one waits for the next of these, seconds, if it is not a good deal nearer.
const GAP := {"breath": 0.9, "vein": 0.7, "tap": 0.05, "clamp": 0.05}
## What has weight, and how many seconds it goes on turning when nobody drives it any more. What is not here has none: it stops.
const RUNS := {"saw": 1.3, "bite": 0.35, "grind": 0.9, "drill": 0.35, "key": 0.10, "fan": 3.2, "shredder": 1.8, "shafts": 2.0, "jaws": 2.2, "flywheel": 5.0, "winder": 0.8, "reels": 1.0, "wheel": 1.6, "pump": 0.7, "crane": 0.6, "bridge": 0.9, "hoistmotor": 0.4,
	"capstan": 0.5, "belt": 0.8, "rollers": 0.6, "chainrun": 0.7, "shake": 1.1, "ringgear": 0.4, "ring": 0.6, "screws": 0.4, "carrier": 0.6, "servo": 0.10, "ram": 0.25, "growl": 0.8, "drums": 0.3, "ticker": 0.2, "clockwork": 0.5, "roll": 1.4, "lift": 0.5, "neck": 0.15, "screw": 0.15, "brush": 0.5}
## What the house says to itself while one is in it: which, how loud up here and at the bottom.
const BEDS := {"arm.on.mill.choir": [0.55, 1.0], "arm.on.mill.heart": [0.34, 0.55], "arm.on.mill.hum": [0.32, 0.18]}
## What one hears of it from further down, or from the street, now and then; the oftener it stands here, the oftener.
const FAR := ["fall", "chain", "groan", "door", "vent", "saw", "fall", "door", "chain"]
## The heart beats so many seconds apart; and what keeps time with it is let in on the beat, and not anywhere.
const BEAT := 1.1
const IN_TIME := ["heart", "jaws", "rail", "bridge", "steamwait", "flywheel", "cams", "pendulum"]


## Something that is being heard.
class Voice:
	var node: AudioStreamPlayer3D
	var sort := ""
	var name := ""
	var key := 0
	var at := Vector3.ZERO
	var since := -9.0
	## when somebody last said that it goes on
	var said := -9.0
	var reach := 4.0
	## how loud it is meant to be, and how loud it is; how high; how much of its speed it has
	var loud := 0.0
	var now := 0.0
	var pitch := 1.0
	var high := 1.0
	var turn := 1.0
	## is there a wall before it? and as one hears it
	var wall := 0.0
	var walled := 0.0
	var asked := 0.0
	var goes := false
	var leaving := false


var arms: Node3D  # has them made, and keeps them (`arms_noise.gd`)
var game: Node
var _once: Array[Voice] = []
var _on: Array[Voice] = []
## the band of the works: while it plays, whatever is struck rings in its chord (`works_band.gd`)
var band: Node3D
var _late := []  # still on its way
var _used := {}  # a name: when it was last wanted
var _tidy := 20.0
var _beds := {}
var _where := {}
var _in := 0.0  # how far one is inside
var _t := 0.0
var _heard := -9.0  # when somebody last said what goes on
var _still := 0.0  # for so long everything holds its breath
var _breath := 1.0
var _knock := 0.0
var _next := 6.0
var _hour := -1.0
var _hooted := -1.0
var _heart := -9.0  # when the great heart last beat before one
var _sorts := {}
var _walls := {}
var _looks := 0


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	# a hall of stone and iron, sixty metres high, with a hole in the middle. What is near has a little of it; of what is far off one hears hardly anything else
	_hall("Hall", 0.80, 0.42, 34.0, 0.22, 0.17, 1.0)
	_hall("Deep", 0.96, 0.30, 71.0, 0.34, 0.40, 0.62)
	for i in ONCE + SPARE:
		_once.append(_player())
	for i in ON + SPARE:
		_on.append(_player())


func _hall(n: String, size: float, damp: float, late: float, back: float, wet: float, dry: float) -> void:
	if AudioServer.get_bus_index(n) >= 0:
		return
	AudioServer.add_bus()
	var i := AudioServer.bus_count - 1
	AudioServer.set_bus_name(i, n)
	AudioServer.set_bus_send(i, "World")
	# two walls, before the hall has made up its mind
	var walls := AudioEffectDelay.new()
	walls.dry = 1.0
	walls.tap1_active = true
	walls.tap1_delay_ms = 43.0 + late * 0.4
	walls.tap1_level_db = -17.0
	walls.tap1_pan = -0.5
	walls.tap2_active = true
	walls.tap2_delay_ms = 89.0 + late * 0.6
	walls.tap2_level_db = -20.0
	walls.tap2_pan = 0.6
	walls.feedback_active = false
	AudioServer.add_bus_effect(i, walls)
	var hall := AudioEffectReverb.new()
	hall.room_size = size
	hall.damping = damp
	hall.spread = 1.0
	hall.predelay_msec = late
	hall.predelay_feedback = back
	# (what is low is heard once: it would stand in there like water)
	hall.hipass = 0.16
	hall.wet = wet
	hall.dry = dry
	AudioServer.add_bus_effect(i, hall)
	# whoever speaks is heard: as long as they do, the machines draw back a step
	var step := AudioEffectCompressor.new()
	step.threshold = -34.0
	step.ratio = 3.0
	step.attack_us = 12000.0
	step.release_ms = 320.0
	step.sidechain = "Voices"
	AudioServer.add_bus_effect(i, step)


func _player() -> Voice:
	var v := Voice.new()
	var p := AudioStreamPlayer3D.new()
	p.attenuation_model = AudioStreamPlayer3D.ATTENUATION_INVERSE_DISTANCE
	p.doppler_tracking = AudioStreamPlayer3D.DOPPLER_TRACKING_DISABLED
	p.panning_strength = 0.8
	p.process_physics_priority = 10000  # (`Sounds.TURN`)
	p.volume_db = -80.0
	p.max_db = -80.0
	v.node = p
	add_child(p)
	return v


# ------------------------------------------------------------- what one is told

func wanted(names: PackedStringArray) -> void:
	for n in names:
		_used[n] = _t
	arms._order(names)


## Any of its takes; nothing, if it has not been made yet (then it is sent for).
func _take(n: String) -> AudioStream:
	_used[n] = _t
	return arms._take(n)


## What nobody has wanted for a while is forgotten, if there is too much of it.
func _tidies() -> void:
	for k in _walls.keys():
		if _t - _walls[k][1] > 5.0:
			_walls.erase(k)
	var all := []
	var mb := 0.0
	for n: String in arms._made:
		if n.begins_with("arm.mill.") or n.begins_with("arm.on.mill."):
			var m := 0.0
			for s: AudioStreamWAV in arms._made[n]:
				m += s.get_length() * s.mix_rate * 2e-6
			mb += m
			all.append([_used.get(n, 0.0), n, m])
	if mb < KEEP:
		return
	all.sort_custom(func(a: Array, b: Array) -> bool: return a[0] < b[0])
	for q: Array in all:
		if mb < KEEP * 0.8 or _t - q[0] < 60.0:
			break
		# (whoever is still playing it keeps it until it is over)
		arms._made.erase(q[1])
		arms._instead.erase(q[1])
		mb -= q[2]


## Where the ear is. Asked every frame; in the street it is this that knocks.
func place(where: Dictionary) -> void:
	_where = where


func hear(cues: Array, hums: Array, soon := PackedStringArray()) -> void:
	if soon.size() > 0:
		wanted(soon)
	for c: Array in cues:
		once(c[0], c[1], c[2], c[3])
	# (who is the nearest does not change sixty times a second)
	if _t - _heard < 0.045:
		return
	_heard = _t
	var ear := _ear()
	# the loudest first, as one hears them from here; whoever is being heard already has a little credit, or two of a kind would take turns
	var by := {}
	for v in _on:
		if v.goes and not v.leaving:
			by[v.key] = v
	# (and a wall counts for whoever is not being heard as well: or of two behind it the one would be let in for having been thought to be before it, and be sent out again for the other, twenty times a second)
	_looks = 5
	var all := []
	var said := {}
	for h: Array in hums:
		said[h[0]] = true
		var had: Voice = by.get(h[0])
		var d := ear.distance_to(h[2])
		var here := float(h[3]) * _fall(d, REACH.get(sort_of(h[1]), 4.0))
		if here > 0.004:
			here *= 1.0 - 0.5 * _wall(h[0], h[2], d)
			all.append([here * (1.0 if had == null else 1.35 if _t - had.since > 0.7 else 3.0), h])
	all.sort_custom(func(a: Array, b: Array) -> bool: return a[0] > b[0])
	var many := {}
	var chosen := {}
	for q: Array in all:
		if chosen.size() >= ON:
			break
		var h: Array = q[1]
		var sort := sort_of(h[1])
		var there: Array = many.get(sort, [])
		# (two of the same, in the same place, are one)
		if there.size() >= int(MOST.get(sort, 3)) or there.any(func(p: Vector3) -> bool: return p.distance_to(h[2]) < 1.0):
			continue
		there.append(h[2])
		many[sort] = there
		chosen[h[0]] = h
	for v in _on:
		if said.has(v.key):
			v.said = _t
		if v.goes and not v.leaving and not chosen.has(v.key):
			# (nothing stops because it has not been spoken of for once)
			if not said.has(v.key) and _t - v.said < 0.25:
				continue
			# what one thing leaves off another may take up: a blade that has been running up is running now
			var heir = null
			for k in chosen:
				if not by.has(k) and chosen[k][1] == v.name and v.at.distance_to(chosen[k][2]) < 2.5:
					heir = k
					break
			if heir == null:
				v.leaving = true
			else:
				v.key = heir
				by[heir] = v
	for k in chosen:
		var h: Array = chosen[k]
		var v: Voice = by.get(k)
		if v == null:
			v = _begins(h)
			if v == null:
				continue
		v.at = h[2]
		v.loud = h[3]
		v.pitch = h[4]


## Something happens. From the other side of the hall it takes its time to get here.
func once(n: String, p: Vector3, loud := 1.0, pitch := 1.0) -> void:
	if n == "arm.mill.still":
		_still = 4.5 * pitch
	var d := _ear().distance_to(p)
	if d > 12.0 and _late.size() < 60:
		_late.append([_t + d / SOUND, n, p, loud, pitch])
	else:
		_now(n, p, loud, pitch)


## Is one in there?
func inside() -> bool:
	return _in > 0.5


## Everything holds its breath, for so many seconds.
func hold(secs: float) -> void:
	_still = secs


## Is there a wall before something that goes on, 0 or 1? One looks for a few of them at a time, and remembers for half a second what one has seen; and thinks so of whoever nobody has looked for yet.
func _wall(key: int, p: Vector3, d: float) -> float:
	var w: Array = _walls.get(key, [])
	if w.is_empty() or _t - w[1] > 0.5:
		if _looks > 0:
			_looks -= 1
			w = [1.0 if _behind(p, d) else 0.0, _t]
			_walls[key] = w
		elif w.is_empty():
			return 1.0
	return w[0]


# ------------------------------------------------------------- who is heard

func sort_of(n: String) -> String:
	var s = _sorts.get(n)
	if s == null:
		s = "far" if n.begins_with("arm.mill.far.") else n.get_slice(".", n.get_slice_count(".") - 1)
		_sorts[n] = s
	return s


## What is left of it so far away.
static func _fall(d: float, reach: float) -> float:
	var k := reach / maxf(d, reach)
	return k if reach > 7.0 else k * k


func _ear() -> Vector3:
	var cam := get_viewport().get_camera_3d()
	return cam.global_position if cam else Vector3.ZERO


func _bus(d: float) -> String:
	if _in > 0.5:
		return "Hall" if d < 11.0 else "Deep"
	return "Rooms" if arms and arms._open < 0.3 else "World"


func _behind(p: Vector3, d: float) -> bool:
	if d < 2.5 or d > 160.0 or game == null or not game.playing or game.world == null:
		return false
	var from := _ear()
	return game.world.clear_to(from, (p - from) / d, d) < d - 1.1


func _now(n: String, p: Vector3, loud: float, pitch: float) -> void:
	var sort := sort_of(n)
	var reach: float = REACH.get(sort, 4.0)
	var d := _ear().distance_to(p)
	var here := loud * _fall(d, reach)
	if here < 0.005:
		return
	# (what is made to be heard from far off has been through all the walls there are)
	var walled := sort != "far" and _behind(p, d)
	if walled:
		here *= 0.5
	if sort == "heart" and here > 0.1:
		_heart = _t
	# a player that is free; and if there are enough of its sort, or enough of everything, somebody has to give way
	var free: Voice = null
	var mine: Voice = null
	var last: Voice = null
	var faint: Voice = null
	var least := here
	var n_mine := 0
	var n_all := 0
	for v in _once:
		if not v.goes:
			free = v
			continue
		if v.leaving:
			continue
		n_all += 1
		if v.sort == sort:
			n_mine += 1
			if mine == null or v.since < mine.since:
				mine = v
			if last == null or v.since > last.since:
				last = v
		var l := v.loud * exp((v.since - _t) * 2.2)
		if l < least:
			least = l
			faint = v
	# (where forty of them sit in one room one hears one after the other breathe, each to the end, and not all of them cut one another short)
	if last and _t - last.since < float(GAP.get(sort, 0.0)) and here < last.loud * 1.6:
		return
	var out: Voice = null
	if n_mine >= int(MOST.get(sort, 3)):
		out = mine
		# (of two that come together one is enough)
		if _t - mine.since < 0.09 and mine.loud >= here:
			return
	elif n_all >= ONCE:
		out = faint
		if out == null:
			return
	if free == null:
		return
	var s: AudioStream = _take(n)
	if s == null:
		return
	if out:
		out.leaving = true
	var v := free
	v.sort = sort
	v.name = n
	v.since = _t
	v.goes = true
	v.leaving = false
	v.loud = here
	v.now = 1.0
	v.reach = reach
	v.wall = 1.0 if walled else 0.0
	v.walled = v.wall
	v.node.stream = s
	v.node.global_position = p
	# (everything here is exact; but not quite the same exact thing twice)
	var high := pitch * randf_range(0.985, 1.015)
	v.node.pitch_scale = clampf(band.tuned(s, high) if band else high, 0.25, 4.0)
	v.node.bus = _bus(d)
	v.high = loud
	_tell(v, loud)
	v.node.play()


func _begins(h: Array) -> Voice:
	var v: Voice = null
	for q in _on:
		if not q.goes:
			v = q
			break
	if v == null:
		return null
	var s: AudioStream = _take(h[1])
	if s == null:
		return null
	var sort := sort_of(h[1])
	v.key = h[0]
	v.name = h[1]
	v.sort = sort
	v.reach = REACH.get(sort, 4.0)
	v.goes = true
	v.leaving = false
	v.since = _t
	v.at = h[2]
	v.said = _t
	v.now = 0.0
	v.high = h[4]
	# (what has weight has to get going)
	v.turn = 0.55 if RUNS.get(sort, 0.0) >= 0.3 else 1.0
	v.asked = 0.0
	var d := _ear().distance_to(v.at)
	v.wall = 1.0 if _behind(v.at, d) else 0.0
	v.walled = v.wall
	v.node.stream = s
	v.node.global_position = v.at
	v.node.bus = _bus(d)
	v.node.pitch_scale = clampf(v.high * v.turn, 0.1, 4.0)
	_tell(v, 0.0)
	v.node.play(_when(sort, s.get_length()))
	return v


## Where in it one comes in: anywhere; but what keeps time comes in in time.
func _when(sort: String, long: float) -> float:
	return fmod(float(_where.get("clock", _t)), long) if sort in IN_TIME else randf() * long * 0.95


## So loud at its source, and as much of it as comes through whatever is between.
func _tell(v: Voice, loud: float) -> void:
	var p := v.node
	p.unit_size = v.reach if v.reach > 7.0 else v.reach
	p.attenuation_model = AudioStreamPlayer3D.ATTENUATION_INVERSE_DISTANCE if v.reach > 7.0 else AudioStreamPlayer3D.ATTENUATION_INVERSE_SQUARE_DISTANCE
	p.max_distance = 420.0 if v.sort == "far" else (190.0 if v.reach > 7.0 else 70.0)
	# (what comes from somewhere is a third quieter in both ears than what comes from nowhere)
	p.volume_db = linear_to_db(clampf(loud * 1.4 * (1.0 - 0.5 * v.walled), 0.0001, 2.0))
	p.max_db = p.volume_db
	p.attenuation_filter_cutoff_hz = lerpf(4200.0, 560.0, v.walled)
	p.attenuation_filter_db = lerpf(-9.0, -42.0, v.walled)


# ------------------------------------------------------------- from one moment to the next

func _process(dt: float) -> void:
	_t += dt
	_tidy -= dt
	if _tidy <= 0.0:
		_tidy = 20.0
		_tidies()
	var stands: bool = game != null and game.playing and game.busy() and game.screen.stops
	_in = move_toward(_in, float(_where.get("in", 0.0)) if game == null or game.playing else 0.0, dt * 1.2)
	_still = maxf(_still - dt, 0.0)
	_breath = move_toward(_breath, 0.30 if _still > 0.0 or stands else 1.0, dt * (2.4 if _still > 0.0 or stands else 0.5))
	for i in range(_late.size() - 1, -1, -1):
		if _late[i][0] <= _t:
			var q: Array = _late.pop_at(i)
			_now(q[1], q[2], q[3], q[4])
	for v in _once:
		if not v.goes:
			continue
		if v.leaving:
			# nobody is cut off in the middle of a word
			v.now -= dt / 0.06
			_tell(v, v.high * maxf(v.now, 0.0))
			if v.now <= 0.0:
				v.node.stop()
				v.goes = false
		elif not v.node.playing:
			v.goes = false
	var ear := _ear()
	var gone := _t - _heard > 0.4
	for v in _on:
		if not v.goes:
			continue
		var runs: float = RUNS.get(v.sort, 0.0)
		if v.leaving or gone:
			v.leaving = true
			v.turn -= dt / maxf(runs, 0.22)
			if v.turn <= 0.02:
				v.node.stop()
				v.goes = false
				continue
			# down in pitch, if it is something that turns; and fainter in any case
			v.node.pitch_scale = clampf(v.high * (lerpf(0.22, 1.0, v.turn) if runs > 0.0 else 1.0), 0.05, 4.0)
			_tell(v, v.now * pow(v.turn, 0.8) * _breath)
			continue
		v.turn = minf(v.turn + dt / maxf(runs * 0.6, 0.02), 1.0)
		v.now = lerpf(v.now, v.loud, 1.0 - exp(-dt * (22.0 if v.loud > v.now else 11.0)))
		v.high = lerpf(v.high, v.pitch, 1.0 - exp(-dt * 16.0))
		v.asked -= dt
		if v.asked <= 0.0:
			v.asked = randf_range(0.22, 0.30)
			var d := ear.distance_to(v.at)
			v.wall = 1.0 if _behind(v.at, d) else 0.0
			# (from one hall into the next: only when it is well past the door)
			if v.node.bus == "Hall" and d > 13.0 or v.node.bus == "Deep" and d < 9.0 or (v.node.bus in ["Hall", "Deep"]) != (_in > 0.5):
				v.node.bus = _bus(d)
		v.walled = move_toward(v.walled, v.wall, dt * 3.5)
		v.node.global_position = v.node.global_position.lerp(v.at, 1.0 - exp(-dt * 20.0))
		v.node.pitch_scale = clampf(v.high * lerpf(0.4, 1.0, v.turn), 0.05, 4.0)
		_tell(v, v.now * v.turn * _breath)
	_house(dt)


## The place by itself: what never stops while one is in it; what one hears of it now and then from further down; and in the street, two corners away, a knock. Every fourth beat of
## the heart, to the hair; and every seventh time it does not come.
func _house(dt: float) -> void:
	var run: float = _where.get("run", 1.0)
	var deep := clampf(float(_where.get("deep", 0.0)) / 45.0, 0.0, 1.0)
	# (whoever stands before the heart itself does not hear another one behind it)
	var near := _t - _heart < 2.6
	for n: String in BEDS:
		var want: float = lerpf(BEDS[n][0], BEDS[n][1], deep) * _in * _breath * (run if n != "arm.on.mill.choir" else 1.0)
		# (and where a band plays it has the heart, the hum and whoever sings itself: `works_band.gd`)
		if near and n.ends_with("heart") or _where.get("band", false):
			want = 0.0
		var p: AudioStreamPlayer = _beds.get(n)
		if p == null:
			if want < 0.01:
				continue
			var s: AudioStream = _take(n)
			if s == null:
				continue
			p = AudioStreamPlayer.new()
			p.stream = s
			p.bus = "Hall"
			p.volume_db = -60.0
			add_child(p)
			p.play(_when(sort_of(n), s.get_length()))
			_beds[n] = p
		var now := move_toward(db_to_linear(p.volume_db), want, dt * (0.5 if want > 0.0 else 0.8))
		if now < 0.002 and want < 0.002:
			p.queue_free()
			_beds.erase(n)
			continue
		# (the engine is told what has changed, and while nobody mixes: `Door` in `sounds.gd` says why)
		if absf(p.volume_db - linear_to_db(maxf(now, 0.0005))) > 0.0005:
			AudioServer.lock()
			p.volume_db = linear_to_db(maxf(now, 0.0005))
			AudioServer.unlock()
	if not _where.has("at") or run < 0.05 or game != null and not game.playing:
		return
	var top: Vector3 = _where["at"]
	var far: float = _where.get("far", 999.0)
	if far > 190.0:
		return
	_knock += dt
	if _in < 0.5 and _knock >= BEAT * 4.0:
		_knock = fmod(_knock, BEAT * 4.0)
		if randi() % 7 > 0:
			once("arm.mill.far.thud", top + Vector3(0, -12, 0), 0.8 * run)
	_next -= dt
	if _next <= 0.0:
		_next = randf_range(5.0, 15.0) if _in > 0.5 else randf_range(11.0, 32.0)
		var n: String = FAR[randi() % FAR.size()]
		var off := Vector3(randf_range(-9, 9), 0, randf_range(-9, 9))
		if _in > 0.5:
			# from below, mostly; for whoever is at the bottom, from above
			off.y = randf_range(-34.0, -12.0) if deep < 0.75 else randf_range(10.0, 34.0)
			once("arm.mill.far." + n, Vector3(top.x, _ear().y, top.z) + off, randf_range(0.35, 0.8), randf_range(0.9, 1.08))
		else:
			once("arm.mill.far." + n, top + off, randf_range(0.5, 0.9), randf_range(0.9, 1.08))
	# (the shifts change three times a day, and everybody in the town knows when; and now and then somebody at the desk asks for it out of turn)
	var hour: float = _where.get("hour", -1.0)
	var ago: float = _where.get("hooter", -1.0)
	var goes := _hooted >= 0.0 and ago >= 0.0 and ago < minf(_hooted, 3.0)
	if ago < 0.0 and _hour >= 0.0 and hour >= 0.0:
		for h in [6.0, 14.0, 22.0]:
			goes = goes or (_hour < h and hour >= h and hour - _hour < 1.0)
	if goes:
		once("arm.mill.hooter" if _in > 0.5 else "arm.mill.far.hooter", top + Vector3(0, 4, 0), 0.9)
	_hour = hour
	_hooted = ago


## How it stands: for whoever looks after it (`drill_mill` and the studio).
func count() -> Array:
	var a := 0
	var b := 0
	for v in _once:
		a += 1 if v.goes and not v.leaving else 0
	for v in _on:
		b += 1 if v.goes and not v.leaving else 0
	return [a, b]
