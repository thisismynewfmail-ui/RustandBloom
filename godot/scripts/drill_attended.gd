extends RefCounted
## The part of the self-test (`drill.gd`) that goes about the towns and puts a hand to everything that runs on a head, as one does it in the game: with the crosshair, the keys, and the window in
## which one speaks to people. `drill=attended`: a town of each people that builds such things, all eleven sorts of them, with somebody in it and with nobody; everything there is to be asked of
## each; walked away from in the middle, switched off in the middle, torn out of it. `drill=attended_far`: what has found its way to the towns of everybody else. `drill=attended_by`: somebody
## else goes up to them. `drill=attended_day hours=17`: a day in a town, from place to place, and nobody is told to do anything: how often each of them has been about what, and for whom.
## `drill=attended_cost`: what a street of them costs. `drill=attended_album out=/somewhere`: in a window, two pictures of each of them, in the middle of something.
## `culture=2` only the one people, `make=till,lamp` only those.
##   bin/room timeout 1500 godot --headless --path godot --fixed-fps 20 -- play drill=attended seed=5 culture=2 patience=900 view=3
## Time goes on by hand in all of it, a frame as long as the engine says that it is (`--fixed-fps 10` is quicker): so it can be said how long a thing takes, whatever else the machine it runs on has to do.

const KINDS := {
	"rack": "head rack", "frame": "waking frame", "terminal": "attended terminal", "lamp": "attended light", "post": "question post", "signal": "attended signal", "bell": "glass bell on a stand",
	"till": "attended till", "niche": "answering box", "fortune": "fortune box", "heap": "heap of heads",
}
## What each of the keys has it do, when somebody is in it: the word on the strip, and what may come of it.
const KEYS := {
	"rack": [["Look inside", ["look"]]], "frame": [["Look through it", ["study"]]], "terminal": [["Look through it", ["sum", "way", "staff"]], ["Have a page of it", ["print", "none"]]],
	"lamp": [["Switch", ["pull"]]], "post": [["Read", ["map"]], ["Ask the way", ["way", "twice", "lost"]]], "signal": [["Switch", ["pull"]]], "bell": [["Look closely", ["look", "close"]], ["Tap on the glass", ["tap"]]],
	"till": [["Weigh", ["naught", "price", "refuse"]]], "niche": [["Ring", ["answer", "nobody", "refuse", "lie", "friend", "night"]]], "fortune": [["Play", ["tell", "ninth", "broke", "stuck"]]], "heap": [["Look closely", ["look"]]],
}
## And what nobody has to ask for, because it comes about by itself: here it is asked for all the same, so that all of it has been seen.
const REST := {
	"rack": ["sold", "read", "price"], "frame": ["wake"], "terminal": ["none"], "lamp": ["lit", "dawn", "warn", "thief"], "post": ["lost", "twice"], "signal": ["stop", "go", "hold", "hit"], "bell": ["witness"],
	"till": ["sale", "short", "refuse", "thief"], "niche": ["nobody", "refuse", "lie", "friend", "night"], "fortune": ["ninth", "broke", "stuck", "small"], "heap": ["thrown", "settle"],
}

## What takes each of them a good while: that is walked away from, and broken off, in the middle.
const MIDDLE := {"rack": "read", "frame": "test", "terminal": "sum", "lamp": "after", "post": "map", "signal": "hold", "bell": "close", "till": "sale", "niche": "answer", "fortune": "tell", "heap": "look"}

var d: Node  # `drill.gd`
var game: Node
var seen := {}  # make -> what it has been seen to do
var beat := 0.05  # so much time to a frame


func _init(drill: Node) -> void:
	d = drill
	game = drill.game


func parts() -> Array[Callable]:
	beat = clampf(snappedf(d.get_process_delta_time(), 0.05), 0.05, 0.1)
	return [_attended, _attended_far, _attended_by, _attended_day, _attended_cost, _attended_album]


# ------------------------------------------------------------- getting about

## So many seconds go by; or fewer, if that is enough.
func _go(secs: float, enough := Callable()) -> float:
	var t := 0.0
	# (whenever a window is shut, the world is let go on by itself)
	game.world.live(false, 1.0)
	while t < secs - 0.001:
		game.world.live_on(beat)
		await game.get_tree().process_frame
		t += beat
		if enough.is_valid() and enough.call():
			break
	return t


## The one that stands on that piece of furniture, as it is just now. Nothing, if none is near.
func _one(prop: int) -> Dictionary:
	for o: Dictionary in game.world.heads_ready()["each"]:
		if o["prop"] == prop:
			return o
	return {}


## That very one does that now, and not whichever happens to be nearest. How long it will take; nought, if it is not to be had.
func _tries(q: Dictionary, what: String, by: int) -> float:
	return game.world.head_tries("%s#%d" % [what, q["prop"]], by)


## Before it, a step and a half off, with everything round it there.
func _before(q: Dictionary, off := 1.0) -> bool:
	var w: BloomWorld = game.world
	var to: Vector3 = q["stand"] + q["look"] * (off - 1.0) * 1.5
	w.player_at(w.settle(to + Vector3(0, 0.3, 0)))
	var there: bool = await d._until(func(): return w.player_ready() and _one(q["prop"]).get("ready", false), 60.0)
	# (the ground has been unpacked meanwhile: now it can be said where one can stand)
	w.player_at(w.settle(to + Vector3(0, 0.3, 0)))
	await _go(0.4)
	return there


## The crosshair on the furniture, and not on whoever is in it.
func _on_the_foot(q: Dictionary, name: String) -> bool:
	var o := _one(q["prop"])
	if o.is_empty():
		return false
	var p: Player = game.player
	for side: float in [0.0, 0.12, -0.12, 0.25, -0.25]:
		for y: float in [0.2, 0.45, 0.7, 0.95, 0.08, 1.3]:
			p.look_at_point(o["at"] + Vector3(0, y, 0) + q["look"].cross(Vector3.UP) * side)
			await d._wait(0.11)
			if p.aimed.get("kind", "") == "prop" and p.aimed.get("name", "") == name and p.aimed.get("dist", 9.0) < 3.4:
				return true
	return false


