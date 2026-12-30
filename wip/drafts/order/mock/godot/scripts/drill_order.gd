extends RefCounted
## The part of the self-test (`drill.gd`) about having something made of somebody in one of the great works: with the keys, as somebody does it who has come in from the street; and once by the people of
## the town alone. After every step the world is asked whether it has really happened, and at every step whether nothing has been said that is not so yet. (`life/mill/wishes.rs`, `life/mill/pickup.rs`)
##   `drill=order_sheet`  the green sheet: everything there is on it, for somebody whole, for somebody with no arms, for an arm out of a bag; what is over, the ticks, the plate; with the keys, and with a pad
##   `drill=order_comes`  signed; on from state to state; one hears of it; and it is fetched at the little doors
##   `drill=order_back`   thought better of before the first cut, and not after it; taken out of it again; a half that is worth nothing
##   `drill=order_town`   somebody of the town orders something and fetches it, and one has only looked on
## A world in which no capital has a great works yet makes do with the works of a town, which becomes one on paper: no wall of it is drawn. (With `BLOOM_GREAT=1` in the environment a new world has two.)
##   bin/room timeout 1500 godot --headless --path godot -- play open=works5 drill=order_sheet,order_comes seed=5 culture=2 patience=400

const STATES := ["signed", "hung", "begun", "making", "ready"]

var d: Node  # `drill.gd`
var game: Node
var h: RefCounted  # `drill_desks.gd`: how one gets there, and how one goes about on a page with the keys
var w: BloomWorld
var lot := Vector2i.ZERO


func _init(drill: Node) -> void:
	d = drill
	game = drill.game
	h = preload("res://scripts/drill_desks.gd").new(drill)


func parts() -> Array[Callable]:
	return [_order_sheet, _order_comes, _order_back, _order_town]


# ------------------------------------------------------------- getting there

func _there() -> bool:
	if lot != Vector2i.ZERO:
		return true
	# (one of the two capitals may have one of its own, walls and all)
	for n in ["great reclamation works", "great reclamation yard"]:
		if h.house.is_empty():
			h.house = game.world.lot_near(n, int(game.args.get("of", game.args.get("culture", "-1"))))
	if h.house.is_empty():
		if not await h._come():
			return false
	else:
		await _to_the_capital()
	w = h.w
	if not w.works_intake(h.lot).get("makes", false):
		w.works_becomes(h.lot, 3 if h.black else 2)
		await d._until(func(): return w.works_intake(h.lot).get("makes", false), 30.0)
	if not d._check("they make something there of whoever is brought", w.works_intake(h.lot).get("makes", false)):
		return false
	lot = h.lot
	return true


## To the door of the works of a capital, by day.
func _to_the_capital() -> void:
	h.w = game.world
	var there: Dictionary = h.house
	h.w.creative(false)
	h.w.god(true)
	h.w.live(true, h.EASY)
	h.lot = Vector2i(there["town"], there["lot"])
	h.w.player_at(there["entry"] + Vector3(0, 0.6, 0))
	await d._until(h.w.player_ready, 90.0)
	var late: float = fposmod(10.0 - d._hour(), 24.0)
	if late > 0.5 and late < 15.0:
		h.w.sleep(late)
	d._check("%s in %s is at work" % [there["name"], there["place"]], await d._until(func(): return not h.w.works_intake(h.lot).is_empty(), 90.0))
	h.black = int(h.w.works_intake(h.lot).get("house", 0)) == 1


## The green sheet, by way of the form: whoever that is stands on the scales, and one puts one's mark before the last of the four. With the keys.
func _sheet_for(id: int, steer: Callable, enter: Callable) -> Screen:
	game.shut_all()
	game.open("works_intake", {"lot": lot, "id": id})
	await d._until(func(): return game.screen != null and game.screen.age > 0.4 and game.screen._hot.size() > 6, 6.0)
	var s: Screen = game.screen
	if s == null or not await h._steer_to(s, "howmake", steer):
		return null
	await enter.call()
	await d._until(func(): return game.screen != null and String(game.screen.name) == "works_order" and game.screen.age > 0.4 and game.screen._hot.size() > 12, 6.0)
	return game.screen if game.screen != null and String(game.screen.name) == "works_order" else null


func _enter() -> void:
	d._type(KEY_ENTER)


func _lower() -> void:
	await d._joy(JOY_BUTTON_A)


func _of(s: Screen, id: String) -> Dictionary:
	for q: Dictionary in s.d.get("things", []):
		if q["id"] == id:
			return q
	return {}


