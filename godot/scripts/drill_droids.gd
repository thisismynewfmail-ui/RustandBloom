extends RefCounted
## The part of the self-test (`drill.gd`) that is about androids: `drill=droids` (the page about one, and everything that can
## be done on it), `drill=heads` (picked up, put away, brought out and put down), `drill=works` (a machine, a showroom and a
## yard) and `drill=workbench` (the overseer's tool). It uses the hands and the eyes of whoever does the rest. Every one it needs
## it sets down itself, so that it does not matter who lives there.

const SIX := ["head", "torso", "left_arm", "right_arm", "left_leg", "right_leg"]

var d: Node  # `drill.gd`
var game: Node


func _init(drill: Node) -> void:
	d = drill
	game = drill.game


func parts() -> Array[Callable]:
	return [_droids, _heads, _works, _workbench]


# ------------------------------------------------------------- what everything here needs

## One set down a step or two ahead, and there to be looked at.
func _one(o: Dictionary) -> int:
	var w: BloomWorld = game.world
	var p: Player = game.player
	var ahead := (p.look_dir() * Vector3(1, 0, 1)).normalized()
	var id: int = w.droid_make(o, w.settle(w.player_spot() + ahead * 2.0 + Vector3(0, 0.4, 0)))
	await d._until(func(): return w.head_of(id) != Vector3.ZERO, 12.0)
	return id


func _page(id: int, tab := 0) -> Screen:
	game.shut_all()
	game.open("droid", {"id": id, "tab": tab})
	await d._until(func(): return game.screen != null and game.screen.age > 0.35 and game.screen._hot.size() > 6, 3.0)
	return game.screen


## The middle of whatever is called that on the open window.
func _spot(k: String) -> Vector2:
	if game.screen:
		for h: Array in game.screen._hot:
			if h[1] == k:
				return h[0].get_center()
	return Vector2(-1, -1)


func _grade(id: int, at: String) -> int:
	var s = game.world.droid(id).get("parts", {}).get(at)
	return s["grade"] if s is Dictionary else -1


## The places in the bag with a part of somebody in them.
func _loose() -> Array:
	var v: Array = game.world.slots("me")
	return range(v.size()).filter(func(i): return DroidCard.is_part(v[i]) and not v[i]["somebody"])


func _empty_bag() -> void:
	for i in _loose():
		game.world.throw_from(i, 1)


# ------------------------------------------------------------- the page about one