## And on whoever is in it.
func _on_the_face(id: int) -> bool:
	game.world.live(false, 1.0)
	for y: float in [0.0, 0.06, -0.06, 0.14, -0.12]:
		game.player.look_at_point(game.world.face_of(id) + Vector3(0, y, 0))
		await d._wait(0.12)
		if d._sees(id):
			return true
	return false


## The third thing to do with it wants Shift as well.
func _nth(n: int) -> void:
	if n == 2:
		_shift(true)
	await d._press("use" if n == 0 else "other")
	if n == 2:
		_shift(false)


func _shift(down: bool) -> void:
	var e := InputEventKey.new()
	e.physical_keycode = KEY_SHIFT
	e.keycode = KEY_SHIFT
	e.pressed = down
	Input.parse_input_event(e)


## What one has been told that is not simply the news of the town.
func _told() -> Array:
	return game.hud.notes.rows.filter(func(r): return r["kind"] == "word" and r["icon"] == "cog").map(func(r): return "%s×%d" % [r["text"], r["n"]])


func _coins() -> float:
	return game.world.person(1)["coins"]


## What it does now, from beginning to end: `what`, how long it says that takes (`long`) and how long it took, at which second it has done it (`serves`), and when somebody first said something or one
## was told something (`said`, `words`).
func _through(prop: int, id: int, most := 40.0) -> Dictionary:
	var out := {"what": "", "long": 0.0, "took": 0.0, "serves": -1.0, "said": -1.0, "words": "", "by": -1, "turn": -1, "from": 0.0, "then": ""}
	var words := func() -> Array: return game.hud._bubbles.filter(func(b): return b["who"] == id).map(func(b): return b["text"]) + _told()
	var had: Array = words.call()
	var t := 0.0
	# (what has only just been asked for is not to be seen before the next picture but one)
	await _go(beat)
	await game.get_tree().process_frame
	while t < most:
		var o := _one(prop)
		if o.get("what", "") != "" and (out["turn"] < 0 or o["turn"] == out["turn"]):
			if out["turn"] < 0:
				for k: String in ["what", "long", "serves", "by", "turn"]:
					out[k] = o[k]
				out["from"] = o["t"]
				t = 0.0
			out["took"] = maxf(out["took"], o["t"])
			if out["said"] < 0.0:
				for s: String in words.call():
					if not had.has(s):
						out["said"] = o["t"]
						out["words"] = s.get_slice("×", 0)
						break
		elif out["turn"] >= 0 or t > 1.5:
			# (and if something else has cut it short: what)
			out["then"] = o.get("what", "")
			break
		game.world.live_on(beat)
		await game.get_tree().process_frame
		t += beat
	return out


## Until it is about nothing any more.
func _still(prop: int, most := 45.0) -> bool:
	var calm := [0]
	await _go(most, func() -> bool:
		calm[0] = calm[0] + 1 if _one(prop).get("what", "") == "" else 0
		return calm[0] > 16)
	return calm[0] > 16


## Is that what was to come of it, for as long as it said?
func _as_it_says(make: String, r: Dictionary, ought: Array) -> bool:
	if not seen.has(make):
		seen[make] = {}
	if r["what"] != "":
		seen[make][r["what"]] = true
	if r["said"] >= 0.0 and r["said"] < r["serves"] - 0.12:
		# (they have habits, and may say something of their own in the middle of it: whoever reads this sees whether it was that)
		d._because("(%.1f s before it was done: \"%s\")" % [r["serves"] - r["said"], r["words"]])
	var ok: bool = (ought.is_empty() or r["what"] in ought) and r["what"] != "" and absf(r["took"] - r["long"]) < 0.30
	if not ok:
		d._because("%s: %s" % [make, r])
	return ok


# ------------------------------------------------------------- all of them, in a town

func _peoples() -> Array:
	return [int(game.args["culture"])] if game.args.has("culture") else [2, 3]


func _makes() -> Array:
	return Array(String(game.args["make"]).split(",")) if game.args.has("make") else KINDS.keys()


func _attended() -> void:
	var w: BloomWorld = game.world
	w.garden(false)
	w.god(true)
	for c: int in _peoples():
		w.live(false, 1.0)
		var all: Array = w.heads_about(c)
		var n := {}
		for q: Dictionary in all:
			n[q["make"]] = n.get(q["make"], [0, 0, 0])
			n[q["make"]][0] += int(q["place"] == 0)
			n[q["make"]][1] += int(q["who"] != 0)
			n[q["make"]][2] += int(q["on"])
		var lacks := KINDS.keys().filter(func(k): return not n.has(k))
		d._check("in %s there are all eleven sorts of them%s" % [all[0]["town"] if not all.is_empty() else "no town", "" if lacks.is_empty() else ", but not %s" % ", ".join(lacks)], lacks.is_empty())
		d._because("(how many there are, with somebody in them, and awake) %s" % n)
		for make: String in _makes():
			var v := all.filter(func(q): return q["make"] == make)
			if v.is_empty():
				continue
			# (one with somebody awake in it, if there is one; and one that one can stand before)
			v.sort_custom(func(a, b): return int(a["on"]) * 2 + int(a["place"] == 0) > int(b["on"]) * 2 + int(b["place"] == 0))
			var done := false
			for go in mini(v.size(), 4):
				done = await _try(make, v[go], go == mini(v.size(), 4) - 1)
				if done:
					break
			if not done:
				d._check("one can get to a %s" % KINDS[make], false)
	var said := []
	var short := []
	for make: String in seen:
		said.append("%s: %s" % [make, ", ".join(seen[make].keys())])
	d._because("done by them: %s" % "; ".join(said))
	for make: String in _makes():
		for o in _all_of(make):
			if not seen.get(make, {}).has(o):
				short.append("%s of the %s" % [o, make])
	d._check("there is nothing any of them can do that has not been done%s" % ("" if short.is_empty() else ": but %s" % ", ".join(short)), short.is_empty())
	w.live(true, 1.0)


## Everything it can do, by name.
func _all_of(make: String) -> Array:
	# (on to a heap somebody is thrown)
	var v: Array = (["out"] if make == "heap" else ["in", "out"]) + ["dark", "wake", "torn"] + REST[make]
	for k: Array in KEYS[make]:
		if k[1].size() == 1:
			v.append(k[1][0])
	return v


