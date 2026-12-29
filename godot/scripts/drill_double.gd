extends RefCounted
## The part of the self-test (`drill.gd`) about somebody of whom there are two afterwards. It is done as somebody does it who has brought one of their own: at the desk the form, line by line; and then one
## stands there for as long as it takes, sees what there is to be seen, hears what is said, and goes home with whoever has come of it. After every step the world is asked whether it has really happened.
##   `drill=double_house`   where androids are made: each of the seven, once; the first at its own pace, second by second
##   `drill=double_below`   the same in a scrap works: handed in at the machine itself, piece by piece; both of them look at one until one has chosen; and the other one comes up in the hoist
##   `drill=double_half`    the lever up and down, the pad, the wire; half of it taken out from under their hands; and the rest of it, another day
##   `drill=double_kept`    the world is put away in the middle of it, and opened again; and once more when there are two
##   `drill=double_others`  the nights go by, and somebody of the town has it done with one of their own, for whom it is no game
##   `drill=double_film out=/abs/strip.png`  in a window: twelve moments of the first of them, down there (`t=` other seconds than those)
## `kinds=true,moved` only those of the seven; `fast=8` so many times as fast as life, all but the first; `culture=2` the municipal works, `culture=3` the black one.
##   bin/room timeout 1500 godot --headless --path godot -- play open=works5 drill=double_house,double_below seed=5 culture=2 patience=400

const KINDS := ["true", "gentle", "knows", "other", "voice", "part", "moved"]
const CLASS := ["nandroid", "basic", "fembot", "misc", "nandroid", "labor", "nandroid"]

var d: Node  # `drill.gd`
var game: Node
var w: BloomWorld
var desks: RefCounted
var lot := Vector2i.ZERO
var below := false  # is it a works that does it, or a house in which androids are made?
var entry := Vector3.ZERO
var heard := {}  # what has been said since it began: by whom, and the words
var steps := []  # as they are read at the desk, one after the other
var seen := {}  # how much of the second one there was to be seen, by the step
var came_on := 6  # how many parts there were to whoever has been brought


func _init(drill: Node) -> void:
	d = drill
	game = drill.game
	desks = preload("res://scripts/drill_desks.gd").new(drill)


func parts() -> Array[Callable]:
	return [_double_house, _double_below, _double_half, _double_kept, _double_others, _double_film]


# ------------------------------------------------------------- getting there

func _fast() -> float:
	return float(game.args.get("fast", "8"))


## To the door of a house in which androids are made, at ten in the morning.
func _to_the_house() -> bool:
	w = game.world
	desks.w = w
	below = false
	var l := {}
	for n in ["android factory", "android works"]:
		if l.is_empty():
			l = w.lot_near(n, int(game.args.get("of", "-1")))
	if not d._check("somebody makes androids: %s, %s" % [l.get("name", "nobody"), l.get("place", "nowhere")], not l.is_empty()):
		return false
	await _at_the_door(l)
	return true


## And to that of a scrap works.
func _to_the_works() -> bool:
	w = game.world
	desks.lot = Vector2i.ZERO
	if not await desks._come():
		return false
	below = true
	lot = desks.lot
	entry = desks.house["entry"]
	return true


func _there(down: bool) -> bool:
	return await _to_the_works() if down else await _to_the_house()


func _at_the_door(l: Dictionary) -> void:
	entry = l["entry"]
	lot = Vector2i(l["town"], l["lot"])
	w.creative(false)
	w.god(true)
	w.live(true, 1.0)
	w.player_at(w.settle(entry))
	await d._until(w.player_ready, 60.0)
	var h: float = fposmod(10.0 - d._hour(), 24.0)
	if h > 0.5 and h < 22.0:
		w.sleep(h)
	await d._wait(0.6)


## One of one's own, that has been about for some years, and goes with one.
func _mine(k: String, o := {}) -> int:
	if below:
		# (all the way down with her, to where it stands)
		await _before_it()
	else:
		w.player_at(w.settle(entry))
		await d._until(w.player_ready, 30.0)
	var id: int = await desks._mine({"class": CLASS[KINDS.find(k)], "model": 0, "grade": 3, "worn": 2.0}.merged(o, true))
	await d._until(func(): return w.droid(id).get("in_sight", false), 6.0)
	# (there are makes that have one arm, or none)
	came_on = _parts(id)
	return id


## Before the desk of it, down there. (Whoever has the world in hand just now says nothing about it: then one asks again.)
func _before_it() -> bool:
	for go in 4:
		await d._until(func(): return not w.works_desk(lot, "copyist").is_empty(), 10.0)
		if await desks._before("copyist"):
			return true
	return false


# ------------------------------------------------------------- what is known of it

## What is written down in that house about whoever it is.
func _of(id: int) -> Dictionary:
	for q: Dictionary in w.copy_state(lot):
		if int(q["of"]) == id:
			return q
	return {}