# ------------------------------------------------------------- the green sheet

func _order_sheet() -> void:
	if not await _there():
		return
	await h._nothing_on_me()
	h._rich(500.0)
	var id: int = await h._mine({"class": "nandroid", "grade": 4})
	var s: Screen = await _sheet_for(id, h._arrow, _enter)
	if not d._check("with the arrows and one key one comes from the form to the green sheet", s != null):
		return
	d._check("nobody is kept for one there: that has the place of it", not w.works_intake(lot).get("makes", false) or not Array(s.d["ticks"]).is_empty())
	d._check("the one behind the counter would make something of them: %s, %s" % [s.d.get("clerk", ""), s.d.get("clerk_says", "")], s.kind != "" and s.kind == s.d.get("clerk", s.kind))
	# ---- every word at the head of it, and everything under it
	var seen := {}
	var silent := []
	for i in Array(s.d["tabs"]).size():
		if not d._check("one turns it to %s" % s.d["tabs"][i], await h._steer_to(s, "tab%d" % i, h._arrow) and await h._pressed(_enter, func(): return s.tab == i)):
			continue
		for k in s._of_the_tab().size():
			var q: Dictionary = s._of_the_tab()[k]
			await d._click("thing%d" % k)
			await d._until(func(): return s.kind == q["id"], 2.0)
			seen[q["id"]] = s.kind == q["id"] and (q["why"] != "" or s.sum.get("word", "?") == "" and float(s.sum["all"]) > 0.0 and absf(float(s.sum["all"]) - float(q["fee"])) < 0.01)
			if s._hers == "" or not s._told.has(q["id"]):
				silent.append(q["id"])
	d._check("all three-and-twenty of them are on it, each with what it costs or why not: %s" % ", ".join(seen.keys().filter(func(k): return not seen[k])), seen.size() == 23 and not seen.values().has(false))
	d._check("and to each of them they have said something, once: %s" % ", ".join(silent), silent.is_empty())
	# ---- what is over
	s._turns_to(int(_of(s, "lantern")["tab"]))
	s._choose("lantern")
	await d._wait(0.2)
	var fee := float(_of(s, "lantern")["fee"])
	d._check("a lantern takes who they are, the eyes, both arms and the wire: %s" % str(_of(s, "lantern")["takes"]), Array(_of(s, "lantern")["takes"]) == [1, 3, 9, 10, 12])
	if d._check("of what is over a shellback can be had as well", await h._steer_to(s, "overshellback", h._arrow) and await h._pressed(_enter, func(): return s.more.has("shellback"))):
		d._check("and that is on the sum: %.2f" % s.sum["all"], absf(float(s.sum["all"]) - fee - float(_of(s, "shellback")["fee"])) < 0.01)
		var minutes := float(s.d["round"])
		d._check("and makes it later by a round of %.1f minutes" % minutes, minutes > 3.0 and minutes < 40.0)
	await d._click("overbackbone")
	d._check("but there is only the one back: %s" % s.said, not s.more.has("backbone") and s.said != "")
	# ---- the ticks
	var all := float(s.sum["all"])
	await d._click("tickoff")
	await d._until(func(): return absf(float(s.sum["all"]) - all - 2.0) < 0.01, 2.0)
	d._check("off first is two coins", s.ticks["off"] and absf(float(s.sum["all"]) - all - 2.0) < 0.01)
	await d._click("tickbare")
	d._check("nothing on the plate is one", await d._until(func(): return absf(float(s.sum["all"]) - all - 3.0) < 0.01, 2.0))
	await d._click("tickbare")
	game.shut_all()
	# ---- the same with a pad in one's hands
	s = await _sheet_for(id, h._cross, _lower)
	if d._check("with a pad one comes there as well", s != null):
		var at: int = s.tab
		await d._joy(JOY_BUTTON_RIGHT_SHOULDER)
		d._check("the shoulders turn it", await d._until(func(): return s.tab != at, 2.0))
		d._check("and the lower key marks what is under the pointer", await h._steer_to(s, "tickoff", h._cross) and await h._pressed(_lower, func(): return s.ticks["off"]))
		await d._joy(JOY_BUTTON_B)
		d._check("and the right-hand one puts it away", await d._until(func(): return game.screen == null, 2.0))
	game.shut_all()
	# ---- somebody without arms, and an arm by itself
	var poor: int = await h._mine({"class": "nandroid", "grade": 4, "lose": "left_arm,right_arm"})
	var a: Dictionary = w.works_wishes(lot, poor, -1, PackedStringArray())
	var no := Array(a["things"]).filter(func(q): return q["why"] != "").map(func(q): return q["id"])
	var arms := Array(a["things"]).filter(func(q): return int(q["arms"]) > 0).map(func(q): return "%s %d" % [q["id"], q["arms"]])
	d._check("whoever has no arms cannot become what is all arm: not %s; with arms of the house %s" % [", ".join(no), ", ".join(arms)], no.has("helve") and no.has("latchkey") and no.has("roadster") and not no.has("scout") and not no.has("lodestar") and not arms.is_empty())
	await h._nothing_on_me()