## Up to one of them, and everything there is to be done with it. False, if one could not get there.
func _try(make: String, q: Dictionary, last: bool) -> bool:
	var w: BloomWorld = game.world
	var name: String = KINDS[make]
	var prop: int = q["prop"]
	# (a lamp is to burn, and a shop is to be open)
	var hour := 22.5 if make == "lamp" else 11.0
	if absf(fposmod(d._hour() - hour + 12.0, 24.0) - 12.0) > 1.5:
		w.set_time(hour, 0.8)
	w.tweak(1, "coins", 60.0)
	if not await _before(q) or not await _on_the_foot(q, name):
		if last:
			d._because("a %s at %s, from %s: %s; looking at %s" % [name, q["at"], w.player_spot(), _one(prop), game.player.aimed.get("name", "nothing")])
		return false
	print("---- %s, %s" % [name, q["town"]])
	# (whoever was in it when the round began may have been fetched since: there is a works in the town)
	var id: int = _who_is_in(q)
	if id != 0 and w.droid(id).get("class", "") == "labor" and make == "heap":
		# (a loader's head is more than one can lift: somebody lighter comes to lie beside it)
		id = 0
	if id == 0 and not make in ["rack", "heap"]:
		# (in the first of its sort that one comes to in a town somebody is found by looking, if there is nobody in any other)
		await _go(14.0)
		id = _who_is_in(q)
		if id != 0:
			print("        %s has been in there for years" % w.droid(id).get("given", "somebody"))
	# ---- with nobody in it there is nothing to be had of it, and that can be seen
	if id != 0:
		await _where_it_ought_to_be(make, q, id)
		if make == "rack" and int(w.droid(id)["owner"]) == 0:
			await _bought(q, id)
		w.droid_tweak(id, "mine", 1)
	else:
		await _nobody(make, q)
		id = await _somebody(q)
		if id == 0:
			return false
	await _still(prop)
	if not w.droid(id).get("on", false):
		var up: String = w.droid_switch(id, true)
		var r0 := await _through(prop, id)
		d._check("switched on, it comes round (%s, %.1f s)" % [r0["what"], r0["took"]], up == "" and _as_it_says(make, r0, ["wake"]))
		await _go(3.0)
	await _by_key(make, q, id)
	await _by_word(make, q, id)
	await _in_the_middle(make, q, id)
	await _by_hand(make, q, id)
	# ---- and what comes about by itself, asked for all the same
	for o: String in REST[make]:
		await _before(q)
		await _still(prop)
		var long: float = _tries(q, o, 1)
		var r := await _through(prop, id)
		d._check("the %s: %s, %.1f s" % [make, o, r["took"]], long > 0.0 and _as_it_says(make, r, [o]))
	await _still(prop)
	return true


## Whoever is in it sits where it has a place for them, as high as that is, and the machine that has been grown on to it stands on its foot.
func _where_it_ought_to_be(make: String, q: Dictionary, id: int) -> void:
	await _still(q["prop"])
	var o := _one(q["prop"])
	var v: Array = o.get("who", []).filter(func(h): return h["id"] == id)
	if v.is_empty():
		d._check("whoever is in the %s is to be seen there" % make, false)
		return
	var off: float = v[0]["is"].distance_to(v[0]["ought"])
	var by_the_books: float = v[0]["ought"].distance_to(q["at"])
	var face: Vector3 = game.world.head_of(id)
	d._check("%s is in it, %.2f m up, where it has a place for them (%.2f m off, %.2f by the books), and is drawn there (%.2f m from the neck to the head)" % [game.world.droid(id).get("given", "somebody"), v[0]["is"].y - o["at"].y, off, by_the_books, face.distance_to(v[0]["is"])],
		off < 0.26 and by_the_books < 0.05 and face != Vector3.ZERO and face.distance_to(v[0]["is"]) < 0.75)


## Whoever hangs on a rack in a shop is paid for, in the window in which one speaks to them: what stands under their chin, and that once. They are punched, and then it lets go of them. (And back they go.)
func _bought(q: Dictionary, id: int) -> void:
	var w: BloomWorld = game.world
	w.tweak(1, "coins", 900.0)
	var ticket := 0.0
	for h: Dictionary in _one(q["prop"]).get("who", []):
		if h["id"] == id:
			ticket = h["tag"]
	var open: bool = await _on_the_face(id)
	await d._press("use")
	open = await d._until(d._shows.bind("meet"), 3.0) and open
	await d._wait(0.4)
	var at: int = game.screen.talk["choices"].find_custom(func(c): return c["ask"] == "Buy") if open else -1
	if not d._check("one can buy %s by speaking to them, for the %d that stand under their chin" % [w.droid(id)["given"], int(ticket)], at >= 0):
		game.shut_all()
		return
	game.screen._first = maxi(game.screen._chips().find_custom(func(c): return c["at"] == at), 0)
	await d._wait(0.1)
	var purse := _coins()
	await d._click("c%d" % at)
	await d._wait(0.3)
	game.shut_all()
	var r := await _through(q["prop"], id)
	var o := await _through(q["prop"], id)
	d._check("paid once (%.0f), punched (%s, %.1f s), and let go of (%s, %.1f s): %s" % [purse - _coins(), r["what"], r["took"], o["what"], o["took"], r["words"]],
		absf(purse - _coins() - ticket) < 0.6 and _as_it_says("rack", r, ["sold"]) and _as_it_says("rack", o, ["out"]) and w.droid(id)["berth"] == "held" and int(w.droid(id)["owner"]) == 1)
	w.tweak(1, "coins", 60.0)
	await _still(q["prop"])
	if w.droid(id)["berth"] == "held":
		await _puts_in(q, id)


