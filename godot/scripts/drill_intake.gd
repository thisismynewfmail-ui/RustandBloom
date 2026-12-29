extends RefCounted
## The part of the self-test (`drill.gd`) that goes along the row behind the Intake, where everything is taken off people that they have with them: `drill=intake_row` (somebody of one's own with a bag full of real things is
## handed over the counter; then one goes round behind the wall, and follows them and every single thing to where it ends), `drill=intake_town` (the same for whoever the town brings, and nobody has a hand in it),
## `drill=intake_hands` (something off the belt, and what is done with it; every lever of the five). `culture=2` is the municipal house, `culture=3` the black one.
##   bin/room timeout 900 godot --headless --path godot -- play drill=intake_row seed=5 culture=2 patience=400

const FOUR := ["porter", "magpie", "rattle", "locks"]
const THEIRS := 0xFFD00000  # what is theirs still is called something from here on (`look::THEIRS`)

var d: Node  # `drill.gd`
var game: Node
var under: RefCounted  # `drill_mill.gd`: the way there
var lot: Vector2i
var _now := 0.0


func _init(drill: Node, mill: RefCounted) -> void:
	d = drill
	game = drill.game
	under = mill


func parts() -> Array[Callable]:
	return [_intake_row, _intake_town, _intake_hands]


## In the hall over the shaft, behind the wall of the Intake, on the ground floor.
func _in_the_hall() -> bool:
	if not await under._down(Vector3(9.2, 1.0, 21.0)):
		return false
	if under._black:
		await under._to(Vector3(14.5, 1.0, 25.2))
	lot = Vector2i(under._house["town"], under._house["lot"])
	var w: BloomWorld = game.world
	var belts: Array = Array(w.works_belts()).filter(func(b): return b["id"] == "row.belt")
	return d._check("the row is there: a belt runs behind it, %d pieces of it" % belts.size(), belts.size() > 20)


## Everything of that lot, wherever it is just now: `tok what how where at names`.
func _of(no: int) -> Array:
	return Array(game.world.works_there()).filter(func(q): return int(q["lot"]) == no)


func _where(id: int) -> String:
	for q in game.world.works_there():
		if int(q["id"]) == id:
			return "%s %s" % [q["how"], q["where"]]
	return ""


## What the clock of the world says, in the works' own seconds.
func _clock() -> float:
	for go in 200:
		# (whoever has the world in hand just now lets go of it in a moment)
		var me: Dictionary = game.world.me()
		if me.has("t"):
			_now = float(me["t"])
			break
		OS.delay_msec(1)
	return _now


# ------------------------------------------------------------- one's own