func _droids() -> void:
	var w: BloomWorld = game.world
	await d._outside()
	_empty_bag()
	var theirs: int = await _one({"class": "basic", "model": 0, "grade": 4})
	var no: Dictionary = w.droid(theirs)
	d._check("there is a page's worth to know about one: %s" % no.get("name", "nobody"), no.get("parts", {}).size() == 6 and no["say"] != "" and no["past"].size() > 0 and no["able"]["hands"] == 2)
	d._check("somebody who was born has no such page", w.droid(1).is_empty())
	var id: int = await _one({"class": "nandroid", "model": 0, "grade": 4, "mine": true, "lose": "right_arm"})
	var s: Screen = await _page(id)
	if not d._check("its page opens, and it is behind the glass", String(s.name).begins_with("droid") and await d._until(func(): return s._there, 5.0)):
		return
	d._check("with a place for each of the six, and what is missing among them", SIX.all(func(k): return _spot("part/" + k).x > 0.0) and Array(s.who["lacks"]) == ["right_arm"])
	d._check("everything of it can be pictured", await d._until(func(): return s.who["parts"].values().all(func(q): return DroidCard.icon(q, w, 60.0) != null), 12.0))
	for t in s.TABS.size():
		await d._click("t%d" % t)
		await d._wait(0.1)
		d._check("page %s of it" % s.TABS[t][0], s.tab == t)
	# ---- a part on the cursor has not come off
	var was := _grade(id, "left_arm")
	d._button(_spot("part/left_arm"), MOUSE_BUTTON_LEFT, true, false)
	await d._wait(0.1)
	d._check("a part one has taken hold of is on the cursor, and still on the body", s._lifted() == "left_arm" and _grade(id, "left_arm") == was)
	d._button(_spot("t0"), MOUSE_BUTTON_LEFT, false, true)
	game.shut_all()
	await d._wait(0.2)
	d._check("the window shut with it there, nothing has happened to it", _grade(id, "left_arm") == was and _loose().is_empty())
	# ---- off, across and on
	s = await _page(id)
	await d._drag(_spot("part/left_arm"), _spot("me/14") - _spot("part/left_arm"))
	d._check("dragged into the pack it comes off, a grade worse", await d._until(func(): return _grade(id, "left_arm") == -1 and _loose().size() == 1, 2.0) and w.slots("me")[_loose()[0]]["grade"] == was - 1)
	d._check("and it lies where it was let go", _loose() == [14])
	await d._wait(0.5)
	await d._drag(_spot("spare/0"), _spot("part/right_leg") - _spot("spare/0"))
	await d._wait(0.3)
	d._check("an arm does not go in where a leg does", _loose().size() == 1 and _grade(id, "right_leg") == 4)
	await d._drag(_spot("spare/0"), _spot("part/right_arm") - _spot("spare/0"))
	d._check("it goes in at the other shoulder", await d._until(func(): return _grade(id, "right_arm") == was - 1 and _loose().is_empty(), 2.0))
	await d._wait(0.5)
	d._check("and is a left arm still", s.who["parts"]["right_arm"]["askew"])
	await d._drag(_spot("part/right_arm"), _spot("part/left_arm") - _spot("part/right_arm"))
	d._check("across, from one shoulder to the other, and that costs a grade as well", await d._until(func(): return _grade(id, "left_arm") == was - 2 and _grade(id, "right_arm") == -1, 2.0))
	# ---- pressed twice
	await d._wait(0.5)
	await d._click("part/left_leg", 2)
	d._check("pressed twice it is in the bag", await d._until(func(): return _grade(id, "left_leg") == -1 and _loose().size() == 1, 2.0))
	await d._wait(0.5)
	await d._click("spare/0", 2)
	d._check("and pressed twice there it is on again", await d._until(func(): return _grade(id, "left_leg") == 3 and _loose().is_empty(), 2.0))
	# ---- its own pack, below one's own
	await d._click("t2")
	w.gain("bandage", 3)
	await d._wait(0.5)
	var from: int = w.slots("me").find_custom(func(q): return q is Dictionary and q["name"] == "bandage")
	var place := "%d/3" % id
	await d._drag(_spot("me/%d" % from), _spot(place) - _spot("me/%d" % from))
	d._check("what is let go of over its pack it carries", await d._until(func(): return w.slots(id)[3] is Dictionary and w.slots(id)[3]["name"] == "bandage", 2.0))
	await d._wait(0.4)
	await d._drag(_spot(place), _spot("me/20") - _spot(place))
	d._check("and it can be had back", await d._until(func(): return w.slots(id)[3] == null and w.slots("me")[20] is Dictionary, 2.0))
	# (one can look at one's own from anywhere, but nobody's arm is that long)
	var here: Vector3 = w.player_spot()
	w.player_at(w.settle(here + Vector3(14, 1, 0)))
	d._check("but not from across the street", await d._until(func(): return not s._its_pack(), 3.0))
	w.player_at(here)
	await d._until(func(): return s._its_pack(), 3.0)
	await d._click("t1")
	# ---- a broken one, one that is not one's own, and a belt that stays a belt
	w.part_gain(w.part_new({"class": "basic", "model": 0, "seat": "right_arm", "grade": 0})["lump"])
	await d._wait(0.6)
	await d._click("spare/0", 2)
	await d._wait(0.4)
	d._check("no socket closes on a broken one", _grade(id, "right_arm") == -1 and _loose().size() == 1)
	_empty_bag()
	# ---- what it can be told
	await d._wait(0.5)
	for q: Array in [["bid_follow", "Follow"], ["bid_wait", "Held"]]:
		await d._click(q[0])
		d._check("told so, it does it (%s)" % q[0].get_slice("_", 1), await d._until(func(): return w.person(id)["follows"], 2.0))
	await d._click("switch")
	d._check("switched off there is nobody in", await d._until(func(): return not w.droid(id)["on"] and w.droid(id)["say"] == "", 2.0))
	await d._wait(0.5)
	d._check("and it can be told nothing", not d._lit("bid_follow"))
	await d._click("switch")
	d._check("and on again", await d._until(func(): return w.droid(id)["on"], 2.0))
	w.droid_tweak(id, "charge", 0.2)
	w.gain("power cell", 2)
	await d._wait(0.6)
	await d._click("cell")
	d._check("a power cell out of the bag goes a long way", await d._until(func(): return w.droid(id)["charge"] > 0.45, 2.0))
	await d._click("rename")
	await d._wait(0.3)
	s.words = "Primrose"
	s._name()
	d._check("it is called what one calls it", w.droid(id)["given"] == "Primrose")
	await d._wait(0.4)
	await d._click("free")
	await d._wait(0.2)
	d._check("papers are not torn up at the first word", w.droid(id)["owner"] == 1)
	await d._click("free")
	d._check("but at the second", await d._until(func(): return w.droid(id)["owner"] == 0 and w.droid(id)["whose"] == "nobody's", 2.0))
	# ---- somebody else's
	var other: int = await _one({"class": "fembot", "model": 0, "grade": 4})
	s = await _page(other)
	await d._wait(0.3)
	d._check("one that is nobody's cannot be sent about", not d._lit("bid_follow") and not d._lit("free") and not d._lit("sell"))
	# ---- and with the keys alone
	await _by_keys()
	game.shut_all()
	for i: int in [theirs, id, other]:
		w.tweak(i, "kill", 1.0)
	await d._wait(0.4)