## With nobody in it: what the first key does then, and that nothing else is to be had.
func _nobody(make: String, q: Dictionary) -> void:
	var w: BloomWorld = game.world
	await _still(q["prop"])
	if not await _on_the_foot(q, KINDS[make]):
		return
	# (besides what there is to be done with any piece of furniture, and in any shop)
	var verbs: PackedStringArray = game.player.aimed["verbs"]
	var own := Array(verbs).filter(func(v): return not v in ["Pick up", "See what there is"])
	if make in ["lamp", "signal"]:
		d._check("a %s with nobody in it has nothing to turn (%s)" % [make, ", ".join(verbs)], own.is_empty())
		return
	var at := Array(verbs).find_custom(func(v): return v.begins_with(KEYS[make][0][0]))
	d._check("with nobody in it there is one thing to do at the %s (%s)" % [make, ", ".join(verbs)], at >= 0 and own.size() == 1)
	var had := _coins()
	await _nth(maxi(at, 0))
	game.shut_all()
	var r := await _through(q["prop"], 0)
	d._check("and it says that there is nobody (%s, %.1f s): %s" % [r["what"], r["took"], r["words"]], _as_it_says(make, r, ["empty", "look", "study"]) and is_equal_approx(_coins(), had))
	await _still(q["prop"])


## A head of one's own, out of one's hands and into it.
func _somebody(q: Dictionary) -> int:
	var w: BloomWorld = game.world
	var id: int = w.droid_make({"class": "nandroid", "model": 0, "grade": 4, "mine": true, "lose": "torso"}, w.player_spot() + Vector3(0, 0.3, 0))
	await _go(1.0, func(): return w.head_of(id) != Vector3.ZERO)
	var no: String = w.droid_lift(id)
	if no != "":
		d._check("a head is picked up: %s" % no, false)
		return 0
	await _go(0.6)
	if await _puts_in(q, id):
		return id
	w.show_over(PackedInt64Array([id]))
	return 0


## Somebody awake is in it: whoever is there already, or somebody of one's own.
func _awake_in(q: Dictionary) -> int:
	var w: BloomWorld = game.world
	var id := _who_is_in(q)
	if id == 0:
		return await _somebody(q)
	if not w.droid(id).get("on", false):
		w.droid_tweak(id, "mine", 1)
		_heard(w.droid_switch(id, true))
		await _go(1.0)
		await _still(q["prop"], 15.0)
	return id


func _who_is_in(q: Dictionary) -> int:
	for h: Dictionary in _one(q["prop"]).get("who", []):
		if h["place"] == q["place"]:
			return h["id"]
	return 0


## With the right button, as anything is put anywhere.
func _puts_in(q: Dictionary, id: int) -> bool:
	var w: BloomWorld = game.world
	var make: String = q["make"]
	if not await _on_the_foot(q, KINDS[make]):
		d._check("one has the %s before one, with a head in one's hands" % make, false)
		return false
	d._check("the strip says what the right button does with a head (%s)" % game.player.aimed.get("hand", ""), game.player.aimed.get("hand", "") == "Put it in")
	await d._press("alt")
	var r := await _through(q["prop"], id)
	var there: bool = w.droid(id)["berth"] == "set"
	var ok: bool = d._check("%s goes in, and it closes round them (%s, %.1f s): %s" % [w.droid(id)["given"], r["what"], r["took"], r["words"]], there and _as_it_says(make, r, ["in", "thrown"]))
	await _still(q["prop"])
	return ok or there


## With the keys: what the strip under the crosshair says.
func _by_key(make: String, q: Dictionary, id: int) -> void:
	for i in KEYS[make].size():
		var k: Array = KEYS[make][i]
		await _still(q["prop"])
		if not await _on_the_foot(q, KINDS[make]):
			d._check("one has the %s before one" % make, false)
			return
		var verbs: PackedStringArray = game.player.aimed["verbs"]
		var at := Array(verbs).find_custom(func(v): return v.begins_with(k[0]))
		if not d._check("the strip has \"%s\" for the %s (%s)" % [k[0], make, ", ".join(verbs)], at >= 0 and at < 3):
			continue
		var purse := _coins()
		var known: float = _known(id)
		await _nth(at)
		game.shut_all()
		var r := await _through(q["prop"], id)
		var cost: float = 1.0 if r["what"] in ["tell", "ninth", "stuck"] else 0.0
		d._check("%s: %s, %.1f s, at %.1f \"%s\"" % [k[0], r["what"], r["took"], r["said"], r["words"]], _as_it_says(make, r, k[1]) and r["by"] == 1)
		d._check("it costs %d, once, and they remember who it was" % int(cost), absf(purse - _coins() - cost) < 0.01 and (_known(id) > known or known > 0.95 or make in ["rack", "frame", "heap"] and _known(id) >= known))


## So far away from it, in whichever direction there is room for that.
func _away(q: Dictionary, far: float) -> bool:
	var w: BloomWorld = game.world
	var from: Vector3 = w.player_spot()
	for turn: float in [0.0, 0.6, -0.6, 1.2, -1.2, 1.8, -1.8]:
		var to: Vector3 = w.settle(from + q["look"].rotated(Vector3.UP, turn) * far)
		if Vector2(to.x - from.x, to.z - from.z).length() > far * 0.8 and absf(to.y - from.y) < 1.2:
			w.player_at(to)
			return true
	return false


func _known(id: int) -> float:
	for t in game.world.person(id).get("ties", []):
		if t["id"] == 1:
			return t["known"]
	return 0.0


## Up to whoever is in it, and what there is on the chips in the window: everything it can be asked for, one after another.
func _by_word(make: String, q: Dictionary, id: int) -> void:
	var done := {}
	for go in 18:
		await _still(q["prop"])
		if go % 5 == 4:
			await _before(q)
		if not await _on_the_face(id):
			await _before(q, 0.8)
			if not await _on_the_face(id):
				d._check("one can speak to whoever is in the %s (looking at %s)" % [make, game.player.aimed.get("name", "nothing")], false)
				return
		await d._press("use")
		if not await d._until(d._shows.bind("meet"), 1.0):
			d._because("(it did not open at once: looking at %s, %s)" % [game.player.aimed, _told()])
			if await _on_the_face(id):
				await d._press("use")
		if not await d._until(d._shows.bind("meet"), 3.0):
			d._check("the window opens in which one speaks to them", false)
			return
		await d._wait(0.4)
		var s: Screen = game.screen
		var v: Array = s._chips()
		var mine := v.filter(func(c): return String(s.talk["choices"][c["at"]]["ask"]).begins_with("Does("))
		if go == 0:
			d._check("on the chips: %s" % ", ".join(mine.map(func(c): return c["text"])), mine.size() >= 3 and v.find(mine[0]) == 0)
		var next := mine.filter(func(c): return not done.has(c["text"]))
		if next.is_empty():
			game.shut_all()
			break
		var c: Dictionary = next[0]
		done[c["text"]] = true
		s._first = v.find(c)
		await d._wait(0.1)
		var purse := _coins()
		await d._click("c%d" % c["at"])
		if not d._check("\"%s\": the window shuts, so that one sees it" % c["text"], await d._until(func(): return game.screen == null, 2.0)):
			game.shut_all()
		var r := await _through(q["prop"], id)
		if r["then"] in ["in", "out", "thrown"] and r["took"] < r["long"] - 0.3:
			# (a rack has six places, and a town brings and fetches: that goes before)
			d._because("(%s: after %.1f s somebody was put in or taken out beside them. Once more)" % [c["text"], r["took"]])
			done.erase(c["text"])
			continue
		d._check("%s: %s, %.1f s, at %.1f \"%s\"" % [c["text"], r["what"], r["took"], r["said"], r["words"]], _as_it_says(make, r, []) and (r["by"] == 1 or r["what"] == "price"))
		d._check("and nobody has paid twice", purse - _coins() in [0.0, 1.0] or absf(purse - _coins() - 1.0) < 0.01)