func _intake_row() -> void:
	var w: BloomWorld = game.world
	if not await _in_the_hall():
		return
	# ---- upstairs, before the counter: somebody whom one has had for a while, with what one has when one has been about for a while
	var desk: Dictionary = w.works_desk(lot, "weigh")
	w.player_at(desk["stand"] + Vector3(0, 0.1, 0))
	await d._until(func(): return w.frame(0.0, game.player.cam.global_position) == 0, 40.0)
	await d._wait(0.6)
	var id: int = w.droid_make({"class": "nandroid", "model": 0, "grade": 4, "mine": true}, w.settle(w.player_spot() + Vector3(0.6, 0.4, 0.6)))
	if not d._check("somebody is one's own", await d._until(func(): return w.head_of(id) != Vector3.ZERO, 12.0)):
		return
	var had: Array = Array(w.works_pockets(id, int(game.args.get("with", "3"))))
	d._because("%s has with them: %s" % [w.person(id).get("given", "?"), ", ".join(had)])
	d._check("that is a good deal", had.size() >= 3)
	var r: Dictionary = w.works_give(lot, {"who": id, "how": "sell", "why": "none"})
	if not d._check("they are taken at the counter, for %.2f: %s" % [r.get("coins", 0.0), r.get("said", r.get("word", ""))], r.get("word", "x") == ""):
		return
	var no := int(r.get("lot", 0))
	# ---- round behind the wall, where one can look on
	await under._to(Vector3(13.5, 1.0, 24.6) if under._black else Vector3(20.5, 1.0, 29.0))
	var was := ""
	var seen := {}
	var ways: Array[String] = []
	var held := {}
	var things := {}
	var stood := 0
	var t := _clock()
	while _clock() - t < 1500.0:
		await d._wait(0.12)
		var at := _where(id)
		if at != was and at != "":
			ways.append(at)
			was = at
		for q: Dictionary in _of(no):
			if q["what"] != "ware" and int(q["id"]) in [0, id]:
				continue
			var key: int = q["tok"]
			var name := ", ".join(PackedStringArray(q.get("names", [])))
			if key >= THEIRS:
				# (it is in their hand yet, or in their pocket, and somebody is about to have it)
				if q["at"] != Vector3.ZERO:
					held[name] = true
				continue
			if not things.has(key):
				things[key] = {"name": name, "way": []}
			var v: Array = things[key]["way"]
			var here := "%s %s" % [q["how"], q["where"]]
			if v.is_empty() or v.back() != here:
				v.append(here)
			if q["at"] != Vector3.ZERO:
				seen[key] = true
		if String(at) in ["on locks.receive", "in receive", "on receive.hang"]:
			stood += 1
			if _of(no).filter(func(q): return q["what"] == "ware" and (String(q["where"]).begins_with("row") or q["where"] == "broker" and q["how"] == "in")).is_empty() and stood > 40:
				break
	d._because("the way they went: %s" % " -> ".join(ways))
	for k in things:
		d._because("  %s: %s%s" % [things[k]["name"], " -> ".join(PackedStringArray(things[k]["way"])), "" if seen.has(k) else "  (nobody has seen it)"])
	for m in FOUR:
		d._check("they have been in the %s" % m, ways.any(func(a): return a == "in " + m))
	d._check("and have nothing with them any more: %s" % ", ".join(Array(w.works_pockets(id, -1))), Array(w.works_pockets(id, -1)).is_empty())
	d._check("everything went along the belt: %d things of %d" % [things.size(), had.size()], things.size() >= had.size() - 1)
	d._check("and all of it was to be seen on its way: %d of %d" % [seen.size(), things.size()], seen.size() >= things.size() - 1)
	d._because("(while it was theirs one could see: %s)" % ", ".join(PackedStringArray(held.keys())))
	# ---- and where it is now
	for i in 60:
		if _of(no).filter(func(q): return q["what"] == "ware" and q["how"] == "on").is_empty():
			break
		w.live(true, 6.0)
		await d._wait(0.3)
	w.live(true, 1.0)
	d._check("nothing of it lies about any more", _of(no).filter(func(q): return q["what"] == "ware" and q["how"] == "on").is_empty())
	var page: Dictionary = w.works_card(lot, no)
	for q: Dictionary in page.get("things", []):
		d._because("  %s: %s" % [q["part"], q["where"]])
	d._check("on their page it says of every one of them where it is: %d of %d" % [page.get("things", []).size(), had.size()], page.get("things", []).size() == had.size())


# ------------------------------------------------------------- whoever the town brings

func _intake_town() -> void:
	var w: BloomWorld = game.world
	if not await _in_the_hall():
		return
	var through := {}
	var last := {}
	var most := 0
	var waits := 0.0
	var since := {}
	var t := _clock()
	var long := float(game.args.get("secs", "900"))
	w.live(true, float(game.args.get("fast", "3")))
	while _clock() - t < long:
		await d._wait(0.15)
		var on := 0
		for q: Dictionary in w.works_there():
			var id := int(q["id"])
			var at := "%s %s" % [q["how"], q["where"]]
			if q["what"] == "ware" and q["where"] == "row.belt":
				on += 1
			if id == 0 or q["what"] != "body":
				continue
			if at == "in porter":
				through[id] = true
			if String(q["where"]) in ["weigh.porter", "porter.magpie", "magpie.rattle", "rattle.locks"] + FOUR:
				if not since.has(id):
					since[id] = _clock()
				waits = maxf(waits, _clock() - since[id])
			elif at == "in receive" or at == "on locks.receive":
				last[id] = true
		most = maxi(most, on)
	w.live(true, 1.0)
	d._because("in %d seconds %d people have been in the first of them, and %d have come out behind the last; up to %d things lay on the belt at a time; nobody was longer than %.0f seconds between the two" % [long, through.size(), last.size(), most, waits])
	d._check("people go through without anybody's doing", through.size() >= 2 and last.size() >= 1)
	d._check("and nobody stands there for ever", waits < 420.0)