func _gone(id: int) -> int:
	return Array(_of(id).get("beads", [])).filter(func(b): return b["gone"]).size()


func _name(id: int) -> String:
	return w.person(id).get("name", "nobody")


func _parts(id: int) -> int:
	return Array(w.droid(id).get("parts", {}).values()).filter(func(q): return q is Dictionary).size()


## Somebody, in one line, for whoever reads this.
func _how(id: int) -> String:
	var q: Dictionary = w.droid(id)
	return "%s: %s, %s, %s, %s" % [_name(id), "awake" if q.get("on", false) else "dark", q.get("whose", "?"), "%d parts" % _parts(id), q.get("where", "?")]


## Whoever says something near by has it over their head: it is read off there. And what the desk says, and how much there is to be seen.
func _listens(id: int) -> void:
	var here: Vector3 = w.head_of(id)
	for l: Dictionary in game.hud._bubbles:
		# (there are others in that house as well, and they have a good deal to say to one another)
		var who := int(l["who"])
		if who == id or here != Vector3.ZERO and w.head_of(who).distance_to(here) < 3.4:
			heard["%s: %s" % [_name(who) if who > 0 else "a box on the wall", l["text"]]] = who
	var q := _of(id)
	if q.is_empty() or q["waits"]:
		return
	if steps.is_empty() or steps.back() != q["words"]:
		steps.append(q["words"])
	var s: Dictionary = w.works_second(lot)
	if not s.is_empty():
		seen[q["words"]] = [s["pieces"], s["home"], snappedf(s["paint"], 0.1), s["theirs"]]


## Until that is so, with one's ears open. How long it has taken, seconds; below nought: it never came to that.
func _until(id: int, f: Callable, secs: float) -> float:
	var t := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t < secs * 1000.0:
		_listens(id)
		if f.call():
			return (Time.get_ticks_msec() - t) * 0.001
		await game.get_tree().process_frame
	return -1.0


# ------------------------------------------------------------- the form

## The page on which it is written down, from wherever one comes to it in that house. Null: it does not open.
func _page() -> Screen:
	game.shut_all()
	if below:
		var s: Screen = null
		for go in 3:
			if s == null and await _before_it():
				s = await desks._page("copyist")
		if s == null:
			return null
		await d._click("form")
	else:
		game.open("works", {"lot": lot})
		await d._until(func(): return game.screen != null and String(game.screen.name) == "works" and game.screen.age > 0.35, 3.0)
		await d._click("t3")
	if not await d._until(func(): return game.screen != null and String(game.screen.name) == "another" and game.screen.age > 0.35, 4.0):
		return null
	if game.screen.under.get("over", false):
		# (the last one is on it still)
		await d._click("again")
		await d._wait(0.5)
	return game.screen


## Whose, what, how, and what it costs; she is asked, and it is signed. False: nothing has come of it.
func _signs(id: int, k: String, o := {}) -> bool:
	var s := await _page()
	if not d._check("%s: the form lies there" % k, s != null):
		return false
	var no: int = s.necks.find_custom(func(q): return int(q["id"]) == id)
	if not d._check("%s: %s can be put on it" % [k, _name(id)], no >= 0):
		return false
	if s.id != id:
		await d._click("whose%d" % no)
	await d._click("kind%d" % KINDS.find(k))
	if k == "part":
		await d._click("n%d" % int(o.get("notch", 2)))
	elif k == "other" and o.has("mine"):
		await d._click("mine")
	elif o.has("rest"):
		await d._click("mint2")
	elif k != "moved" and k != "other":
		await d._click("mint%d" % int(o.get("mint", 0)))
	if not d._check("%s: that is what is written there now: %s" % [k, _offer(s)], s.kind == k and s.id == id and not s._offer().is_empty()):
		return false
	if o.get("ask", true):
		await d._click("ask")
		d._check("%s: nobody has to ask %s, and there is an answer: %s" % [k, _name(id), s.answer], s.answer != "" and s.asked)
	await d._click("told%d" % (KINDS.find(k) % 3))
	var had: float = desks._coins()
	var costs := _price(s)
	await d._click("sign")
	await d._wait(0.25)
	await d._click("sign")
	var ok: bool = await d._until(func(): return not _of(id).is_empty(), 3.0)
	d._check("%s: it is signed, and it has cost what stood there: %.2f of %.2f (%s)" % [k, had - desks._coins(), costs, s.said], ok and absf(had - desks._coins() - costs) < 0.02)
	if ok:
		var f: Array = _of(id)["form"]
		d._check("%s: five lines: %s" % [k, "; ".join(f.map(func(l): return "%s: %s" % [l[0], l[1]]))], f.size() == 5)
	return ok


func _offer(s: Screen) -> String:
	var o: Dictionary = s._offer()
	return "%s, %.0f as it is and %.0f as it was, %.0f seconds%s" % [o.get("name", "nothing"), o.get("price", 0.0), o.get("mint", 0.0), o.get("secs", 0.0), "; and as far as each notch %s" % [o.get("steps", [])] if o.get("kind", "") == "part" else ""]