## Walked away from, come back to, switched off: in the middle of it.
func _in_the_middle(make: String, q: Dictionary, id: int) -> void:
	var w: BloomWorld = game.world
	var o: String = MIDDLE[make]
	await _before(q)
	await _still(q["prop"])
	_tries(q, o, 1)
	await _go(1.0)
	var was := _one(q["prop"])
	var at: Vector3 = w.player_spot()
	if not await _away(q, 7.0):
		await _away(q, 3.0)
	var r := await _through(q["prop"], id)
	d._check("one can walk away in the middle of it: it goes on (from %.1f of %.1f s), and has done with it" % [was.get("t", -1.0), r["long"]], was.get("what", "") == o and r["what"] == o and _as_it_says(make, r, [o]))
	w.player_at(at)
	await _go(0.4)
	await _still(q["prop"])
	_tries(q, o, 1)
	await _go(0.8)
	d._check("and come back to it", _one(q["prop"]).get("what", "") == o)
	var no: String = w.droid_switch(id, false)
	r = await _through(q["prop"], id)
	d._check("switched off in the middle, the limb goes first (%s, %.1f s)" % [r["what"], r["took"]], no == "" and _as_it_says(make, r, ["dark"]) and not w.droid(id)["on"])
	await _still(q["prop"])
	no = w.droid_switch(id, true)
	r = await _through(q["prop"], id)
	d._check("and on again (%s, %.1f s)" % [r["what"], r["took"]], no == "" and _as_it_says(make, r, ["wake"]) and w.droid(id)["on"])
	# (it takes a moment until there is anybody in)
	await _go(8.0, func(): return w.droid(id).get("say", "") != "")
	await _still(q["prop"])


## Out of it, and in again; and out of it before it has let go.
func _by_hand(make: String, q: Dictionary, id: int) -> void:
	var w: BloomWorld = game.world
	await _before(q)
	var no: String = w.droid_lift(id)
	var r := await _through(q["prop"], id)
	d._check("%s is taken out, and it lets go of one thing after another (%s, %.1f s): %s" % [w.droid(id)["given"], r["what"], r["took"], r["words"]], no == "" and _as_it_says(make, r, ["out"]) and w.droid(id)["berth"] == "held")
	await _nobody_now(make, q)
	if not await _puts_in(q, id):
		return
	await _before(q)
	no = w.droid_lift(id)
	await _go(0.6)
	var at: Vector3 = w.player_spot()
	d._check("there is room to walk off to", await _away(q, 2.6))
	r = await _through(q["prop"], id)
	d._check("whoever walks off with them too soon has torn them out (%s, %.1f s)%s" % [r["what"], r["took"], no], no == "" and _as_it_says(make, r, ["torn"]) and w.droid(id)["berth"] == "held")
	w.player_at(at)
	await _go(0.4)
	await _still(q["prop"])
	await _puts_in(q, id)


func _nobody_now(make: String, q: Dictionary) -> void:
	# (with somebody in one's hands the first key would put them in: they go into the bag for as long as that)
	var w: BloomWorld = game.world
	var v: Array = w.droids_carried()
	for i: int in v:
		_heard(w.droid_stow(i))
	await _go(0.4)
	await _nobody(make, q)
	for i: int in v:
		_heard(w.droid_lift(i))
	await _go(0.4)


## Why something could not be done, if it could not.
func _heard(no: String) -> void:
	if no != "":
		d._because("(%s)" % no)


# ------------------------------------------------------------- with everybody else

## What has found its way to the towns of the others: a thing under glass, and a box that came with the fair.
func _attended_far() -> void:
	var w: BloomWorld = game.world
	w.garden(false)
	w.god(true)
	w.live(false, 1.0)
	var n := 0
	for c in [0, 1, 4, 5, 6, 7, 8]:
		var all: Array = w.heads_about(c)
		var by := {}
		for q: Dictionary in all:
			by[q["make"]] = by.get(q["make"], 0) + 1
		d._because("people %d: %s %s" % [c, all[0]["town"] if not all.is_empty() else "nothing", by])
		# (in a quarter where people from Meridian or Kurogane live, and have built, their houses have what houses have there)
		var odd := all.filter(func(q): return not q["make"] in ["bell", "fortune"] and not int(q["built"]) in [2, 3])
		d._check("nothing stands there that belongs to those who build them%s" % ("" if odd.is_empty() else ", but %s" % ", ".join(odd.map(func(q): return "%s at %s" % [q["make"], q["at"]]))), odd.is_empty())
		for make: String in by:
			if n >= int(game.args.get("most", "4")):
				break
			var v := all.filter(func(q): return q["make"] == make)
			v.sort_custom(func(a, b): return int(a["on"]) > int(b["on"]))
			for go in mini(v.size(), 3):
				if await _try(make, v[go], go == mini(v.size(), 3) - 1):
					n += 1
					break
	w.live(true, 1.0)


# ------------------------------------------------------------- when somebody else goes up to them