## The arrows go from one thing to the next, and Enter presses it.
func _by_keys() -> void:
	var s: Screen = game.screen
	var seen := {}
	for k: Key in [KEY_RIGHT, KEY_DOWN, KEY_RIGHT, KEY_DOWN, KEY_LEFT, KEY_UP, KEY_RIGHT, KEY_RIGHT, KEY_DOWN]:
		d._type(k)
		await d._wait(0.08)
		seen[s.over] = true
	d._check("the arrows go about on it (%d places)" % seen.size(), seen.size() > 4)
	var h: Array = s._hot.filter(func(q): return q[1] == "t3")
	s.pointer = h[0][0].get_center() if not h.is_empty() else Vector2.ZERO
	s._by_keys = true
	await d._wait(0.08)
	d._type(KEY_ENTER)
	await d._wait(0.15)
	d._check("and Enter is as good as a press", s.tab == 3)


# ------------------------------------------------------------- heads

## A head, and everything that is done with one by whoever carries it about.
func _heads() -> void:
	var w: BloomWorld = game.world
	await d._outside()
	var id: int = await _one({"class": "nandroid", "model": 1, "grade": 3, "mine": true, "lose": "torso"})
	var s: Screen = await _page(id)
	d._check("only a head: %s" % s.who.get("body", ""), s.who["portable"] and s.who["parts"].size() == 1 and d._lit("lift"))
	await d._click("lift")
	d._check("it can be picked up, and the page shuts so that one sees whom one has there", await d._until(func(): return w.droid(id)["berth"] == "held" and game.screen == null, 2.0))
	d._check("one knows whom one is carrying", Array(w.droids_carried()) == [id])
	d._check("there is a token of it in the bag, and no more than one", w.slots("me").filter(func(q): return DroidCard.is_part(q) and q["somebody"]).size() == 1)
	s = await _page(id)
	d._check("it can still be talked to", d._lit("talk"))
	await d._click("stow")
	d._check("it goes into the bag, where it is dark", await d._until(func(): return w.droid(id)["berth"] == "bagged", 2.0) and w.droid(id)["where"].contains("dark"))
	await d._wait(0.5)
	await d._click("lift")
	d._check("and out of it again", await d._until(func(): return w.droid(id)["berth"] == "held", 2.0))
	s = await _page(id)
	await d._click("lift")
	d._check("it is put down, and the token goes with it", await d._until(func(): return w.droid(id)["berth"] == "free" and w.slots("me").all(func(q): return not DroidCard.is_part(q) or not q["somebody"]), 2.0))
	d._check("a step ahead, and not in the wall (%.1f m)" % w.feet_of(id).distance_to(w.player_spot()), await d._until(func(): return w.feet_of(id).distance_to(w.player_spot()) < 2.2, 4.0))
	# into something that has a place for one: a machine has been grown on to that, and it goes to work
	var ahead: Vector3 = (game.player.look_dir() * Vector3(1, 0, 1)).normalized()
	w.show_goods(PackedStringArray(["attended till"]), w.settle(w.player_spot() + ahead * 2.2), game.player.yaw + PI, 1.0)
	await d._wait(0.5)
	d._check("there is a place for it in a till", w.show_in(id, 9.0) and w.droid(id)["berth"] == "set")
	d._check("which has a limb of its own as soon as somebody has put that together", await d._until(func(): return w.heads_ready()["standing"] > 0 and w.heads_ready()["ready"], 90.0))
	await d._until(func(): return w.heads_ready()["t"] < 0.0, 12.0)
	var long: float = w.head_tries("sale", 1)
	d._check("it does what it is asked (%.1f s)" % long, long > 1.0 and await d._until(func(): return w.heads_ready()["t"] > 0.4, 10.0))
	d._check("and has done with it when it has done it", await d._until(func(): return w.heads_ready()["t"] < 0.0, long + 10.0))
	d._check("it can be taken out again", w.show_lift(1, id) and w.droid(id)["berth"] == "held")
	await d._until(func(): return w.heads_ready()["t"] < 0.0, 14.0)
	s = await _page(id)
	await d._click("lift")
	await d._until(func(): return w.droid(id)["berth"] == "free", 2.0)
	game.shut_all()
	# a body for it, out of the bag
	var whole: int = await _one({"class": "basic", "model": 0, "grade": 4, "mine": true})
	w.droid_strip(whole, "torso", -1, false)
	await d._wait(0.3)
	var v := _loose()
	d._check("a torso comes off with everything that is on it", v.size() == 1 and _grade(whole, "torso") == -1)
	s = await _page(id)
	await d._click("spare/0", 2)
	d._check("and a head that had nothing has legs to stand on", await d._until(func(): return w.droid(id)["parts"].size() == 6 and w.droid(id)["able"]["speed"] > 0.0, 2.0))
	await d._wait(0.5)
	d._check("then it is not to be carried any more", not d._lit("lift"))
	# the talk window knows them as well
	game.shut_all()
	game.open("meet", {"id": whole, "talk": true})
	await d._until(func(): return game.screen != null and game.screen.age > 0.4, 2.0)
	d._check("the talk window has keys for them", d._lit("do_parts") and game.screen._state("lift") == 1 and game.screen._state("flirt") == -1 and game.screen._state("mend") == 0)
	await d._click("do_parts")
	d._check("and one of them opens the page", await d._until(func(): return String(game.screen.name).begins_with("droid"), 2.0))
	game.shut_all()
	for i: int in [id, whole]:
		w.tweak(i, "kill", 1.0)
	_empty_bag()
	await d._wait(0.3)