func _price(s: Screen) -> float:
	var o: Dictionary = s._offer()
	if s.kind == "true" and s.rest and int(o["rest"]) > 0:
		return o["rest_price"]
	if s.kind == "other" and s.into >= 0:
		return s.brought.filter(func(h): return int(h["slot"]) == s.into)[0]["price"]
	return s._asked_for(o)


## Until somebody has begun with it. One goes and stands where one can see it.
func _begins(id: int, k: String) -> bool:
	heard.clear()
	steps.clear()
	seen.clear()
	var from: float = desks._clock()
	w.live(true, 2.0 if below else 4.0)
	if below:
		d._check("%s: she is on the cup that goes in there: %s" % [k, _of(id).get("way", "nothing is written down")], _of(id).get("way", "") != "" or not _of(id).get("waits", true))
	var ok: bool = await _until(id, func(): return not _of(id).get("waits", true), 200.0 if below else 60.0) >= 0.0
	# (down there somebody else may be before her: the house has its own made a second time as well, and it takes three minutes with everybody. It is the clock of the works that counts; on a
	# busy machine there is little in a second)
	for go in 12:
		if ok or not below or desks._clock() - from > 420.0:
			break
		w.live(true, 4.0)
		ok = await _until(id, func(): return not _of(id).get("waits", true), 60.0) >= 0.0
	if not ok and not below:
		# (there are houses with one pair of hands in them, and those come in when they come in. One sleeps on it, a quarter of an hour at a time)
		d._because("it is %s, %s, and it says: %s Near by: %s" % [game.hud.me.get("date", "some day"), game.hud.me.get("time", "some time"), _of(id).get("why", ""), ", ".join(w.faces(30.0).map(func(f): return "%s, %s" % [f.get("name", f["id"]), f["doing"]]))])
		for go in 200:
			if not _of(id).get("waits", true):
				break
			w.sleep(0.25)
			await d._wait(0.1)
		ok = not _of(id).get("waits", true)
	w.live(true, 1.0)
	d._check("%s: it has begun (%s at the lever), %.1f hours after it was signed%s" % [k, _of(id).get("hands", "") if _of(id).get("hands", "") != "" else "nobody", (desks._clock() - from) / 60.0, "" if ok else ". It says: %s %s" % [_of(id).get("why", ""), _of(id).get("way", "")]], ok)
	if ok:
		game.shut_all()
		await _goes_and_looks(id)
	return ok


## Before it, with one's eyes on whoever is being held there.
func _goes_and_looks(id: int) -> void:
	if below:
		await _before_it()
	else:
		var h: Vector3 = w.head_of(id)
		if h != Vector3.ZERO:
			var out: Vector3 = (entry - h) * Vector3(1, 0, 1)
			w.player_at(w.settle(h + out.normalized() * 1.8 + Vector3(0, 0.3, 0)))
			await d._until(w.player_ready, 20.0)
			game.player.look_at_point(h)


# ------------------------------------------------------------- one of the seven

## The whole way with one of them. Whoever has come of it: the first, and the second.
func _whole_way(k: String, own_pace: bool, o := {}) -> Array:
	var id := await _mine(k)
	if not await _signs(id, k, o) or not await _begins(id, k):
		return [id, 0]
	var q := _of(id)
	var long := float(q["long"])
	# ---- at its own pace a second of it is a second
	if own_pace:
		var a := float(_of(id)["t"])
		var t := Time.get_ticks_msec()
		await _until(id, func(): return false, 12.0)
		var real := (Time.get_ticks_msec() - t) * 0.001
		var by := float(_of(id)["t"]) - a
		d._check("%s: in %.1f seconds it has got on by %.1f; all of it is %.0f" % [k, real, by, long], absf(by - real) < 2.5)
	else:
		w.live(true, _fast())
	# ---- it is done, step by step
	var took := await _until(id, func(): return _of(id).get("opened", false) or _of(id).get("over", true), long * 1.6 + 60.0)
	q = _of(id)
	var it := int(q.get("copy", 0))
	if k == "voice":
		d._check("%s: nine sentences, and nobody over there" % k, it == 0)
	else:
		d._check("%s: %s has opened its eyes, after %.0f seconds" % [k, q.get("second", "nobody"), float(q.get("t", 0.0))], took >= 0.0 and it > 0 and w.droid(it).get("on", false))
	await _until(id, func(): return _of(id).is_empty() or _of(id)["over"], 90.0)
	q = _of(id) if not _of(id).is_empty() else q
	d._check("%s: there were %d steps to it: %s" % [k, steps.size(), "; ".join(steps)], steps.size() >= 3)
	_what_was_said(k, id, it)
	_what_was_seen(k)
	_what_is_on_the_wire(k, q)
	w.live(true, 1.0)
	# (somebody at the lever may have had an idea of their own, and have turned them round in the dark: then it is the other one who has her ticket, and her feet)
	if it > 0 and k != "moved" and _name(id).contains("/") and not _name(it).contains("/"):
		d._because("whoever had the lever has turned them round in the dark: %s has the ticket now, and she is %s" % [_name(it), _name(id)])
		return [it, id]
	return [id, it]