func _attended_by() -> void:
	var w: BloomWorld = game.world
	w.garden(false)
	w.god(true)
	for c: int in _peoples():
		w.live(false, 1.0)
		var all: Array = w.heads_about(c)
		w.set_time(11.0, 0.8)
		for q: Array in [["till", "sale", ["sale", "short", "price"]], ["post", "hour", ["hour"]], ["fortune", "tell", ["tell", "ninth", "stuck", "broke"]], ["terminal", "sum", ["sum"]], ["bell", "look", ["look", "close"]], ["niche", "answer", ["answer", "nobody", "refuse", "lie", "friend"]], ["frame", "test", ["test"]], ["rack", "read", ["read"]], ["heap", "look", ["look"]]]:
			if not q[0] in _makes():
				continue
			var v := all.filter(func(e): return e["make"] == q[0] and e["place"] == 0)
			v.sort_custom(func(a, b): return int(a["on"]) > int(b["on"]))
			# (one near which there is somebody: some of them stand in houses in which nobody is about at this hour)
			var it: Dictionary = {}
			var folk := []
			for go in mini(v.size(), 6):
				if await _before(v[go], 1.6):
					await _go(1.0)
					folk = _passers_by(v[go]["at"], 20.0)
					if not folk.is_empty():
						it = v[go]
						break
			if it.is_empty():
				d._because("nobody is about near any %s who could be asked" % KINDS[q[0]])
				continue
			var there := await _awake_in(it)
			# (whoever is asked first may have a counter to stand at, or a wall between: then the next one is)
			for id: int in folk:
				await _still(it["prop"])
				var far: float = w.feet_of(id).distance_to(it["stand"])
				var long: float = _tries(it, q[1], id)
				var t := await _go(30.0, func(): return _one(it["prop"]).get("by", -1) == id)
				var o := _one(it["prop"])
				if o.get("by", -1) != id and id != folk.back():
					d._because("(%s does not come to the %s: from %.1f to %.1f m off)" % [w.person(id).get("given", "somebody"), q[0], far, w.feet_of(id).distance_to(it["stand"])])
					continue
				var r := await _through(it["prop"], there)
				d._check("%s goes up to the %s, and %.1f s later: %s, %.1f s, \"%s\"" % [w.person(id).get("given", "somebody"), q[0], t, r["what"], r["took"], r["words"]], long > 0.0 and o.get("by", -1) == id and _as_it_says(q[0], r, q[2]))
				# (they may have another look at it, now that they stand there)
				await _go(40.0, func(): return _one(it["prop"]).get("by", -1) != id and w.feet_of(id).distance_to(it["stand"]) > 2.5)
				d._check("and goes on about their day", _one(it["prop"]).get("by", -1) != id)
				break
	w.live(true, 1.0)


## Those who are grown, and about, on their feet, so near to it: whoever is nearest first, and four of them at the most.
func _passers_by(at: Vector3, far: float) -> Array:
	var w: BloomWorld = game.world
	var v := []
	for k in 60:
		var id: int = w.who_near(k)
		if id < 2:
			break
		var p: Dictionary = w.person(id)
		if p.get("adult", false) and p.get("alive", false) and not p.get("droid", false) and not p.get("riding", false) and w.head_of(id) != Vector3.ZERO and "Talk" in w.verbs_for(id) and absf(w.feet_of(id).y - w.player_spot().y) < 1.5 and w.feet_of(id).distance_to(at) < far:
			v.append(id)
	v.sort_custom(func(a, b): return w.feet_of(a).distance_to(at) < w.feet_of(b).distance_to(at))
	return v.slice(0, 4)


## Where in a town one sees all sorts of them, with as few steps as possible: one place after another, each with as many sorts round it as can be that one has not seen yet.
func _tour(all: Array, most := 8) -> Array:
	var v := all.filter(func(q): return q["on"] and q["place"] == 0)
	var out := []
	var had := {}
	for go in most:
		var best := {}
		var top := 0.0
		for q: Dictionary in v:
			var near := {}
			for o: Dictionary in v:
				if Vector2(o["at"].x - q["at"].x, o["at"].z - q["at"].z).length() < 26.0 and absf(o["at"].y - q["at"].y) < 7.0:
					near[o["make"]] = near.get(o["make"], 0) + 1
			var worth := 0.0
			for k: String in near:
				worth += (10.0 / (1.0 + 2.0 * had.get(k, 0))) + minf(near[k], 4.0) * 0.5
			if worth > top and out.all(func(e): return e["at"].distance_to(q["at"]) > 20.0):
				top = worth
				best = q.duplicate()
				best["near"] = near
		if best.is_empty():
			break
		for k: String in best["near"]:
			had[k] = had.get(k, 0) + 1
		out.append(best)
	return out


## So often they have been asked for something so far, and by whom: "till sale, somebody" -> 3. (`heads_ready`: all of those about, whether they are drawn or not.)
func _used() -> Dictionary:
	var n := {}
	var r: Dictionary = game.world.heads_ready()
	while not r.has("used"):
		await game.get_tree().process_frame
		r = game.world.heads_ready()
	for u: Array in r["used"]:
		n["%s %s, %s" % [u[0], u[1], ["by itself", "you", "somebody"][u[2]]]] = int(u[3])
	return n