# ------------------------------------------------------------- signed, and fetched

## Something is chosen on the sheet and signed for, with the keys. The number of the order; nought: nothing has come of it.
func _orders(id: int, kind: String, extra := []) -> int:
	var s: Screen = await _sheet_for(id, h._arrow, _enter)
	if not d._check("the green sheet lies there", s != null):
		return 0
	s._turns_to(int(_of(s, kind)["tab"]))
	for i in s._of_the_tab().size():
		if s._of_the_tab()[i]["id"] == kind:
			await h._steer_to(s, "thing%d" % i, h._arrow)
			await _enter()
	await d._until(func(): return s.kind == kind, 2.0)
	for k: String in extra:
		await d._click(k)
	await d._wait(0.2)
	var had: float = h._coins()
	var all := float(s.sum.get("all", 0.0))
	d._check("they can become a %s, for %.2f, ready in %s" % [kind, all, s._towards(float(_of(s, kind)["minutes"]))], s.kind == kind and s.sum.get("word", "?") == "" and all > 0.0)
	var before: Array = _mine_there()
	await h._steer_to(s, "sign", h._arrow)
	var done: bool = await h._pressed(_enter, func(): return not s._done.is_empty())
	d._check("signed, and paid beforehand: %s" % s.said, done and absf(had - h._coins() - all) < 0.02)
	var now := _mine_there().filter(func(q): return not before.any(func(b): return b["order"] == q["order"]))
	if not d._check("it is written down: %s" % str(now.map(func(q): return "%s, %s" % [q["what"], q["words"]])), now.size() == 1 + extra.filter(func(k): return k.begins_with("over")).size()):
		return 0
	d._check("and one has the half of a ticket", now[0]["half"])
	game.shut_all()
	return int(now[0]["order"])


func _mine_there() -> Array:
	return Array(w.works_orders(lot).get("orders", [])).filter(func(q): return not q.get("over", false))


func _order_comes() -> void:
	if not await _there():
		return
	await h._nothing_on_me()
	h._rich(500.0)
	var id: int = await h._mine({"class": "nandroid", "grade": 4})
	var name: String = h._name(id)
	var no: int = await _orders(id, "lantern", ["overshellback"])
	if no == 0:
		return
	# ---- on, from state to state; and nothing is said before it is so
	var said := []
	var early := false
	var up := []
	var ready := {}
	var t: float = await h._on(60.0 * 60.0, func():
		for q: Dictionary in _mine_there():
			if int(q["order"]) != no:
				continue
			var words := "%s: %s" % [q["kind"], q["words"]]
			if not said.has(words):
				said.append(words)
				d._because(words)
			if q["ready"]:
				ready[q["kind"]] = int(q["door"])
				# (behind that door it has to lie; and nobody has said so before it did)
				early = early or not Array(w.works_orders(lot)["doors"]).any(func(o): return int(o["n"]) == int(q["door"]) and o["yours"] and int(o["lamp"]) in [2, 3])
			elif int(q["no"]) != 0 and Array(w.works_orders(lot)["doors"]).any(func(o): return int(o["no"]) == int(q["no"])):
				up.append(q["kind"])
		return ready.size() == 2)
	d._check("after %.0f minutes of the house both of them lie there: %s" % [t / 60.0, str(ready)], ready.size() == 2)
	d._check("what is over was made first, and nothing was said of either before it was so", not early and up.is_empty())
	d._check("%s is somebody still, and awake in it" % name, w.droid(id).get("on", false))
	# ---- the little doors
	for go in 2:
		game.shut_all()
		game.open("works_pickup", {"lot": lot})
		await d._until(func(): return game.screen != null and game.screen.age > 0.4 and game.screen._hot.size() > 6, 6.0)
		var s: Screen = game.screen
		if not d._check("at the little doors one's halves lie there, and a green lamp is over the door", s != null and s._it().get("ready", false)):
			break
		var what: String = s._it()["kind"]
		var had: int = h._bag(func(q): return q.has("good")).size()
		d._check("one key: %s" % s.over, await h._steer_to(s, "over", h._arrow) and await h._pressed(_enter, func(): return s._going > 0.0 or game.screen == null))
		d._check("and one has the %s in one's hands" % what, await d._until(func(): w.live(true, 6.0); return h._bag(func(q): return q.has("good")).size() > had or not _mine_there().any(func(q): return q["kind"] == what and int(q["order"]) == no), 40.0))
		w.live(true, h.EASY)
	d._check("then nothing of it is left to be fetched, and the half is gone", not _mine_there().any(func(q): return int(q["order"]) == no) and Array(w.works_intake(lot)["tickets"]).filter(func(q): return q.get("name", "") == name).is_empty())
	var lamp: Array = h._bag(func(q): return q.get("good", "") == "lantern")
	d._check("a lantern is in the bag, with a number, and %s in it" % name, lamp.size() == 1 and int(lamp[0]["no"]) > 0 and lamp[0].get("awake", false))