# ------------------------------------------------------------- the two houses

## A house of the one kind or the other, with somebody at the benches, and the player at its door at ten in the morning.
func _off_to(names: Array) -> Dictionary:
	var w: BloomWorld = game.world
	for n: String in names:
		var l: Dictionary = w.lot_near(n, -1)
		if l.is_empty():
			continue
		w.player_at(w.settle(l["entry"]))
		await d._until(w.player_ready, 20.0)
		await _morning()
		return l
	return {}


## Ten in the morning, or not long after: nobody is at a bench at night, and it is the clock that says when that is.
func _morning() -> void:
	var h: float = fposmod(10.0 - d._hour(), 24.0)
	if h > 0.5 and h < 22.0:
		game.world.sleep(h)
	await d._wait(0.6)


func _open(n: String, o: Dictionary) -> Screen:
	game.shut_all()
	game.open(n, o)
	await d._until(func(): return game.screen != null and String(game.screen.name).begins_with(n) and game.screen.age > 0.35, 3.0)
	return game.screen


func _works() -> void:
	var w: BloomWorld = game.world
	var back: Vector3 = w.player_spot()
	var l: Dictionary = await _off_to(["android factory", "android works"])
	if not d._check("somebody makes androids: %s" % l.get("name", "nobody"), not l.is_empty()):
		return
	var lot := Vector2i(l["town"], l["lot"])
	_empty_bag()
	w.tweak(1, "coins", 5000.0)
	for q: Array in [["left_arm", 1], ["right_leg", 0], ["torso", 2]]:
		w.part_gain(w.part_new({"class": "nandroid", "model": 0, "seat": q[0], "grade": q[1], "seed": 7})["lump"])
	var s: Screen = await _open("works", {"lot": lot})
	var best := int(s.d.get("best", 0))
	d._check("a machine finds what is in the bag (%d), the worst of it first" % s.v.size(), s.v.size() == 3 and s.v[0]["part"]["grade"] == 0)
	if not d._check("and there is somebody who can do something about it (as good as %d)" % best, best >= 3):
		return
	# ---- one of them, and thought better of
	await d._click("p0")
	await d._wait(0.2)
	await d._click("g3")
	d._check("one may say how good it is to be", await d._until(func(): return s.to == 3 and s.chosen.size() == 1 and d._lit("do"), 2.0))
	d._check("and no better than anybody here could make it", best == 5 or not d._lit("g5"))
	var had := float(s.d["coins"])
	await d._click("do")
	d._check("it goes over the counter, onto a ticket, and is paid for", await d._until(func(): return s._job.is_empty() and s.d["tickets"].size() == 1 and _loose().size() == 2, 6.0) and float(s.d["coins"]) < had)
	if s.d["tickets"].size() == 1 and not s.d["tickets"][0]["begun"]:
		await d._click("back0")
		d._check("as long as nobody has begun with it one can have it back, and the money", await d._until(func(): return s.d["tickets"].is_empty() and _loose().size() == 3 and absf(float(s.d["coins"]) - had) < 0.02, 3.0))
	else:
		d._because("somebody had begun with it at once")
	# ---- all of them, and the hours it takes
	await d._click("ill")
	await d._click("g%d" % best)
	await d._click("do")
	d._check("and all of them, one after the other", await d._until(func(): return s._job.is_empty() and s.d["tickets"].size() == 3 and _loose().is_empty(), 12.0))
	for i in 6:
		if _loose().size() == 3:
			break
		w.sleep(6.0)
		await d._wait(1.0)
		if d._lit("call"):
			await d._click("call")
	d._check("it takes them their time, and then all of it is there to be had, as good as was asked", await d._until(func(): return _loose().size() == 3 and _loose().all(func(i): return w.slots("me")[i]["grade"] == best), 4.0))
	# ---- in another colour
	await d._click("t1")
	await d._wait(0.7)
	await d._click("none")
	await d._click("p0")
	await d._click("coat7")
	await d._click("do")
	d._check("or in another colour", await d._until(func(): return s._job.is_empty() and not s.bad and s.said != "" and s.d["tickets"].size() == 1, 6.0))
	# ---- not for nothing, though
	w.tweak(1, "coins", 1.0)
	w.part_gain(w.part_new({"class": "labor", "model": 0, "seat": "left_arm", "grade": 1})["lump"])
	await d._wait(0.8)
	await d._click("t0")
	await d._click("none")
	await d._click("p0")
	d._check("not for nothing, though", await d._until(func(): return s.chosen.size() == 1 and not d._lit("do"), 2.0))
	w.tweak(1, "coins", 200000.0)
	# ---- somebody on the bench: one can look on
	var whole: int = await _one({"class": "nandroid", "model": 0, "grade": 3, "mine": true})
	w.droid_bid(whole, "follow")
	await d._wait(0.8)
	if d._check("what is on whoever is with one it finds as well", s.v.any(func(p): return p["id"] == whole)):
		# (the plate at the back of its neck)
		await _morning()
		await d._click("t2")
		await d._wait(0.8)
		var tight: float = w.droid(whole)["govern"]
		if d._check("there is a plate at the back of its neck, and somebody has a key to it: %s" % s._turns.get(false, {}).get("word", "?"), s.neck == whole and d._lit("loose")):
			await d._click("loose")
			d._check("let out, it can think about it first", await d._until(func(): return w.droid(whole)["govern"] < tight * 0.6, 2.0))
			await d._wait(0.8)
			await d._click("tight")
			await d._wait(0.2)
			d._check("nobody takes that from it at the first word", w.droid(whole)["govern"] < 0.9)
			await d._click("tight")
			d._check("but at the second, and then it could not do anything else", await d._until(func(): return w.droid(whole)["govern"] > 0.95 and w.droid(whole)["governed"].contains("anything else"), 2.0))
		await d._click("t0")
		await d._wait(0.8)
		await d._click("none")
		w.works_mend(lot, whole, "left_arm", -1, best)
		d._check("and whoever is being seen to is there to be looked at", await d._until(func(): return s._on == whole and s.d["tickets"].any(func(t): return t["whom"] == whole) and s._seen.get("id", 0) == whole, 3.0))
	# ---- the showroom
	await d._click("room")
	await d._until(func(): return game.screen != null and String(game.screen.name).begins_with("showroom") and game.screen.age > 0.35, 2.0)
	s = game.screen
	d._check("the showroom is through there, with %d in the book" % s.d.get("offers", []).size(), String(s.name).begins_with("showroom") and s.d["offers"].size() >= 40)
	for t in range(1, 6):
		await d._click("t%d" % t)
		await d._wait(0.2)
		if s.tab != t or s.pick.is_empty():
			d._check("page %d of it" % t, false)
	await d._click("t3")
	await d._click("coat3")
	await d._wait(0.4)
	d._check("whoever is chosen turns on a plinth, in the colour one asked for", s.stand.is_.contains("nandroid") and s.stand.is_.contains("\"coat\": \"3\""))
	await d._click("buy")
	if d._check("one is begun, and is somebody before there is much of them", await d._until(func(): return s._being_made().size() == 1, 3.0) and w.droid(int(s._being_made()[0]["whom"]))["parts"].size() == 1):
		var id := int(s._being_made()[0]["whom"])
		await d._wait(0.3)
		await d._click("made0")
		d._check("one can look on while they do it", await d._until(func(): return String(game.screen.name).begins_with("works") and game.screen._on == id, 3.0))
		for i in 12:
			if w.droid(id)["parts"].size() == 6 and w.droid(id)["owner"] == 1:
				break
			w.sleep(6.0)
			await d._wait(0.5)
		var whom: Dictionary = w.droid(id)
		d._check("and it is finished in its time: %s, awake, and one's own" % whom.get("name", "nobody"), whom["parts"].size() == 6 and whom["on"] and whom["owner"] == 1)
		w.tweak(id, "kill", 1.0)
	# one of those who stand there, if anybody does
	s = await _open("showroom", {"lot": lot})
	if s._those(0).is_empty():
		d._because("nobody stood on the plinths that day")
	else:
		await d._click("t0")
		await d._click("o0")
		var id := int(s.pick.get("id", 0))
		await d._click("buy")
		d._check("whoever stands there gets down, and comes along", await d._until(func(): return game.screen != null and String(game.screen.name).begins_with("droid") and game.screen.who.get("owner", 0) == 1 and game.screen.who["price"] < 0.0, 5.0))
		game.shut_all()
		w.tweak(id, "kill", 1.0)
	w.tweak(whole, "kill", 1.0)
	game.shut_all()
	_empty_bag()
	await _yard()
	w.player_at(back)
	await d._until(w.player_ready, 12.0)