## Hour after hour, from one such place to the next. What nobody has asked for and nobody has told anybody to do is what is counted. In a day (`hours=17`) nine sorts of the eleven at the least are to have been about something, and people are to have
## gone up to the tills, the terminals and the boxes beside the doors many times.
func _attended_day() -> void:
	var w: BloomWorld = game.world
	w.garden(false)
	w.god(true)
	for c: int in _peoples():
		w.live(false, 1.0)
		var all: Array = w.heads_about(c)
		var stops := _tour(all, int(game.args.get("stops", "8")))
		if stops.is_empty():
			d._check("there is a town with some of them in it", false)
			continue
		# (one thing is one, however many it has places for, and there is somebody in it if there is anybody in any of them)
		var one := {}
		for q: Dictionary in all:
			var o: Array = one.get(q["prop"], [q["make"], 0, 0])
			one[q["prop"]] = [q["make"], maxi(o[1], int(q["who"] != 0)), maxi(o[2], int(q["on"]))]
		var many := {}
		for o: Array in one.values():
			many[o[0]] = many.get(o[0], [0, 0, 0])
			many[o[0]][0] += 1
			many[o[0]][1] += o[1]
			many[o[0]][2] += o[2]
		d._because("in %s (how many there are, with somebody in them, and awake): %s" % [stops[0]["town"], many])
		d._because("we go to %s" % "; ".join(stops.map(func(q): return str(q["near"]))))
		w.set_time(float(game.args.get("from", "7")), 0.8)
		var hours := int(game.args.get("hours", "17"))
		var first: Dictionary = await _used()
		var was := first
		for h in hours:
			var q: Dictionary = stops[h % stops.size()]
			await _before(q, 1.8)
			var until: float = floorf(d._hour()) + 1.0
			var t := 0.0
			while t < 120.0 and (d._hour() < until and d._hour() > until - 1.5):
				await _go(beat * 20.0)
				t += beat * 20.0
			var now: Dictionary = await _used()
			var new := []
			for k: String in now:
				if now[k] > was.get(k, 0):
					new.append("%s %d" % [k, now[k] - was.get(k, 0)])
			was = now
			d._because("%5.2f  at the %s: %d people about; %s" % [d._hour(), q["make"], w.people().size(), ", ".join(new)])
		var n := {}
		var by_make := {}
		var asked := {}
		var keys := was.keys()
		keys.sort()
		for k: String in keys:
			n[k] = was[k] - first.get(k, 0)
			if n[k] > 0 and not k.ends_with(", you"):
				d._because("    %-34s %d" % [k, n[k]])
				by_make[k.get_slice(" ", 0)] = by_make.get(k.get_slice(" ", 0), 0) + n[k]
				if k.ends_with(", somebody"):
					asked[k.get_slice(" ", 0)] = asked.get(k.get_slice(" ", 0), 0) + n[k]
		d._because("gone up to by somebody: %s" % asked)
		var idle := KINDS.keys().filter(func(m): return not by_make.has(m))
		d._check("in %d hours in %s nobody had to be told: %d sorts of eleven, %s%s" % [hours, stops[0]["town"], by_make.size(), by_make, "" if idle.is_empty() else "; and nothing was done at a %s" % ", or a ".join(idle.map(func(m): return KINDS[m]))], by_make.size() >= 9)
		for make: String in ["till", "terminal", "niche"]:
			# (there is a town with only one box in it: there it is a few times)
			var due := maxi(1, mini(hours / 2, 2 * many.get(make, [0, 0, 0])[2]))
			d._check("people have gone up to a %s many times: %d (%d at the least)" % [KINDS[make], asked.get(make, 0), due], asked.get(make, 0) >= due)
	w.live(true, 1.0)


# ------------------------------------------------------------- what it costs

## Six of them in a row, with somebody in each: what drawing them costs. Out where there are no others.
func _attended_cost() -> void:
	var w: BloomWorld = game.world
	w.garden(false)
	w.god(true)
	w.live(false, 1.0)
	var from: Vector3 = w.player_spot()
	for go in 12:
		if w.heads_ready()["standing"] == 0 and go > 0:
			break
		w.player_at(w.settle(from + Vector3(sin(go * 0.8), 0, cos(go * 0.8)) * (500.0 + 120.0 * go)))
		await d._until(w.player_ready, 60.0)
		w.player_at(w.settle(w.player_spot()))
		await _go(1.0)
	var ahead: Vector3 = (game.player.look_dir() * Vector3(1, 0, 1)).normalized()
	var bare := await _laps(false)
	w.show_goods(PackedStringArray(["attended light", "attended signal", "question post", "attended till", "attended terminal", "head rack"]), w.settle(w.player_spot() + ahead * 6.0), game.player.yaw + PI, 2.6)
	await _go(0.5)
	var folk := PackedInt64Array()
	for i in 11:
		var id: int = w.droid_make({"class": ["nandroid", "basic", "fembot"][i % 3], "model": 0, "grade": 4, "mine": true, "lose": "torso"}, w.player_spot() + ahead * 1.5)
		folk.append(id)
		await _go(0.5, func(): return w.head_of(id) != Vector3.ZERO)
		w.show_in(id, 24.0)
	d._check("they stand there", await d._until(func(): return w.heads_ready()["ready"] and w.heads_ready()["standing"] >= 6, 90.0))
	await _go(8.0)
	var rest := await _laps(false)
	var busy := await _laps(true)
	d._because("a frame, the middle one of all: %.2f ms without them, %.2f with six of them at rest, %.2f with all of them about something" % [bare, rest, busy])
	d._check("six of them cost next to nothing (%.2f and %.2f ms a frame)" % [rest - bare, busy - bare], rest - bare < 2.0 and busy - bare < 4.0)
	# (whoever found no place is still in one's hands: nobody of them is there any more)
	w.show_over(folk)
	w.live(true, 1.0)


## Milliseconds that go into the heads and whatever they are in, in the middle one of so many frames: whatever else the machine has to do meanwhile makes some of them long, and not that one.
func _laps(busy: bool, frames := 160) -> float:
	var w: BloomWorld = game.world
	var all: Array[float] = []
	w.laps()
	for i in frames:
		if busy and i % 20 == 0:
			for o: Dictionary in w.heads_ready()["each"]:
				if o.get("what", "") == "" and o["dist"] < 24.0:
					w.head_tries("%s#%d" % [MIDDLE[o["make"]], o["prop"]], 1)
		w.live_on(beat)
		await game.get_tree().process_frame
		var ms := 0.0
		for q: Array in w.laps():
			if String(q[0]).contains("heads and what they run"):
				ms += q[1]
		all.append(ms)
	all.sort()
	return all[all.size() / 2]


# ------------------------------------------------------------- what it looks like