func _what_was_said(k: String, id: int, it: int) -> void:
	var by := {}
	for l: String in heard:
		var who := int(heard[l])
		by[who] = by.get(who, 0) + 1
	d._check("%s: %d lines were to be heard over there: %d hers, %d of the other one, and %d of those round it" % [k, heard.size(), by.get(id, 0), by.get(it, 0) if it > 0 else 0, heard.size() - by.get(id, 0) - (by.get(it, 0) if it > 0 else 0)], by.get(id, 0) > 0 and (it == 0 or k == "moved" or by.get(it, 0) > 0))
	for l: String in heard:
		d._because(l)


func _what_was_seen(k: String) -> void:
	var v := []
	for n: String in seen:
		v.append("%s: %d pieces, %d of them at home, paint %.1f%s" % [n, seen[n][0], seen[n][1], seen[n][2], ", and it is themselves" if seen[n][3] else ""])
	if k == "voice":
		return
	d._check("%s: there was more of the other one from step to step: %s" % [k, "; ".join(v)], seen.size() >= 3 and seen.values().any(func(q): return q[1] >= 4))


func _what_is_on_the_wire(k: String, q: Dictionary) -> void:
	var beads: Array = q.get("beads", [])
	var gone := beads.filter(func(b): return b["gone"])
	var cut := beads.filter(func(b): return b["cut"])
	d._check("%s: %d of %d have gone over, %d were cut out, %d are lost" % [k, gone.size(), beads.size(), cut.size(), beads.filter(func(b): return b["lost"]).size()], beads.size() == 11 and gone.size() > 0 and (cut.size() > 0) == (k == "gentle"))
	if k == "true":
		for b: Dictionary in beads:
			d._because("%s: %s%s" % [b["ago"], b["text"], " (somebody's face goes with it)" if int(b["face"]) > 1 else ""])


## They are up again, or out of the frames: whoever has come of it is somebody, is one's own, and is where one is.
func _is_somebody(k: String, id: int, it: int, o := {}) -> void:
	if below:
		game.shut_all()
		if it > 0:
			# ---- they sit there, and there is no menu: whichever one takes is the answer. (Whoever has been moved sits there by herself)
			d._check("%s: %s" % [k, "she sits there by herself, and looks at one" if k == "moved" else "both of them sit there and look at one"], await d._until(func(): return _of(id).get("stays", false) or _of(it).get("stays", false), 12.0))
		if it > 0 and k != "moved":
			var why := await _takes(it)
			d._check("%s: one takes %s out of there%s" % [k, _name(it), "" if why == "" else " (%s)" % why], await d._until(func(): return w.droid(it)["berth"] == "held", 3.0))
		# ---- and whoever is left there comes up by themselves
		await _comes_up(k, it if k == "moved" else id)
	var a: Dictionary = w.droid(id)
	if k == "moved":
		d._check("%s: %s has her name, her feet, and is one's own" % [k, _how(it)], w.droid(it)["on"] and _parts(it) == came_on and int(w.droid(it)["owner"]) == 1 and not _name(it).contains("/"))
		d._check("%s: and she is nobody's, and dark: %s" % [k, _how(id)], not a["on"] and int(a["owner"]) != 1 and _name(id).ends_with("/1"))
		return
	d._check("%s: she has what she came on: %s" % [k, _how(id)], a["on"] and _parts(id) == came_on and int(a["owner"]) == 1)
	if k == "voice":
		var n: int = d._slot("voice box")
		d._check("%s: there is a box in one's bag" % k, n >= 0)
		if n >= 0:
			game.open("bag")
			await d._until(func(): return game.screen != null and game.screen.age > 0.35, 3.0)
			await d._click("me/%d" % n, 2)
			await d._wait(0.6)
			d._because("it says: %s" % "; ".join(game.hud.notes.lines.slice(-2).map(func(l): return str(l))) if "lines" in game.hud.notes else "it has been used")
			game.shut_all()
		return
	var b: Dictionary = w.droid(it)
	d._check("%s: and there is another one: %s" % [k, _how(it)], b["on"] and int(b["owner"]) == 1 and _parts(it) == 1 and _name(it) == _name(id) + "/2" or b["on"] and _name(it).begins_with(_name(id)))
	match k:
		"true", "gentle":
			d._check("%s: %s" % [k, "as she is, so good and no better" if int(o.get("mint", 0)) == 0 else "as she was on the first day"], int(b["parts"]["head"]["grade"]) == (int(a["parts"]["head"]["grade"]) if int(o.get("mint", 0)) == 0 else 5) or b["parts"]["head"]["grade"] < 5)
		"knows":
			d._check("%s: it does what it is told (%.2f)" % [k, b["govern"]], b["govern"] > 0.9)
		"other":
			d._check("%s: a %s, and she is a %s" % [k, b["parts"]["head"]["model"], a["parts"]["head"]["model"]], b["parts"]["head"]["model"] != a["parts"]["head"]["model"])
		"part":
			d._check("%s: as far as was asked: %s" % [k, b["parts"]["head"]["grade_name"]], int(b["parts"]["head"]["grade"]) <= int(o.get("notch", 2)))