## A scrap works, from the pavement down: an arm goes over the scales; one is bought in the Store for less than what is on it; somebody is left there for a fortnight and looked for on the wall
## of drums; and the desk of a machine has a lever for everything it can do, and a sentence for everything it cannot.
func _yard() -> void:
	var w: BloomWorld = game.world
	var l: Dictionary = await _off_to(["recycling centre", "reclamation yard"])
	if not d._check("somebody takes them apart: %s" % l.get("name", "nobody"), not l.is_empty()):
		return
	var lot := Vector2i(l["town"], l["lot"])
	w.tweak(1, "coins", 400.0)
	w.part_gain(w.part_new({"class": "basic", "model": 0, "seat": "left_arm", "grade": 4})["lump"])
	var s: Screen = await _open("works_intake", {"lot": lot})
	var arm: Array = s.d.get("with", []).filter(func(h): return int(h["id"]) == 0)
	if d._check("the arm in one's bag could go over the scales", arm.size() == 1):
		s._choose(arm[0])
		var purse := float(s.d["coins"])
		var bid := float(arm[0]["pays"])
		await d._click("sign")
		d._check("they buy an arm, and pay what they said (%.2f)" % bid, await d._until(func(): return _loose().is_empty() and absf(float(s.d["coins"]) - purse - bid) < 0.02, 2.0))
	s = await _open("works_store", {"lot": lot})
	var there: Array = s._those()
	if there.size() > 0 and s.board == "parts":
		s._take(there[0]["key"])
		await d._click("last")
		await d._wait(0.4)
		var asks := float(s._it().get("asks", 0.0))
		d._check("a price comes down or it does not (%.2f, and %.2f on the ticket)" % [asks, there[0]["price"]], asks <= float(there[0]["price"]) + 0.01)
		var purse := float(s.d["coins"])
		await d._click("buy")
		d._check("and what is agreed on is what is paid", await d._until(func(): return _loose().size() == 1 and absf(purse - float(s.d["coins"]) - asks) < 0.02, 2.0))
	else:
		d._because("there was nothing on the pegs that day")
	_empty_bag()
	# ---- somebody, to be kept
	var poor: int = await _one({"class": "nandroid", "model": 0, "grade": 3, "mine": true})
	var called: String = w.droid(poor)["given"]
	s = await _open("works_intake", {"lot": lot, "id": poor})
	d._check("whoever is with one can be put on the scales", s.who == poor and int(s._it().get("id", 0)) == poor)
	await d._click("howkeep")
	await d._click("tickoff")
	await d._click("sign")
	d._check("%s is left there, and one has half a ticket" % called, await d._until(func(): return s.d.get("tickets", []).any(func(t): return t.get("name", "") == called), 3.0))
	var no := 0
	for t: Dictionary in s.d.get("tickets", []):
		if t.get("name", "") == called:
			no = int(t["lot"])
	# ---- and looked for
	s = await _open("works_tally", {"lot": lot})
	s.words = called
	await d._click("turn")
	d._check("nobody is found before the wall has turned", s._search().get("found", []).is_empty() and not s._search().get("done", true))
	d._check("and then they are", await d._until(func(): return s._search().get("done", false) and s._search()["found"].any(func(f): return int(f["lot"]) == no), 60.0))
	s._open(no)
	await d._wait(0.5)
	d._check("there is a page about them, with what they cost", s.page.get("name", "") == called and float(s.page.get("costs", -1.0)) > 0.0)
	# ---- a desk
	s = await _open("works_desk", {"lot": lot, "st": "header"})
	var v: Array = s.d.get("levers", [])
	d._check("a desk has a lever for each thing it can do", v.size() >= 4)
	d._check("and says why, wherever nothing would come of it", v.all(func(q): return q["why"] == "" or String(q["why"]).ends_with(".")))
	game.shut_all()
	_empty_bag()