# ------------------------------------------------------------- with one's own hands

func _intake_hands() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	if not await _in_the_hall():
		return
	await under._empty()
	# ---- every lever there is, one after the other, with somebody it is meant for
	for st: String in FOUR + ["broker"]:
		var q: Dictionary = w.works_desk(lot, st)
		if not d._check("the %s has a desk: %s" % [st, q.get("name", "none")], not q.get("levers", []).is_empty()):
			continue
		# (nobody pulls a lever from across the hall)
		w.player_at(q["stand"] + Vector3(0, 0.1, 0))
		await d._until(func(): return w.frame(0.0, game.player.cam.global_position) == 0, 30.0)
		game.player.look_at_point(q["eye"])
		await d._wait(0.4)
		for l: Dictionary in q["levers"]:
			var o: String = l["id"]
			var who: Dictionary = {}
			for go in 200:
				# (what is on lets go of whoever is in it first)
				who = w.works_try_out(lot, st, o)
				if not String(who.get("word", "")).begins_with("It is at something"):
					break
				await d._wait(0.3)
			if not d._check("%s, %s: there is somebody for it %s" % [st, o, who.get("word", "")], who.get("word", "") == ""):
				continue
			w.works_hold(lot, st)
			var said: String = w.works_pull(lot, st, o, 0.4)
			var went: bool = await d._until(func(): return w.works_desk(lot, st).get("option", "") == o, 6.0)
			# (whoever works there and has a hand on it already need not let one, and says so)
			if not went and said != "":
				d._because("%s, %s: one is not let: %s" % [st, o, said])
				continue
			d._check("%s: the lever goes down: %s" % [o, said], went)
			# (by the clock of the works and not by that on the wall: on a busy machine a minute of ours is a few seconds there)
			w.live(true, 6.0)
			var t := _clock()
			while w.works_desk(lot, st).get("option", "") == o and _clock() - t < 300.0:
				await d._wait(0.1)
			w.live(true, 1.0)
			d._check("%s: and it comes to an end, after %.0f seconds" % [o, _clock() - t], w.works_desk(lot, st).get("option", "") != o)
		w.works_let_go(lot, st)
	# ---- off the belt
	var got := {}
	for go in 6:
		var there: Array = under._there("ware", "on", "row.belt")
		if there.is_empty():
			w.works_try_out(lot, "broker", "piece")
			await d._wait(0.5)
			there = under._there("ware", "on", "row.belt")
		if there.is_empty():
			continue
		# (what is farthest from him has the longest way to go yet)
		var q: Dictionary = there.back()
		var own: Vector3 = w.works_spot(q["at"], true)
		# (from the side on which there is room)
		var off := Vector3(0, 0, -1.3) if own.z > (30.5 if under._black else 34.5) else Vector3(-1.3, 0, 0)
		await under._under(q, off)
		if await under._on(int(q["tok"]), 0, 6.0):
			got = q
			break
	if d._check("one has something on the belt before one's eyes: %s" % ", ".join(PackedStringArray(got.get("names", []))), not got.is_empty()):
		await under._press("use")
		d._check("and it is in one's bag", await d._until(func(): return under._again(int(got["tok"])).is_empty(), 3.0))
	d._because(under._told())