## It is a long way up from there: one waits in the hall, and sleeps on it.
func _comes_up(k: String, whole: int) -> void:
	w.player_at(entry + Vector3(0, 0.6, 0))
	await d._until(w.player_ready, 60.0)
	var from: float = desks._clock()
	for go in 12:
		if _parts(whole) == came_on:
			break
		w.sleep(1.0)
		await d._wait(1.0)
	d._check("%s: %s has come up again, %.1f hours later, and has what she came on: %s" % [k, _name(whole), (desks._clock() - from) / 60.0, _how(whole)], _parts(whole) == came_on and w.droid(whole)["on"])
	await d._wait(1.0)


## Out with them into the street: she walks, and the other one goes under one's arm, and is set down there. Two people, whom one can talk to.
func _into_the_street(k: String, id: int, it: int) -> void:
	game.shut_all()
	if it == 0:
		return
	var head := it if _parts(it) == 1 else id
	var walks := id if head == it else it
	if k == "moved":
		# (the old one is the property of the house, and has gone the way that is meant for her)
		head = 0
	var at: Vector3 = w.feet_of(head)
	if at == Vector3.ZERO:
		at = w.head_of(head)
	if head > 0 and at != Vector3.ZERO and _parts(head) == 1 and w.droid(head)["berth"] != "held":
		w.player_at(w.settle(at + (entry - at).normalized() * 0.9 + Vector3(0, 0.4, 0)))
		await d._until(w.player_ready, 20.0)
		var why: String = await _takes(head)
		d._check("%s: %s is taken up%s" % [k, _name(head), "" if why == "" else " (%s)" % why], await d._until(func(): return w.droid(head)["berth"] == "held", 3.0))
	w.droid_bid(walks, "follow")
	w.player_at(w.settle(entry))
	await d._until(w.player_ready, 20.0)
	await d._outside()
	if head > 0 and w.droid(head)["berth"] == "held":
		w.droid_down(head)
		d._check("%s: and is set down in the street" % k, await d._until(func(): return w.droid(head)["berth"] == "free" and w.feet_of(head).distance_to(w.player_spot()) < 4.0, 4.0))
	d._check("%s: %s has come along on her own feet" % [k, _name(walks)], await d._until(func(): return w.feet_of(walks) != Vector3.ZERO and w.feet_of(walks).distance_to(w.player_spot()) < 9.0, 25.0))
	var two: Array = [w.person(id), w.person(it)]
	d._check("%s: they are two in the books: %s, %s" % [k, two[0].get("name", "?"), two[1].get("name", "?")], id != it and two[0].get("name", "") != two[1].get("name", "") and two.all(func(q): return not q.is_empty()))
	for i: int in [head, walks]:
		if i > 0 and w.droid(i)["on"]:
			game.meet(i)
			var there: bool = await d._until(func(): return game.screen != null and game.screen.age > 0.4, 4.0)
			d._check("%s: one can talk with %s" % [k, _name(i)], there)
			game.shut_all()
			await d._wait(0.3)


## Up with a head into one's hands, from wherever one can get at it. Why not, if nobody can.
func _takes(id: int, beside := 0) -> String:
	var why := ""
	var at: Vector3 = w.head_of(id)
	for other: int in [id, beside]:
		if at == Vector3.ZERO and other != 0:
			at = w.head_of(other) if other != id else w.feet_of(id)
	if at == Vector3.ZERO:
		return "nobody can say where that is"
	for go in 12:
		var off := Vector3(sin(go * 0.9), 0.0, cos(go * 0.9)) * (0.8 + 0.1 * (go / 4))
		w.player_at(w.settle(at + off + Vector3(0, 0.2, 0)))
		await d._until(w.player_ready, 20.0)
		await d._wait(0.15)
		why = w.droid_lift(id)
		if why == "":
			return ""
	return why


func _done_with(v: Array) -> void:
	for id: int in v:
		if id > 1 and not w.droid(id).is_empty():
			w.tweak(id, "kill", 1.0)
	await d._wait(0.3)


func _which() -> Array:
	return Array(String(game.args.get("kinds", ",".join(KINDS))).split(",")).filter(func(k): return k in KINDS)