## Every sort of them where it stands in a town, with somebody in it, in the middle of what takes it a while: from in front, and from the side. (`night` as well: those in the street, for the book.)
func _attended_album() -> void:
	var w: BloomWorld = game.world
	w.garden(false)
	w.god(true)
	var to := String(game.args.get("out", "user://attended"))
	DirAccess.make_dir_recursive_absolute(to)
	# (nothing in one's hands, eyes for what is before one, and nothing is drawn on the way from one to the next: that is what takes the time)
	await d._bare()
	var wide: float = Prefs.v["fov"]
	var view: Viewport = game.get_viewport()
	view.disable_3d = true
	for c: int in _peoples():
		w.live(false, 1.0)
		var all: Array = w.heads_about(c)
		var town := "%s/%s_" % [to, "metro" if c == 2 else "kuro" if c == 3 else str(c)]
		Prefs.v["fov"] = 62.0
		for make: String in _makes():
			var hour := 22.0 if make == "lamp" else 12.0
			if absf(fposmod(d._hour() - hour + 12.0, 24.0) - 12.0) > 1.5:
				w.set_time(hour, 0.8)
			var tall: bool = make in ["lamp", "signal"]
			var off := 2.2 if tall else 1.35
			var q: Dictionary = await _one_to_look_at(all, make, off)
			if q.is_empty():
				d._because("no %s to be got at" % make)
				continue
			var id := await _awake_in(q)
			await _before(q, off)
			var ready: bool = await d._until(func(): return w.head_of(id) != Vector3.ZERO, 60.0)
			await _still(q["prop"], 12.0)
			game.hud.visible = false
			var long: float = _tries(q, MIDDLE[make], 1)
			await _go(0.2)
			await _go(maxf(_one(q["prop"]).get("serves", 1.0), long * 0.4))
			for side: String in ["", "_side"]:
				var o := _one(q["prop"])
				if o.is_empty() or side != "" and not await _to_the_side(q, o["at"], off):
					break
				await _aims_at(_middle(q, o["at"], tall))
				await _picture(town + make + side + ".png")
				o = _one(q["prop"])
				var there := Vector3.ZERO
				for h: Dictionary in o.get("who", []):
					if h["id"] == id:
						there = h["is"]
				d._check("%s%s%s: %s, %.1f of %.1f s, the head %.2f m from its neck" % [town.get_file(), make, side, o.get("what", "nothing"), o.get("t", -1.0), o.get("long", 0.0), w.head_of(id).distance_to(there)],
					ready and o.get("what", "") == MIDDLE[make] and w.head_of(id).distance_to(there) < 0.75)
			game.hud.visible = true
		Prefs.v["fov"] = wide
		if game.args.has("night"):
			await _by_night(all, town)
	view.disable_3d = false
	w.live(true, 1.0)


## After dark, before those that stand in the street, with somebody's head in one's hands: as one sees it while one plays, with everything that is on the screen.
func _by_night(all: Array, town: String) -> void:
	var w: BloomWorld = game.world
	w.set_time(22.5, 0.8)
	var out := all.filter(func(q): return q["lot"].x < 0)
	var id := 0
	for make: String in ["lamp", "signal", "post", "fortune", "niche"]:
		var tall: bool = make in ["lamp", "signal"]
		var off := 2.0 if tall else 1.5
		if not make in _makes():
			continue
		if id != 0:
			_heard(w.droid_stow(id))
		var q: Dictionary = await _one_to_look_at(out, make, off)
		if q.is_empty():
			d._because("no %s in the street" % make)
			continue
		await _awake_in(q)
		await _before(q, off)
		if id == 0:
			id = w.droid_make({"class": "nandroid", "model": 0, "grade": 5, "mine": true, "lose": "torso"}, w.player_spot() + Vector3(0, 0.3, 0))
			await _go(1.0, func(): return w.head_of(id) != Vector3.ZERO)
		_heard(w.droid_lift(id))
		w.god(false)
		await _go(2.5)
		await _still(q["prop"], 12.0)
		_tries(q, MIDDLE[make], 1)
		await _go(0.2)
		var o := _one(q["prop"])
		await _aims_at(_middle(q, o["at"], tall))
		await _go(maxf(o.get("serves", 1.0), o.get("long", 3.0) * 0.45))
		await _picture("%snight_%s.png" % [town, make])
		o = _one(q["prop"])
		d._check("%snight_%s: %s, %.1f of %.1f s, with %s in one's hands" % [town.get_file(), make, o.get("what", "nothing"), o.get("t", -1.0), o.get("long", 0.0), w.droid(id).get("given", "somebody")], w.droid(id).get("berth", "") == "held")
		w.god(true)
	if id != 0:
		w.show_over(PackedInt64Array([id]))


## One of that sort that one can stand before, and see. (Somebody who is awake is in it, if there is such a one.)
func _one_to_look_at(all: Array, make: String, off: float) -> Dictionary:
	var v := all.filter(func(q): return q["make"] == make and q["place"] == 0)
	v.sort_custom(func(a, b): return int(a["on"]) > int(b["on"]))
	for go in mini(v.size(), 6):
		if await _before(v[go], off) and _in_view(v[go]):
			return v[go]
	return {}


## What one looks at, if one means all of it.
func _middle(q: Dictionary, foot: Vector3, tall: bool) -> Vector3:
	return foot + Vector3(0, (q["at"].y - foot.y) * (0.62 if tall else 0.7), 0)


## As far off as before, and a good way round it, on whichever side one sees it from.
func _to_the_side(q: Dictionary, foot: Vector3, off: float) -> bool:
	var w: BloomWorld = game.world
	for turn: float in [0.95, -0.95, 0.6, -0.6]:
		w.player_at(w.settle(foot + q["look"].rotated(Vector3.UP, turn) * off * 1.5 + Vector3(0, 0.3, 0)))
		await _go(3.0 * beat)
		if absf(w.player_spot().y - foot.y) < 1.2 and _in_view(q):
			return true
	d._because("(there is no room beside the %s)" % q["make"])
	return false


## One looks there. (Where one's eyes are is known a moment after one has been put somewhere else.)
func _aims_at(to: Vector3) -> void:
	for i in 2:
		game.player.look_at_point(to)
		await _go(beat)


## As one sees it at this moment.
func _picture(to: String, frames := 5) -> void:
	var view: Viewport = game.get_viewport()
	view.disable_3d = false
	for i in frames:
		await RenderingServer.frame_post_draw
	view.get_texture().get_image().save_png(to)
	view.disable_3d = true


## Is there nothing between one's eyes and it?
func _in_view(q: Dictionary) -> bool:
	var eye: Vector3 = game.player.cam.global_position
	var way: Vector3 = q["at"] - eye
	return game.world.clear_to(eye, way.normalized(), way.length()) > way.length() - 0.7