# ------------------------------------------------------------- from above

func _workbench() -> void:
	var w: BloomWorld = game.world
	await d._outside()
	_empty_bag()
	game.open("admin")
	await d._until(func(): return game.screen != null and game.screen.age > 0.3, 2.0)
	var s: Screen = game.screen
	await d._click("tooldroids")
	await d._wait(0.3)
	var b: DroidBench = s.droids
	d._check("those who were made have a page of their own up here, of %d kinds" % b.book.size(), s.tool == "droids" and b.book.size() == 5 and b.book.all(func(c): return c["models"].size() >= 15))
	await d._click("kind3")
	await d._click("loseleft_arm")
	await d._click("yours")
	b.set_down(w.settle(w.player_spot() + game.player.look_dir() * Vector3(4, 0, 4)))
	var id: int = s.chosen
	d._check("one is set down as one asked for it", await d._until(func(): return w.droid(id).get("class_of", "") == "labor" and Array(w.droid(id)["lacks"]) == ["left_arm"] and w.droid(id)["owner"] == 1, 3.0))
	await d._wait(0.6)
	await d._click("worseright_leg")
	d._check("a leg made worse", await d._until(func(): return _grade(id, "right_leg") == 4, 2.0))
	await d._click("offright_arm")
	d._check("an arm taken off, and it is in one's bag", await d._until(func(): return _grade(id, "right_arm") == -1 and _loose().size() == 1, 2.0))
	await d._click("dswitch")
	d._check("switched off", await d._until(func(): return not w.droid(id)["on"], 2.0))
	await d._click("dnew")
	d._check("and made as good as new, as far as there is anything of it", await d._until(func(): return w.droid(id)["on"] and _grade(id, "right_leg") == 5, 2.0))
	game.shut_all()
	await d._wait(0.3)
	game.open("person", {"id": id, "tab": 3, "above": true})
	await d._until(func(): return game.screen != null and game.screen.age > 0.35, 2.0)
	d._check("F2 has its parts, where others have a body", d._lit("whole"))
	await d._click("whole")
	d._check("and goes on from there to its own page", await d._until(func(): return String(game.screen.name).begins_with("droid"), 2.0))
	game.shut_all()
	w.tweak(id, "kill", 1.0)
	_empty_bag()
	await d._wait(0.4)