func _all_of_them() -> void:
	w.tweak(1, "coins", 20000.0)
	for k: String in _which():
		var o := {"mint": 1} if k == "gentle" else {}
		var two := await _whole_way(k, k == "true" and not game.args.has("fast"), o)
		if _of(two[0]).get("waits", false):
			# (she is in a cup before it, and that one is not to be made off with: the others would find nobody at the desk who has time for them)
			return
		if two[1] > 0 or k == "voice":
			await _is_somebody(k, two[0], two[1], o)
			await _into_the_street(k, two[0], two[1])
		await _done_with(two)


func _double_house() -> void:
	if await _to_the_house():
		await _all_of_them()


func _double_below() -> void:
	if await _to_the_works():
		await _all_of_them()


# ------------------------------------------------------------- whoever stands there has their hands free

func _double_half() -> void:
	for down in [false, true]:
		if not await _there(down):
			continue
		w.tweak(1, "coins", 20000.0)
		var where := "in the works" if down else "in the frames"
		var id := await _mine("true")
		if not await _signs(id, "true", {"ask": false}) or not await _begins(id, "true"):
			continue
		var s := await _page()
		if not d._check("%s: the page shows how far it is" % where, s != null and not s.under.is_empty()):
			continue
		# ---- the lever
		await d._click("lever")
		await d._until(func(): return _of(id)["stopped"], 3.0)
		await d._wait(0.8)
		var t := float(_of(id)["t"])
		await d._wait(3.0)
		d._check("%s: with the lever up nothing goes on (%.1f, %.1f), and she is awake" % [where, t, float(_of(id)["t"])], _of(id)["stopped"] and absf(float(_of(id)["t"]) - t) < 0.6 and w.droid(id)["on"])
		await d._click("lever")
		d._check("%s: and with the lever down it does" % where, await d._until(func(): return float(_of(id)["t"]) > t + 1.0, 8.0))
		# ---- the pad
		await d._click("do_pad")
		d._check("%s: a pad is opened, and she says: %s" % [where, s.said], await d._until(func(): return _of(id)["pad"], 3.0) and s.said.length() > 6 and not s.bad)
		await d._click("do_pad")
		d._check("%s: it opens once" % where, not d._lit("do_pad"))
		if down:
			await d._click("do_turn")
			d._check("%s: the table is to go round when it is over: %s" % [where, s.said], await d._until(func(): return _of(id)["turn"], 3.0))
		# ---- the wire, as soon as there is something on it
		w.live(true, _fast())
		await _until(id, func(): return _gone(id) >= 2 or _of(id)["opened"], 240.0)
		w.live(true, 1.0)
		await d._click("do_wire")
		d._check("%s: one can put a finger on the wire: %s" % [where, s.said], s.said != "" and not s.bad)
		# ---- and half of it is taken out from under their hands
		await _until(id, func(): return _gone(id) >= 4 or _of(id)["opened"], 60.0)
		var it := int(_of(id)["copy"])
		game.shut_all()
		var why: String = await _takes(it, id)
		# (it is written down in the books of the house a moment later whose it is now)
		var got: bool = await d._until(func(): return w.droid(it).get("berth", "") == "held", 3.0) and await d._until(func(): return int(w.droid(it)["owner"]) == 1, 10.0)
		d._check("%s: the other one can be taken out of there with what it has got: %s (%s)" % [where, _how(it), why], got and not w.droid(it)["on"])
		if not got:
			await _done_with([id, it])
			continue
		if down:
			await _comes_up(where, id)
			w.droid_down(it)
			await _done_with([id, it])
			continue
		d._check("%s: and she has what she came on again: %s" % [where, _how(id)], await d._until(func(): return _parts(id) == came_on and w.droid(id)["on"], 60.0))
		# ---- and the rest of it, another day
		w.droid_bid(id, "follow")
		w.player_at(w.settle(entry))
		await d._until(w.player_ready, 20.0)
		await d._until(func(): return _of(id).is_empty(), 100.0)
		await d._until(func(): return w.feet_of(id).distance_to(w.player_spot()) < 8.0, 20.0)
		var n: int = _parts(it)
		if await _signs(id, "true", {"rest": true, "ask": false}) and await _begins(id, "true"):
			w.live(true, _fast())
			await _until(id, func(): return _of(id).is_empty() or _of(id)["over"], 120.0)
			w.live(true, 1.0)
			d._check("the rest of it has gone over, and it is awake, and the same one: %s" % _how(it), w.droid(it)["on"] and _parts(it) == n and _name(it) == _name(id) + "/2")
		await _done_with([id, it])


# ------------------------------------------------------------- put away, and opened again