func _order_back() -> void:
	if not await _there():
		return
	await h._nothing_on_me()
	h._rich(500.0)
	var id: int = await h._mine({"class": "nandroid", "grade": 4})
	var had: float = h._coins()
	var no: int = await _orders(id, "stick")
	if no == 0:
		return
	var c: Dictionary = h._page_of(id)
	var a: Dictionary = w.works_have_back(lot, int(c.get("lot", 0)), false)
	d._check("before the first cut they can be had back, for two coins less: %s" % a.get("word", a.get("said", "")), a.get("word", "?") == "" and absf(had - h._coins() - 2.0) < 0.02 and int(w.droid(id)["owner"]) == 1)
	await d._until(func(): return w.head_of(id) != Vector3.ZERO, 12.0)
	no = await _orders(id, "lodestar")
	if no == 0:
		return
	await h._on(60.0 * 40.0, func(): return _mine_there().any(func(q): return int(q["order"]) == no and (q["making"] or q["ready"])))
	c = h._page_of(id)
	a = w.works_have_back(lot, int(c.get("lot", 0)), false)
	d._check("after it they cannot: %s" % a.get("word", ""), a.get("word", "") != "")
	await h._on(60.0 * 50.0, func(): return _mine_there().any(func(q): return int(q["order"]) == no and q["ready"]))
	a = w.works_fetch(lot, no, false)
	d._check("it is handed over: %s" % a.get("said", a.get("word", "")), a.get("word", "?") == "")
	w.live(true, 6.0)
	var got: bool = await d._until(func(): return h._bag(func(q): return q.get("good", "") == "lodestar").size() == 1, 40.0)
	w.live(true, h.EASY)
	if d._check("a lodestar is in the bag", got):
		var thing: int = h._bag(func(q): return q.get("good", "") == "lodestar")[0]["no"]
		had = h._coins()
		a = w.works_out_of_it(lot, thing)
		d._check("and they can be taken out of it again, for %.0f: %s" % [had - h._coins(), a.get("said", a.get("word", ""))], a.get("word", "?") == "" and absf(had - h._coins() - 20.0) < 0.02)
		await h._on(60.0 * 70.0, func(): return w.droid(id).get("whole", false) or int(w.droid(id).get("owner", 0)) == 1 and w.head_of(id) != Vector3.ZERO)
		d._check("and stand there again, on a body of their own", int(w.droid(id).get("owner", 0)) == 1)
	await h._nothing_on_me()


# ------------------------------------------------------------- the people of the town, alone

func _order_town() -> void:
	if not await _there():
		return
	game.shut_all()
	var had := {}
	var ordered := false
	var fetched := false
	# (a day and a half: whoever signs in the morning fetches it at night)
	await h._on(60.0 * 60.0 * 36.0 / maxf(float(w.works_wishes(lot, 0, 0, PackedStringArray()).get("pace", 1.0)), 0.2), func():
		for o: Dictionary in w.works_orders(lot).get("doors", []):
			if int(o["lamp"]) in [2, 3] and not o["yours"]:
				had[int(o["no"])] = o["what"]
				ordered = true
		for n: int in had.keys():
			if not Array(w.works_orders(lot)["doors"]).any(func(o): return int(o["no"]) == n):
				d._because("%s has been fetched by somebody" % had[n])
				had.erase(n)
				fetched = true
		return fetched)
	d._check("somebody of the town has ordered something, and it has lain behind a door", ordered)
	d._check("and somebody has come for it", fetched)