## Away with the world, and out with it again.
func _again() -> bool:
	game.shut_all()
	await d._until(func(): return not game._keeping, 60.0)
	game.folder = Worlds.free_name("Two of them")
	var shelf: String = game.folder
	var wrong: String = await game.keep(true)
	var old := w.get_instance_id()
	w = null
	desks.w = null
	game.resume(shelf)
	var ok: bool = await d._until(func(): return game.playing and game.world.get_instance_id() != old, 300.0)
	d._check("the world is put away and opened again%s" % ("" if wrong == "" else ": " + wrong), wrong == "" and ok)
	w = game.world
	desks.w = w
	w.god(true)
	await d._until(w.player_ready, 60.0)
	game.folder = d._shelf
	Worlds.remove(shelf)
	return ok and wrong == ""


func _double_kept() -> void:
	for down in [false, true]:
		if not await _there(down):
			continue
		w.tweak(1, "coins", 20000.0)
		var where := "in the works" if down else "in the frames"
		var id := await _mine("true")
		if not await _signs(id, "true", {"ask": false}) or not await _begins(id, "true"):
			continue
		w.live(true, _fast())
		await _until(id, func(): return _gone(id) >= 4 or _of(id)["opened"], 240.0)
		w.live(false, 1.0)
		var was := _of(id)
		var it := int(was["copy"])
		var before := [_gone(id), _name(id), _name(it), was["beads"].map(func(b): return b["text"])]
		if not await _again():
			return
		var now := _of(id)
		d._check("%s: it goes on from where it was: %d of eleven, and %d now" % [where, before[0], _gone(id)], not now.is_empty() and _gone(id) >= int(before[0]) and int(now["copy"]) == it and now["beads"].map(func(b): return b["text"]) == before[3])
		w.live(true, _fast())
		await _until(id, func(): return _of(id).get("over", true), 240.0)
		w.live(true, 1.0)
		d._check("%s: and comes to its end: %s; %s" % [where, _how(id), _how(it)], w.droid(it)["on"] and w.droid(id)["on"])
		await _is_somebody("true", id, it)
		# ---- and now that there are two
		var two := [_how(id), _how(it), w.person(id).get("tags", ""), w.person(it).get("tags", "")]
		if not await _again():
			return
		d._check("%s: two of them, as they were: %s; %s" % [where, _how(id), _how(it)], [_name(id), _name(it)] == [before[1], before[2]] and w.droid(id)["on"] and w.droid(it)["on"] and int(w.droid(it)["owner"]) == 1)
		d._because("before: %s; %s" % [two[0], two[1]])
		await _done_with([id, it])


# ------------------------------------------------------------- somebody of the town

func _double_others() -> void:
	if not await _to_the_house():
		return
	var town := lot.x
	var said := {}
	var days := 0.0
	var from: float = desks._clock()
	var most := float(game.args.get("nights", "40"))
	while days < most:
		w.sleep(6.0)
		await d._wait(0.4)
		days = (desks._clock() - from) / 1440.0
		for q: Dictionary in w.copies_about(town):
			var k := "%d" % int(q["no"])
			var line := "%s, for %s (%s), %s: %s%s" % [q["first"], q["who"], q["name"], q["where"], q["words"], "; and there is " + String(q["second"]) if q["opened"] else ""]
			if said.get(k, "") != line:
				said[k] = line
				d._because("after %.1f days: %s" % [days, line])
	d._check("in %.0f nights %d of the town have had it done with one of their own, and nobody has asked them to" % [days, said.size()], said.size() > 0)


# ------------------------------------------------------------- to be looked at

## Moments of it on one sheet, from where one stands who has brought her: less than two metres from the two of them, and as large the one as the other. Every frame is a twentieth of a second, however long
## it takes to draw (`SHOT_FPS=20`).
##   `kinds=true class=nandroid`  what is done, and with whom. Several (`kinds=true,part class=nandroid,fembot`): one after the other, the first with the first, each on a sheet of their own
##   `t=40,52,64`                 at which seconds of it (without that: [constant MOMENTS])
##   `from=1.4:0:0:62,1.8:0:0.2:52`  from where: so many metres before them, so far to the side, so much higher than their eyes, and how wide one's own are open. The sheet is made from the first of these
##   `into=/abs/folder`           and every picture by itself, to choose from
func _double_film() -> void:
	if DisplayServer.get_name() == "headless":
		d._because("without a window there is nothing to be looked at")
		return
	# (nobody looks before it has begun)
	game.get_viewport().disable_3d = true
	if not await _to_the_works():
		return
	w.tweak(1, "coins", 200000.0)
	var out := String(game.args.get("out", "/tmp/double.png"))
	var works: GDScript = preload("res://scripts/studio_works.gd")
	var what: Array = _which() if game.args.has("kinds") else ["true"]
	var whom := Array(String(game.args.get("class", "")).split(",", false))
	for n in maxi(whom.size(), what.size()):
		var k: String = what[mini(n, what.size() - 1)]
		var c: String = CLASS[KINDS.find(k)] if whom.is_empty() else whom[mini(n, whom.size() - 1)]
		var name := "%s_%s" % [k, c]
		var pics := await _pictures(k, c, name)
		d._check("there is a sheet with %d moments of it: %s" % [pics.size(), name], not pics.is_empty())
		if not pics.is_empty():
			works.sheet_of(pics, 1, int(game.args.get("cols", "3"))).save_png(out if n == 0 else "%s_%s.png" % [out.get_basename(), name])


## What there is to be seen on such a sheet: so many seconds into which of the steps, or when that one is over. (How long each of them takes is not the same twice.)
const MOMENTS := [["There is a lamp behind", 5.0], ["Something comes up", 4.0], ["Something comes up", 99.0], ["It has eyes", 6.0], ["It has eyes", 99.0], ["Wherever something is bolted", 8.0], ["A card is held up", 5.0],
	["It is given hair", 6.0], ["It is given hair", 99.0], ["It is painted", 6.0], ["There is a wire", 12.0], ["It has opened its eyes", 4.0]]


## Somebody of that class, and a picture at each of those moments.
func _pictures(k: String, kind_of: String, name: String) -> Array:
	w.live(true, 1.0)
	game.get_viewport().disable_3d = true
	var id := await _mine(k, {"class": kind_of, "worn": 0.0, "grade": 4})
	if not await _signs(id, k, {"ask": false, "notch": 3}) or not await _begins(id, k):
		return []
	game.shut_all()
	return await _looks_on(id, name)


func _looks_on(id: int, name: String) -> Array:
	var wide: float = Prefs.v["fov"]
	game.hud.visible = false
	# (whatever one has in one's hand is not what one has come to see)
	game.player.hand.scale = Vector3.ONE * 0.001
	w.live(false, 1.0)
	# (she sits a metre to the left of the middle, and the other one a metre to the right)
	var room: Dictionary = {}
	for e: Dictionary in w.exhibits():
		if String(e["name"]).get_slice("/", 0) == "copyist":
			room = e
	var way: Vector3 = room["size"].normalized()
	var mid: Vector3 = room["at"] + way * 0.45 + Vector3(0, 1.65, 0)
	var stands: Array = Array(String(game.args.get("from", "1.4:0:0:62")).split(",")).map(func(q): return Array(q.split_floats(":")))
	var times: Array = Array(String(game.args.get("t", "")).split(",", false)).map(func(q): return float(q))
	var into := String(game.args.get("into", ""))
	var pics := []
	var had := {}  # which of the moments have been
	var begun := {}  # at which second which step began
	while true:
		var q := _of(id)
		if q.is_empty() or q["over"]:
			break
		var t := float(q["t"])
		var step: String = q["words"]
		if not begun.has(step):
			begun[step] = t
		# ---- is this one of them?
		var now := false
		for i in (MOMENTS.size() if times.is_empty() else times.size()):
			if had.has(i) or not times.is_empty() and t < times[i]:
				continue
			if times.is_empty():
				var its := Array(begun.keys()).filter(func(n): return n.begins_with(MOMENTS[i][0]))
				if its.is_empty() or its[0] == step and t - begun[step] < MOMENTS[i][1]:
					continue
			had[i] = true
			now = true
		for n in (stands.size() if now else 0):
			var img := await _picture(mid + way * stands[n][0] + way.cross(Vector3.UP).normalized() * stands[n][1] + Vector3(0, stands[n][2], 0), mid, stands[n][3])
			if n == 0:
				pics.append(img)
				d._because("a picture at %.1f s (%.1f of this step): %s; %s" % [t, t - float(begun[step]), step, w.works_second(lot)])
			if into != "":
				DirAccess.make_dir_recursive_absolute(into)
				img.save_png("%s/%s_%05.1f_%d.png" % [into, name, t, n])
		# (nothing is drawn on the way from the one to the next)
		RenderingServer.render_loop_enabled = false
		_stands_there(mid + way * stands[0][0], mid)
		w.live_on(0.2)
		_listens(id)
		await game.get_tree().process_frame
	RenderingServer.render_loop_enabled = true
	Prefs.v["fov"] = wide
	game.player.hand.scale = Vector3.ONE
	for l: String in heard:
		d._because(l)
	game.hud.visible = true
	w.live(true, 1.0)
	await _done_with([id, int(_of(id).get("copy", 0))])
	return pics


func _stands_there(from: Vector3, to: Vector3) -> void:
	preload("res://scripts/studio_tour.gd")._stand(game, from, to)


## What one sees from there, with one's eyes so wide open.
func _picture(from: Vector3, to: Vector3, fov: float) -> Image:
	var eye: Viewport = game.get_viewport()
	Prefs.v["fov"] = fov
	RenderingServer.render_loop_enabled = true
	eye.disable_3d = false
	for i in 4:
		_stands_there(from, to)
		game.player.cam.fov = fov
		await game.get_tree().process_frame
	await RenderingServer.frame_post_draw
	var img := eye.get_texture().get_image()
	eye.disable_3d = true
	return img
