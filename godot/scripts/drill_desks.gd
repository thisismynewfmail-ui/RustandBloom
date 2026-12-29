extends RefCounted
## The part of the self-test (`drill.gd`) about everything one can do in a scrap works with a page before one. It is done as somebody does it who has come in from the street: they stand there, look
## at the thing, press the key for it, and then whatever is on the page; and after every step the world is asked whether it has really happened: the money, who is where, what is in the bag, and what
## the ledger says. A line for each.
##   `drill=mill_door`     in at the front on one's own feet, to both counters; and every page shuts again, and gives the mouse back
##   `drill=mill_map`      the map has the floors on it that one has been on, and the handbook what one can do there; and what one looks at in the hall and on the stairs has a name
##   `drill=mill_keeper`   whoever stands behind the scales, or in the shop, is spoken to, and to trade with them is to have their page
##   `drill=mill_scales`   the Intake: sold, traded in, kept, left there, had back; an arm, iron; the price list, and mercy on it
##   `drill=mill_levers`   the desk of every station: each lever with somebody it is meant for, the others say why not; the dial, held, let go, the red one, something between its teeth, the slip
##   `drill=mill_shelves`  the Store: every board of it, a part, a head, a cube, somebody whole; the last word about a price; held against whoever stands beside one
##   `drill=mill_wall`     the counting-house: by name, by number, by looks, by whose; what comes next and when; had back; form nine, an envelope, the hooter, a floor, the mains, the books, the three dials
##   `drill=mill_follow`   whoever has been given up is followed for as long as `secs=` says, and is where the ledger says they are
##   `drill=mill_keys`, `drill=mill_pads`  the handful of ways a player really takes, without a mouse
##   `drill=mill_odd`      with nobody there, with a full bag, with no money, in creative mode, while it is at work, while it stands; and when whoever one looks at dies or goes in the middle of it
## `culture=2` is the municipal house, `culture=3` the black one; `at=header,pull` only the desks of those.
##   bin/room timeout 1500 godot --headless --path godot -- play open=works5 drill=mill_door,mill_scales seed=5 culture=2 patience=400

const PAGES := {"weigh": "works_intake", "tally": "works_tally"}
## So fast does the world go while one presses something: on a machine that is busy with something else the page and the crosshair are to keep up with it.
const EASY := 0.4

var d: Node  # `drill.gd`
var game: Node
var w: BloomWorld
var lot := Vector2i.ZERO
var house := {}  # the lot it stands on
var black := false
var doors := 0  # opened on the way
var _now := 0.0


func _init(drill: Node) -> void:
	d = drill
	game = drill.game


func parts() -> Array[Callable]:
	return [_mill_door, _mill_map, _mill_keeper, _mill_scales, _mill_levers, _mill_shelves, _mill_wall, _mill_follow, _mill_keys, _mill_pads, _mill_odd]


# ------------------------------------------------------------- getting there

## To the door of the works of that people, by day.
func _come() -> bool:
	w = game.world
	if lot != Vector2i.ZERO:
		return true
	for n in ["recycling centre", "reclamation yard"]:
		if house.is_empty():
			house = w.lot_near(n, int(game.args.get("of", game.args.get("culture", "-1"))))
	if not d._check("there is a scrap works: %s, %s" % [house.get("name", "none"), house.get("place", "nowhere")], not house.is_empty()):
		return false
	w.creative(false)
	w.god(true)
	w.live(true, EASY)
	w.player_at(house["entry"] + Vector3(0, 0.6, 0))
	await d._until(w.player_ready, 60.0)
	var h: float = fposmod(10.0 - d._hour(), 24.0)
	if h > 0.5 and h < 15.0:
		w.sleep(h)
	var l := Vector2i(house["town"], house["lot"])
	if not d._check("and it is at work", await d._until(func(): w.player_at(house["entry"] + Vector3(0, 0.6, 0)); return w.works_spot(Vector3.ZERO, false) != Vector3.ZERO and not w.works_desk(l, "header").is_empty(), 90.0)):
		return false
	lot = l
	black = int(w.works_desk(lot, "header")["house"]) == 1
	return true


## Before the desk of a station, with one's eyes on it. False: there is none to be seen from where one stands.
func _before(st: String) -> bool:
	var k: Dictionary = w.works_desk(lot, st)
	if k.is_empty():
		return false
	game.shut_all()
	# (it stands between one and the machine, more or less)
	var to: Vector3 = k["eye"] - k["stand"]
	var ways := [Vector3.FORWARD, Vector3.RIGHT, Vector3.BACK, Vector3.LEFT]
	ways.sort_custom(func(a, b): return a.dot(to) > b.dot(to))
	var by := ""
	for go in 6:
		# (somebody may stand in the way, as they do before a counter: then one takes a step to the side, or waits)
		w.player_at(k["stand"] + Vector3([0.0, 0.0, 0.3, -0.3, 0.0, 0.3][go], 0.06, [0.0, 0.0, 0.0, 0.3, -0.3, 0.3][go]))
		await d._wait(0.1)
		await d._until(w.player_ready, 30.0)
		for n in 8:
			for i in 7:
				game.player.look_at_point(k["stand"] + ways[n % 4] * 0.8 + Vector3(0, 1.25 if n < 4 else 0.9, 0))
				await game.get_tree().process_frame
				# (what one has looked at last is in one's eyes for a moment longer)
				if i < 2:
					game.player.aimed = {}
				elif _is_a_desk() and (st in PAGES or String(game.player.aimed["name"]).ends_with(k["name"])):
					return true
			by = game.player.aimed.get("name", "nothing")
	d._because("before the desk of %s one sees only %s" % [st, by])
	return false


func _is_a_desk() -> bool:
	var a: Dictionary = game.player.aimed
	return a.get("kind", "") == "prop" and a.get("dist", 9.0) < 1.6 and (a["name"] == "station desk" or String(a["name"]).begins_with("the desk of"))


## The key for it, and the page that opens. Null: none has.
func _opens(page: String, key := "use") -> Screen:
	for go in 4:
		await d._press(key)
		await d._until(func(): return game.screen != null and game.screen.age > 0.3 and game.screen._hot.size() > 2, 3.0)
		if game.screen != null and String(game.screen.name) == page:
			return game.screen
		# (somebody has stepped in between, and it is they who have been spoken to)
		d._because("what has opened is %s; before one: %s, %s" % ["nothing" if game.screen == null else String(game.screen.name), game.player.aimed.get("name", "nothing"), game.player.aimed.get("verbs", [])])
		game.shut_all()
		await d._until(_is_a_desk, 1.0)
	return null


## Up to that desk, and its page: once more if somebody has got in the way.
func _page(st: String) -> Screen:
	for go in 3:
		if await _before(st):
			var s := await _opens(PAGES.get(st, "works_desk"))
			if s:
				return s
	return null


## Put away with the key for that, and one can look about again.
func _shuts(what: String) -> void:
	await d._press("menu")
	var gone: bool = await d._until(func(): return game.screen == null, 3.0)
	d._check("%s is put away with %s, and gives the mouse back" % [what, Prefs.hint("menu")], gone and not game.busy() and (Input.mouse_mode == Input.MOUSE_MODE_CAPTURED or DisplayServer.get_name() == "headless"))
	game.shut_all()


# ------------------------------------------------------------- what one has, and what they know

func _coins() -> float:
	return float(w.person(1).get("coins", 0.0))


func _rich(n: float) -> void:
	w.tweak(1, "coins", n)


func _bag(ok: Callable) -> Array:
	return Array(w.slots("me")).filter(func(q): return q is Dictionary and ok.call(q))


## A paper is taken out of the bag and read: it lies there with something on it, and is put away again.
func _reads(what: String) -> void:
	game.shut_all()
	game.open("bag")
	await d._until(func(): return game.screen != null and game.screen.age > 0.35, 3.0)
	await d._click("me/%d" % d._slot(what), 2)
	var ok: bool = await d._until(func(): return game.screen != null and String(game.screen.name) == "pages" and game.screen.age > 0.3, 4.0)
	d._check("the %s can be read: %s: %s" % [what, game.screen.title if ok else "nothing opens", String(game.screen.text).replace("\n", " / ") if ok else ""], ok and String(game.screen.text).length() > 20 and not String(game.screen.text).contains("{"))
	d._check("and it is a sheet, and no page out of a book: %s" % (game.screen.paper if ok else ""), ok and game.screen.paper != "Book")
	if ok:
		await d._press("menu")
		d._check("and with %s it goes back into the bag" % Prefs.hint("menu"), await d._until(func(): return game.screen != null and String(game.screen.name) == "bag", 3.0))
	game.shut_all()


## Nothing in it that one could sell there, and nothing that they have written.
func _nothing_on_me() -> void:
	for id: int in w.droids_carried():
		w.tweak(id, "kill", 1.0)
	var v: Array = w.slots("me")
	for i in v.size():
		if v[i] is Dictionary:
			w.throw_from(i, 9999)
	await d._wait(0.1)


## One of one's own, that goes with one.
func _mine(o := {}) -> int:
	var ahead: Vector3 = (game.player.look_dir() * Vector3(1, 0, 1)).normalized()
	var id: int = w.droid_make({"class": "nandroid", "model": 0, "grade": 4, "mine": true}.merged(o, true), w.settle(w.player_spot() - ahead * 0.9 + Vector3(0, 0.4, 0)))
	await d._until(func(): return w.head_of(id) != Vector3.ZERO, 12.0)
	w.droid_bid(id, "follow")
	return id


func _name(id: int) -> String:
	return w.droid(id).get("given", w.person(id).get("given", "nobody"))


## What is written about somebody there: the newest page.
func _page_of(id: int) -> Dictionary:
	for q: Dictionary in w.works_intake(lot).get("tickets", []):
		var c: Dictionary = w.works_card(lot, int(q["lot"]))
		if int(c.get("id", 0)) == id:
			return c
	return {}


## What it says at the foot of a page.
func _says() -> String:
	return String(game.screen.get("said")) if game.screen else ""


## So many seconds of the house's own time, as fast as this machine can. How many it has been.
func _on(secs: float, until := Callable()) -> float:
	w.live(true, 20.0)
	var from := _clock()
	while _clock() - from < secs:
		await d._wait(0.25)
		if until.is_valid() and until.call():
			break
	w.live(true, EASY)
	return _clock() - from


## What the clock says, in seconds. (A day is as many of them as the settings say.)
func _clock() -> float:
	for go in 200:
		# (whoever has the world in hand just now lets go of it in a moment)
		var me: Dictionary = w.me()
		if me.has("t"):
			_now = float(me["t"])
			break
		OS.delay_msec(1)
	return _now



# ------------------------------------------------------------- in at the front

## On foot, with the keys one walks with, from one point of the house's own room to the next. How far from the last of them one has got stuck; nought: one is there.
func _walk(to: Array) -> float:
	var p: Player = game.player
	d._key("forward", true)
	var left := 0.0
	doors = 0
	for at: Vector3 in to:
		var goal: Vector3 = w.works_spot(at, false)
		var best := INF
		var still := 0
		while true:
			var me: Vector3 = w.player_spot()
			left = Vector2(goal.x - me.x, goal.z - me.z).length()
			if left < 0.55:
				break
			still = 0 if left < best - 0.05 else still + 1
			best = minf(best, left)
			# (a door that is shut is opened, as anybody would)
			if still > 6 and "Open" in p.aimed.get("verbs", []):
				await d._press("use")
				doors += 1
				still = -20
			if still > 40:
				d._key("forward", false)
				var near := [[]]
				await d._until(func(): near[0] = w.faces(3.0); return near[0].size() > 0, 2.0)
				d._because("stuck at %s; before one: %s %s; beside one: %s" % [w.works_spot(me, true).snapped(Vector3.ONE * 0.01), p.aimed.get("name", "nothing"), p.aimed.get("verbs", []), "; ".join(near[0].map(func(f): return "%s %d, %s, %s" % [f["name"], f["id"], f["doing"], w.works_spot(w.feet_of(int(f["id"])), true).snapped(Vector3.ONE * 0.1)]))])
				return left
			p.look_at_point(Vector3(goal.x, me.y + 1.6, goal.z))
			await game.get_tree().process_frame
	d._key("forward", false)
	return 0.0


func _mill_door() -> void:
	if not await _come():
		return
	# ---- from the pavement to the scales
	var desk: Vector3 = w.works_spot(w.works_desk(lot, "weigh")["stand"], true)
	var door: Vector3 = w.works_spot(house["entry"], true)
	var off := 99.0
	# (by the one half of the door; and whoever finds something standing behind that goes out again, and in by the other)
	for x: float in [door.x, door.x + 1.0]:
		w.player_at(w.settle(w.works_spot(Vector3(x, 1.7, door.z - 3.0), false)))
		await d._until(w.player_ready, 30.0)
		await d._wait(0.3)
		off = await _walk([Vector3(x, 1.0, door.z + 2.0), Vector3(x, 1.0, 4.5), Vector3(desk.x, 1.0, desk.z - 1.1)])
		if off < 0.6:
			break
	for i in 4:
		game.player.look_at_point(w.works_spot(Vector3(desk.x, 2.0, desk.z - 0.4), false))
		await d._wait(0.15)
	var there := func() -> bool: return "Weigh" in Array(game.player.aimed.get("verbs", []))
	d._check("one walks in from the street and stands before the counter (%.1f m, %d doors): %s" % [off, doors, game.player.aimed.get("name", "nothing")], off < 2.5 and await d._until(there, 8.0))
	# ---- and what stands before one has a name, and a key
	for q: Array in [["weigh", "works_intake", "the page of the Intake"], ["tally", "works_tally", "the page of the counting-house"], ["header", "works_desk", "the desk of a station"]]:
		if not d._check("one sees the desk of %s" % q[0], await _before(q[0])):
			continue
		var a: Dictionary = game.player.aimed
		d._check("and reads what it is, and what one would do: %s, %s; %s" % [a["name"], a.get("sub", ""), ", ".join(a["verbs"])], a["verbs"].size() > 0 and await d._until(func(): return game.hud._says.size() > 2 and game.hud._says[2].size() > 1, 2.0))
		if d._check("%s opens %s" % [Prefs.hint("use"), q[2]], await _opens(q[1]) != null):
			await _shuts(q[2])


# ------------------------------------------------------------- what else knows of it

func _mill_map() -> void:
	if not await _come():
		return
	# ---- one floor more every time one has been on one more
	var was := 0
	for st: String in ["header", "cuber"]:
		var on: Vector3 = w.works_desk(lot, st)["stand"]
		w.player_at(on + Vector3(0, 0.06, 0))
		await d._until(w.player_ready, 30.0)
		var here: int = w.works_house(int(black))["posts"].filter(func(q): return q["id"] == st)[0]["floor"]
		await d._until(func(): return int(w.works_known(-1).get("floor", 99)) == here, 6.0)
		var k: Dictionary = w.works_known(-1)
		d._check("before %s, on the floor of %d, one has been on %d floors of %s: %s" % [st, here, k.get("floors", []).size(), k.get("name", "nothing"), k.get("floors", [])], here in Array(k.get("floors", [])) and k.has("here") and int(k["floor"]) == here)
		was = k.get("floors", []).size()
	await d._press("map")
	if d._check("%s opens the map" % Prefs.hint("map"), await d._until(func(): return game.screen != null and String(game.screen.name) == "map" and game.screen.age > 0.4, 6.0)):
		var m: Screen = game.screen
		d._check("the drawing of the house is on it, with %d floors, and where one is" % (m._below.known.size() if m._below else 0), await d._until(func(): return m._below != null and m._below.visible, 2.0) and m._below.known.size() == was and m._below.plan["floors"].size() > was and m._mill.has("here"))
		var r: Rect2 = m._below_at
		d._check("all of it is on the screen", Rect2(Vector2.ZERO, m.size).encloses(r) and r.size.y > 200.0)
		await d._click("works")
		d._check("one can fold it up", await d._until(func(): return not m._below.visible, 2.0))
		await d._click("works")
		await _shuts("the map")
	# ---- and from the street it is a line that one can unfold
	w.player_at(house["entry"] + Vector3(0, 0.6, 0))
	await d._until(w.player_ready, 30.0)
	var out: Vector3 = w.works_spot(w.works_spot(house["entry"], true) + Vector3(0, 0.1, -6.0), false)
	w.player_at(out)
	await d._until(func(): return not w.works_known(-1).has("here"), 5.0)
	await d._press("map")
	if d._check("from the street as well", await d._until(func(): return game.screen != null and String(game.screen.name) == "map" and game.screen.age > 0.4, 6.0)):
		var m: Screen = game.screen
		d._check("%s is on it, and not oneself" % m._mill.get("name", "nothing"), not m._mill.is_empty() and not m._mill.has("here"))
		# (folded up or not as one has left it)
		var open: bool = m._below != null and m._below.visible
		await d._click("works")
		d._check("it folds and unfolds", await d._until(func(): return m._below != null and m._below.visible != open, 2.0))
		if open:
			await d._click("works")
		d._check("with the floors that one has been on", await d._until(func(): return m._below.visible and m._below.known.size() == was, 2.0))
		await _shuts("the map")
	# ---- the handbook
	game.open("help", {"page": 6})
	await d._until(func(): return game.screen.age > 0.35, 3.0)
	var said: Array = game.screen.PAGES[game.screen.page][2].map(func(l): return l[1])
	d._check("the handbook has it: %s" % ", ".join(said), "The scrap works" in said and "Below the street" in said)
	await _shuts("the handbook")
	# ---- what stands about there, and what one would do with it
	for st: String in ["weigh", "store", "tally", "header"]:
		var at: Vector3 = w.works_house(int(black))["posts"].filter(func(q): return q["id"] == st)[0]["at"]
		w.player_at(w.works_spot(Vector3(at.x, floorf(at.y + 0.1), at.z), false) + Vector3(0, 0.1, 0) if st == "store" else w.works_desk(lot, st)["stand"] + Vector3(0, 0.06, 0))
		await d._until(w.player_ready, 30.0)
		var seen := {}
		for go in 32:
			game.player.yaw = go * TAU / 16.0
			game.player.pitch = -0.1 if go < 16 else -0.55
			for i in 3:
				await game.get_tree().process_frame
			var a: Dictionary = game.player.aimed
			if a.get("kind", "") in ["prop", "person", "thing"]:
				seen[a["name"]] = ", ".join(a["verbs"])
		d._check("before %s: %s" % [st, "; ".join(seen.keys().map(func(n): return "%s [%s]" % [n, seen[n]]))], seen.size() > 0 and not seen.keys().any(func(n): return String(n) == "" or String(n).contains("_")))


## Whoever stands behind the scales, or in the shop beside them, is spoken to; and whoever says that they would like to trade has the page of that counter before them.
func _mill_keeper() -> void:
	if not await _come():
		return
	for q: Array in [["weigh", "works_intake"], ["store", "works_store"]]:
		var at: Vector3 = w.works_spot(w.works_house(int(black))["posts"].filter(func(x): return x["id"] == q[0])[0]["at"], false)
		w.player_at(w.settle(at + Vector3(0, 0.4, 0)))
		await d._until(w.player_ready, 30.0)
		var them := [0]
		await d._until(func():
			for f: Dictionary in w.faces(8.0):
				# (and not whoever has come to buy something)
				if them[0] == 0 and f["doing"] == "working" and w.person(int(f["id"])).get("role", "") == "shopkeeper" and "Trade" in Array(w.verbs_for(int(f["id"]))):
					them[0] = int(f["id"])
			return them[0] > 0, 4.0)
		if them[0] == 0:
			d._because("nobody stands behind the counter of %s at %s" % [q[0], game.hud.me["time"]])
			continue
		game.meet(them[0])
		await d._until(func(): return game.screen != null and game.screen.age > 0.4 and game.screen.get("talk") != null and not game.screen.talk.get("choices", []).is_empty(), 12.0)
		var said: Array = game.screen.talk.get("choices", []).map(func(c): return c["ask"]) if game.screen else []
		await d._click("do_trade")
		d._check("whoever trades with %s has the page of that counter (%s)" % [w.person(them[0]).get("name", ""), said], await d._until(func(): return game.screen != null and String(game.screen.name) == q[1] and game.screen.age > 0.3 and game.screen.d.size() > 0, 6.0))
		if game.screen:
			await _shuts("the page")
		game.shut_all()


# ------------------------------------------------------------- the Intake

func _mill_scales() -> void:
	if not await _come() or not d._check("one stands before the scales", await _before("weigh")):
		return
	await _nothing_on_me()
	_rich(60.0)
	var s := await _page("weigh")
	if not d._check("the form lies there", s != null):
		return
	await d._wait(0.4)
	d._check("what everything costs is on the plate: %s" % ", ".join(s.d["board"].map(func(b): return "%s %.0f" % [b["name"], b["coins"]])), s.d["board"].size() == 5)
	d._check("with nobody and nothing there is nothing to be signed", s.d["with"].is_empty() and not d._lit("sign"))
	await d._click("dues")
	d._check("a list off the pile is in the bag: %s" % _says(), _bag(func(q): return q["name"] == "list of dues").size() == 1)
	await d._click("dues")
	d._check("and one is enough: %s" % _says(), s.bad and _bag(func(q): return q["name"] == "list of dues").size() == 1)
	await _reads("list of dues")
	await _is_sold()
	await _is_left()
	await _is_kept()
	await _is_traded()
	await _is_only_things()


## The page of the Intake with somebody on it: `with` is the row they stand in.
func _with(id: int) -> Screen:
	var s := await _page("weigh")
	if s == null:
		d._because("the page has not opened: %s, %s" % [game.player.aimed.get("name", "nothing"), game.player.aimed.get("verbs", [])])
		return null
	if not await d._until(func(): return s.d["with"].any(func(h): return int(h["id"]) == id), 4.0):
		d._because("they are %.1f m away, and on the page are %s" % [w.feet_of(id).distance_to(w.player_spot()), s.d["with"].map(func(h): return h["name"])])
		return null
	var i: int = s.d["with"].find_custom(func(h): return int(h["id"]) == id)
	s.roll_to("with", i)
	await d._wait(0.1)
	await d._click("with%d" % i)
	if s.who != id:
		d._because("the row has been pressed, and the form is about %d" % s.who)
	await _in_the_face(s, "the Intake")
	return s if s.who == id else null


## Whoever is behind the glass on a page is looked in the face, whichever way they have it.
func _in_the_face(s: Screen, where: String) -> void:
	await d._wait(0.3)
	if s != game.screen or not s._close or s._sitting <= 0 or not s._there:
		return
	var id: int = s._sitting
	var beside := func() -> float: return rad_to_deg(s.face.cam.global_basis.z.angle_to(w.face_way(id)))
	var ok: bool = await d._until(func(): return game.screen != s or s._sitting != id or not s._there or beside.call() < 60.0, 3.0)
	if game.screen == s and s._sitting == id and s._there:
		d._check("%s: one looks %s in the face, or %.0f degrees beside it" % [where, _name(id), beside.call()], ok)


## Signed, and what came of it: how many coins more one has, and what the form had said that it would come to.
func _signs(s: Screen) -> Array:
	var says: float = s._comes_to()
	var had := _coins()
	await d._click("sign")
	await d._until(func(): return not s._done.is_empty() or s.bad, 2.0)
	return [_coins() - had, says]


func _is_sold() -> void:
	var id := await _mine({"grade": 3})
	var s := await _with(id)
	if not d._check("whoever is with one is on the page: %s" % _name(id), s != null):
		return
	var h: Dictionary = s._it()
	d._check("the scales show what they weigh, and what would be given: %.0f kg, %.2f, %s" % [h["kg"], h["pays"], h["state"]], h["kg"] > 20.0 and h["pays"] > 1.0)
	await d._click("howsell")
	await d._click("tickoff")
	await d._click("tickunseen")
	await d._click("whyworn")
	d._check("for money, off before the fire, nobody is shown them, and why", s.how == "sell" and s.ticks["off"] and s.ticks["unseen"] and s.why == "worn")
	var c := await _signs(s)
	d._check("it is signed: %.2f, as the form had said; %s" % [c[0], _says()], absf(c[0] - c[1]) < 0.02 and int(s._done.get("lot", 0)) > 0)
	var no := int(s._done.get("lot", 0))
	var q: Dictionary = w.works_card(lot, no)
	d._check("there is a page about them: lot %d, %s, signed by %s, %s, %.2f" % [no, q.get("state", ""), q.get("by", ""), q.get("why", ""), q.get("paid", 0.0)], int(q.get("id", 0)) == id and q["by"] == w.person(1)["name"] and q["why"] == "worn out" and absf(q["paid"] - h["pays"]) < 0.02)
	var t := _bag(func(x): return x["name"] == "half of a ticket")
	d._check("one has one's half, and it is about them", t.size() == 1 and s.d["tickets"].size() == 1 and int(s.d["tickets"][0]["lot"]) == no)
	d._check("they are nobody's any more, and do not come along: %s" % w.droid(id).get("where", ""), int(w.droid(id)["owner"]) == 0 and not w.person(id)["follows"])
	# ---- and thought better of, with the ticket, while they still stand in the hall
	await d._wait(0.4)
	await d._click("nail0")
	if not d._check("shown over the counter the half opens their page in the counting-house", await d._until(func(): return game.screen != null and String(game.screen.name) == "works_tally" and int(game.screen.no) == no and not game.screen.page.is_empty(), 4.0)):
		return
	var costs: float = game.screen.page["costs"]
	var had := _coins()
	d._check("and there they cost %.2f, which is more than was paid: %.2f" % [costs, h["pays"]], costs > 0.0)
	await d._click("back")
	d._check("paid for, they are one's own again: %s" % _says(), await d._until(func(): return int(w.droid(id)["owner"]) == 1, 60.0) and absf(had - _coins() - costs) < 0.02)
	d._check("and stand there, and come along", await d._until(func(): return w.head_of(id) != Vector3.ZERO and w.feet_of(id).distance_to(w.player_spot()) < 8.0 and w.person(id)["follows"], 20.0))
	game.shut_all()
	w.tweak(id, "kill", 1.0)
	await _nothing_on_me()


func _is_left() -> void:
	var id := await _mine({"class": "basic", "grade": 2})
	var name := _name(id)
	var s := await _with(id)
	if not d._check("somebody else is with one: %s" % name, s != null):
		return
	await d._click("howleave")
	var c := await _signs(s)
	d._check("left there, for nothing and with no name on it: %s" % _says(), absf(c[0]) < 0.01 and absf(c[1]) < 0.01 and int(s._done.get("lot", -1)) == 0 and int(w.droid(id)["owner"]) == 0)
	d._check("there is no half of a ticket for that", _bag(func(x): return x["name"] == "half of a ticket").is_empty())
	game.shut_all()


func _is_kept() -> void:
	var id := await _mine({"grade": 4})
	var s := await _with(id)
	if not d._check("and somebody else: %s" % _name(id), s != null):
		return
	await d._click("howkeep")
	await d._wait(0.1)
	await d._click("fewer")
	await d._click("fewer")
	var days: int = s.days
	var c := await _signs(s)
	var no := int(s._done.get("lot", 0))
	var q: Dictionary = w.works_card(lot, no)
	d._check("kept for %d days, at a coin a day: %.2f; %s" % [days, c[0], _says()], days == 5 and absf(c[0] + 5.0) < 0.02 and absf(c[0] - c[1]) < 0.02)
	d._check("there is a K on them until then: %s, %.1f days" % [q.get("means", ""), q.get("kept", 0.0)], absf(float(q["kept"]) - 5.0) < 0.2 and float(q["paid"]) == 0.0)
	await _reads("half of a ticket")


func _is_traded() -> void:
	var id := await _mine({"grade": 3})
	_rich(3000.0)
	var s := await _with(id)
	if not d._check("and one for a new one: %s" % _name(id), s != null):
		return
	await d._click("howtrade")
	await d._wait(0.2)
	var v: Array = s.d["newer"]
	if v.is_empty():
		d._check("there is no new one in this town, and it says so: %s" % s._not_so("trade"), s._not_so("trade") != "" and s.how != "trade")
		game.shut_all()
		return
	d._check("%d stand in the window: %s" % [v.size(), ", ".join(v.slice(0, 4).map(func(n): return "%s %.0f" % [n["name"], n["price"]]))], d._lit("newer0"))
	if v.size() > 1:
		await d._click("newer1")
	var new: int = s.new_
	var c := await _signs(s)
	d._check("the difference is paid: %.2f, as it had said %.2f; %s" % [c[0], c[1], _says()], absf(c[0] - c[1]) < 0.02 and int(s._done.get("new", 0)) == new)
	d._check("the new one is one's own, and stands there: %s, %s" % [_name(new), w.droid(new).get("where", "")], int(w.droid(new)["owner"]) == 1 and w.person(new)["follows"] and await d._until(func(): return w.head_of(new) != Vector3.ZERO and w.feet_of(new).distance_to(w.player_spot()) < 9.0, 20.0))
	d._check("and the old one is not", int(w.droid(id)["owner"]) == 0)
	game.shut_all()
	w.tweak(new, "kill", 1.0)
	_rich(60.0)


## An arm, and iron: they go down the chute, and there is no ticket for that.
func _is_only_things() -> void:
	await _nothing_on_me()
	for g: int in [4, 1]:
		w.part_gain(w.part_new({"class": "nandroid", "model": 0, "seat": "left_arm", "grade": g, "seed": 40 + g})["lump"])
	w.gain("iron ingot", 3)
	var s := await _page("weigh")
	if not d._check("two arms and three ingots lie on the counter", s != null and await d._until(func(): return s.d["with"].size() == 3, 4.0)):
		d._because("%s; in the bag: %s" % [s.d["with"].map(func(h): return h["name"]) if s else "no page", _bag(func(_x): return true).map(func(x): return x["name"])])
		return
	for what: String in ["sell", "leave", "sell"]:
		await d._click("with0")
		var h: Dictionary = s._it()
		await d._click("how" + what)
		if what == "sell" and h.has("part"):
			d._check("nobody keeps a part, or gives one for another: %s / %s" % [s._not_so("keep"), s._not_so("trade")], s._not_so("keep") != "" and s._not_so("trade") != "")
		var c := await _signs(s)
		d._check("%s, %s: %.2f; %s" % [h.get("name", "?"), what, c[0], _says()], absf(c[0] - c[1]) < 0.02 and (c[0] > 0.0) == (what == "sell"))
		await d._wait(0.4)
	d._check("and none of it is in the bag any more", await d._until(func(): return s.d["with"].is_empty(), 2.0))
	game.shut_all()


# ------------------------------------------------------------- the desk of every station

func _mill_levers() -> void:
	if not await _come():
		return
	var only := String(game.args.get("at", "")).split(",", false)
	await _nothing_on_me()
	for q: Dictionary in w.works_house(int(black))["posts"]:
		if not q["make"] in ["", "weigh", "tally"] and (only.is_empty() or q["id"] in only):
			await _station(q["id"])


## What is to be seen of somebody, or something, in a line: what there is left of them and where that is, and what has been written down.
func _how(no: int) -> String:
	var c: Dictionary = w.works_card(lot, no)
	return "" if c.is_empty() else "%s [%s]" % [c["state"], ", ".join(c["steps"].map(func(x): return x["text"]))]


func _lever_of(s: Screen, o: String) -> Dictionary:
	for l: Dictionary in s.d.get("levers", []):
		if l["id"] == o:
			return l
	return {}


## One station: with nobody there, and then each of its levers.
func _station(st: String) -> void:
	if not d._check("%s: one stands at its desk, and sees it" % st, await _before(st)):
		return
	var s := await _opens("works_desk")
	if not d._check("%s: %s; it says: %s" % [st, s.d.get("name", "") if s else "nothing opens", s.d.get("words", "") if s else ""], s != null and s.st == st and s.d["levers"].size() > 0):
		game.shut_all()
		return
	var all: Array = s.d["levers"].map(func(l): return l["id"])
	var n := 0
	for o: String in all:
		if game.screen != s:
			d._check("%s: the page is still there" % st, false)
			return
		n += int(await _lever(s, st, o, n))
		w.creative(false)
	d._check("%s: %d of its %d levers have been down" % [st, n, all.size()], n > 0)
	if st == "copyist":
		# (who is to be made a second time is written on a form of its own)
		await d._click("form")
		d._check("the form for a second one lies under the levers", await d._until(func(): return game.screen != null and String(game.screen.name) == "another" and game.screen.age > 0.3, 4.0))
	await _shuts("the desk of %s" % st)
	if d._slot("slip off a desk") >= 0:
		await _reads("slip off a desk")
		w.throw_from(d._slot("slip off a desk"), 9999)


## A lever, with somebody it is meant for. True: it has been down.
func _lever(s: Screen, st: String, o: String, n: int) -> bool:
	var r := {}
	for go in 80:
		r = w.works_try_out(lot, st, o)
		if not String(r["word"]).begins_with("It is at something"):
			break
		await d._wait(0.3)
	s._look()
	var l := _lever_of(s, o)
	if r["word"] != "":
		d._because("%s, %s: %s (%s)" % [st, l["name"], l["why"], r["word"]])
		return false
	var it: Dictionary = s._who()
	# ---- those that are not for whoever stands there say why not, and nothing begins
	if n == 0:
		for x: Dictionary in s.d["levers"].filter(func(x): return x["why"] != ""):
			await d._click("lever:" + x["id"])
			if s.said != x["why"] or s.d["state"] == "work":
				d._check("%s, %s says why not: %s" % [st, x["name"], _says()], false)
		var no: PackedStringArray = []
		for x: Dictionary in s.d["levers"]:
			if x["why"] != "":
				no.append("%s: %s" % [x["name"], x["why"]])
		if not no.is_empty():
			d._because("%s, with %s before it: %s" % [st, it.get("name", "nobody"), "; ".join(no)])
	# ---- it is set, the dial is turned, and one pulls
	await d._click("lever:" + o)
	s.slow = [0.5, 0.0, 1.0][n % 3]
	var before := _how(int(it.get("lot", 0)))
	var had := _coins()
	var begun := func(): return s.d.get("state", "") == "work" and s.d["option"] == o
	await d._click("go")
	if not await d._until(begun, 3.0):
		# (whoever works there will not have it: then somebody stands there whom they cannot keep from it, until this lever has been done with)
		d._because("%s: %s; %s, %s" % [st, _says(), s.d.get("words", ""), s.d.get("option", "")])
		w.creative(true)
		await d._click("lever:" + o)
		await d._click("go")
		await d._until(begun, 3.0)
	if not d._check("%s, %s: it goes down, with %s in it" % [st, l["name"], it.get("name", "nobody")], begun.call()):
		d._because(_says())
		return false
	if n < 2:
		await _in_the_face(s, st)
	var long: float = s.d["long"]
	var slip: Array = s.d.get("slip", {}).get("lines", [])
	if slip.is_empty() or not slip.any(func(t): return String(t).contains(String(l["name"]).to_upper())):
		d._check("%s, %s: what it prints says what is being done: %s" % [st, l["name"], slip], false)
	if n == 0:
		await _in_the_middle(s, st)
	# (what comes of each of them in the end is seen to in `life/mill/counters.rs`, where a minute costs nothing; here one waits for a few)
	if n > 0 or not (st in ["header", "interview", "cuber"] or game.args.has("ends")):
		return true
	var turn := int(s.d.get("slip", {}).get("turn", 0))
	# (and the house begins with the next one as soon as it can)
	var over := [false]
	var ends := func(): over[0] = over[0] or s.d.get("state", "") in ["idle", "waits"] or int(s.d.get("slip", {}).get("turn", 0)) != turn; return over[0] or s.d.get("state", "") == "stuck"
	await _on(long + 20.0, ends)
	if s.d["state"] == "stuck" and not over[0]:
		await d._click("jam1")
		await _on(8.0, func(): return s.d.get("state", "") != "stuck")
		await _on(long + 20.0, ends)
	var after := _how(int(it.get("lot", 0)))
	if not over[0]:
		d._because("%s: %s, %.0f of %.0f s: %s" % [st, s.d["state"], s.d["t"], s.d["long"], s.d["words"]])
	d._check("%s, %s: %.0f s; %s%s" % [st, l["name"], long, it.get("name", "nobody"), "" if after == "" else "\n             before: %s\n             after:  %s" % [before, after]], over[0] and absf(_coins() - had) < 0.01)
	return true


## Held where it is, and let go on; the red one, and the whole floor; something between its teeth, and what one can do about it; and the slip.
func _in_the_middle(s: Screen, st: String) -> void:
	await d._click("hold")
	var t: float = w.works_desk(lot, st)["t"]
	await d._wait(1.0)
	var k: Dictionary = w.works_desk(lot, st)
	d._check("%s is held where it is: %s" % [st, k["words"]], k["state"] == "held" and absf(k["t"] - t) < 0.06)
	await d._until(func(): return s.d["state"] == "held", 2.0)
	await d._click("go")
	d._check("%s: and goes on" % st, await d._until(func(): return w.works_desk(lot, st)["state"] == "work" and w.works_desk(lot, st)["t"] > t, 4.0))
	# ---- the red one
	var floor_: String = s.d["floor_name"]
	var here := []
	for q: Dictionary in w.works_house(int(black))["posts"]:
		if q["make"] != "" and w.works_desk(lot, q["id"])["floor_name"] == floor_:
			here.append(q["id"])
	await d._until(func(): return s.d["state"] == "work", 2.0)
	await d._click("red")
	var all: bool = here.all(func(x): return w.works_desk(lot, x)["struck"])
	t = w.works_desk(lot, st)["t"]
	await d._wait(0.8)
	d._check("%s: the red one, and all of %s stands (%d machines): %s" % [st, floor_, here.size(), _says()], all and absf(w.works_desk(lot, st)["t"] - t) < 0.01)
	await d._until(func(): return s.d["state"] == "struck", 2.0)
	await d._click("red")
	d._check("%s: and goes on" % st, await d._until(func(): return w.works_desk(lot, st)["state"] == "work" and w.works_desk(lot, st)["t"] > t, 4.0))
	# ---- a slip hangs out of its side
	var had := _bag(func(x): return x["name"] == "slip off a desk").size()
	await d._until(func(): return s._out >= 1.0, 4.0)
	await d._click("slip")
	d._check("%s: one tears off what it has printed: %s" % [st, _says()], _bag(func(x): return x["name"] == "slip off a desk").size() == had + 1)
	# ---- and something is between its teeth: rung for, turned back, or the bar
	if w.works_try_out(lot, st, "stuck")["word"] == "":
		await d._until(func(): return s.d["state"] == "stuck", 3.0)
		await d._wait(0.2)
		var way: int = [2, 1, 0][Array(PAGES.keys() + [st]).size() % 3]
		way = absi(st.hash()) % 3
		d._because("%s: %s" % [st, s.d["jam"]["words"]])
		await d._click("jam%d" % way)
		# (one leans on it for a few seconds)
		var ok: bool = await d._until(func(): return s.said != "" or w.works_desk(lot, st)["state"] != "stuck", 30.0)
		d._check("%s: \"%s\": %s" % [st, s.d["jam"]["ways"][way]["name"], _says()], ok)
		if w.works_desk(lot, st)["state"] == "stuck":
			await d._click("jam0")
			ok = await d._until(func(): return w.works_desk(lot, st)["state"] != "stuck", 30.0)
			await d._wait(0.1)
			d._check("%s: then the bar: %s" % [st, _says()], ok)


# ------------------------------------------------------------- the Store

## In the shop, with the key one would press there: whatever stands there that opens it, wherever one has to stand for it.
func _at_the_shop() -> Screen:
	var at: Vector3 = w.works_house(int(black))["posts"].filter(func(q): return q["id"] == "store")[0]["at"]
	game.shut_all()
	for by: Vector2 in [Vector2(0, 0), Vector2(0, -2), Vector2(2.5, 1), Vector2(-2.5, -2), Vector2(2.5, -1)]:
		w.player_at(w.works_spot(Vector3(at.x + by.x, 1.0, at.z + by.y), false) + Vector3(0, 0.1, 0))
		await d._wait(0.2)
		await d._until(w.player_ready, 30.0)
		for go in 24:
			game.player.yaw = go * TAU / 12.0
			game.player.pitch = -0.12 if go < 12 else -0.5
			await d._wait(0.15)
			var a: Dictionary = game.player.aimed
			if a.get("kind", "") == "prop" and "See what there is" in a["verbs"]:
				var s := await _opens("works_store", ["use", "other"][mini(Array(a["verbs"]).find("See what there is"), 1)])
				if s:
					d._because("%s, %s, opens the Store" % [a["name"], a["verbs"]])
					return s
	return null


func _mill_shelves() -> void:
	if not await _come():
		return
	await _nothing_on_me()
	_rich(4000.0)
	var s := await _at_the_shop()
	if not d._check("something in the shop opens the Store", s != null):
		game.open("works_store", {"lot": lot})
		await d._until(func(): return game.screen.age > 0.35, 3.0)
		s = game.screen
	var one := await _mine({"grade": 3, "lose": "left_arm"})
	for b: Dictionary in s.d["boards"]:
		await _board(s, b, one)
		if game.screen != s:
			s = await _at_the_shop()
			if s == null:
				return
	await _last_word(s)
	await d._click("tally")
	d._check("from there one gets to the counting-house", await d._until(func(): return game.screen != null and String(game.screen.name) == "works_tally", 3.0))
	await d._wait(0.4)
	await _shuts("the counting-house")
	w.tweak(one, "kill", 1.0)


## What lies on one of the shelves; and the first thing on it is had.
func _board(s: Screen, b: Dictionary, one: int) -> void:
	var id: String = b["id"]
	if int(b["n"]) == 0:
		await d._click("board" + id)
		d._because("%s: nothing today" % b["name"])
		return
	await d._click("board" + id)
	var v: Array = s._those()
	var q: Dictionary = s._it()
	d._check("%s: %d of them; the first: %s, %s, lot %d, %.2f; %s" % [b["name"], v.size(), q.get("name", ""), q.get("words", ""), q.get("lot", 0), q.get("asks", 0.0), " ".join(q.get("story", []))], s.board == id and v.size() == int(b["n"]) and not q.is_empty() and q["asks"] > 0.0 and q["story"].size() > 0)
	d._check("%s: and there is a picture of each" % b["name"], v.all(func(x): return x.has("part") or not x.has("thing") and id in ["cubes", "plates", "metal"] or x.has("thing") and UI.pic(x["thing"], w, 40.0) != null))
	if v.size() > 1:
		await d._click("thing1")
		q = s._it()
		d._check("%s: and another is taken down: %s" % [b["name"], q["name"]], s.pick == v[1]["key"])
	# ---- held against whoever stands beside one
	if id == "parts" and d._lit("against0"):
		for x: Dictionary in v.filter(func(x): return x["seat"] == "left_arm" and not x["broken"]).slice(0, 1):
			s._take(x["key"])
			await d._wait(0.2)
			q = x
		var before: int = w.droid(one)["parts"].size()
		await d._click("against0")
		d._check("held against %s: %s" % [_name(one), _says()], _says() != "" and w.droid(one)["parts"].size() == before and (s.bad or s.tried.get("look", "") != ""))
	# ---- and had
	var had := _coins()
	var n: int = Array(w.works_store(lot)["things"]).size()
	var bag := _bag(func(_x): return true).size()
	await d._click("buy")
	await d._wait(0.3)
	var gone: bool = not Array(w.works_store(lot)["things"]).any(func(x): return x["key"] == q["key"])
	var who := int(q["id"])
	var where := "" if who == 0 else "; %s is %s, and whose: %s" % [_name(who), w.droid(who).get("where", w.person(who).get("status", "")), w.droid(who).get("whose", "")]
	d._check("%s: %s is had for %.2f: %s%s" % [b["name"], q["name"], had - _coins(), _says(), where], gone and absf(had - _coins() - q["asks"]) < 0.02 and Array(w.works_store(lot)["things"]).size() < n)
	if who > 0:
		d._check("%s: and it is one's own, and with one" % q["name"], int(w.droid(who)["owner"]) == 1 and await d._until(func(): return game.player.bears() == who or who in Array(w.droids_carried()) or w.head_of(who) != Vector3.ZERO and w.feet_of(who).distance_to(w.player_spot()) < 9.0, 15.0))
		w.tweak(who, "kill", 1.0)
	else:
		d._check("%s: and it is in the bag" % q["name"], _bag(func(_x): return true).size() > bag or id in ["metal", "plates"])
	await _nothing_on_me()


## Asked four times whether that is the last word.
func _last_word(s: Screen) -> void:
	await d._click("boardparts")
	if s._those().is_empty():
		return
	var asks: Array = [float(s._it()["asks"])]
	var said := []
	for go in 4:
		await d._click("last")
		await d._wait(0.1)
		asks.append(float(s._it()["asks"]))
		said.append(_says())
	d._check("three times one can ask whether that is the last word, and it never costs more for it: %s; %s" % [asks, said], range(4).all(func(i): return asks[i + 1] <= asks[i] + 0.01) and asks[4] == asks[3] and s.bad)
	var had := _coins()
	var q: Dictionary = s._it()
	await d._click("buy")
	d._check("and what has been agreed on is what is paid: %.2f" % (had - _coins()), absf(had - _coins() - q["asks"]) < 0.02)
	await _nothing_on_me()


# ------------------------------------------------------------- the counting-house

## The wall is asked, and turns until it has gone through them all. Whom it has come to.
func _asked(s: Screen, by: String, words: String) -> Array:
	await d._until(func(): return not s._asked, 60.0)
	await d._click("by" + by)
	s.words = words
	await d._wait(0.1)
	await d._click("turn")
	if s.bad:
		return []
	var t := Time.get_ticks_msec()
	w.live(true, 4.0)
	var done: bool = await d._until(func(): return s._search().get("done", false) and not s._asked, 60.0)
	w.live(true, EASY)
	if not done:
		d._check("the wall comes to an end with \"%s\"" % words, false)
	return s._search().get("found", [])


func _mill_wall() -> void:
	if not await _come() or not d._check("one stands before the wall of drums", await _before("tally")):
		return
	await _nothing_on_me()
	_rich(500.0)
	var s := await _opens("works_tally")
	if not d._check("the page of the counting-house opens: %s" % ("%s runs it" % s.d.get("clerk", {}).get("name", "nobody") if s else ""), s != null and s.d.has("floors")):
		return
	d._check("the drawing of the house is on it, with whoever is in it as a point (%d of them)" % (s._map.now.get("dots", []).size() / 5), await d._until(func(): return s._map.now.get("dots", []).size() > 50 and s._map.plan["ways"].size() > 40, 3.0))
	# ---- somebody who is there: by every sort of question
	var them := {}
	for q: Dictionary in w.works_there():
		if int(q["id"]) > 0 and q["what"] == "body" and q["how"] == "on" and int(q["lot"]) > 0:
			var c: Dictionary = w.works_card(lot, int(q["lot"]))
			if not c.is_empty() and c["by"] != "" and c["costs"] > 0.0 and not c["next"].is_empty():
				them = c
				break
	if not d._check("somebody hangs there whom one could look for: %s, lot %d" % [them.get("name", "nobody"), them.get("lot", 0)], not them.is_empty()):
		return
	var no := int(them["lot"])
	for q: Array in [["number", str(no)], ["name", String(them["name"]).left(4)], ["whose", them["by"]], ["looks", String(them["model"])]]:
		var v := await _asked(s, q[0], q[1])
		var at: int = v.find_custom(func(f): return int(f["lot"]) == no)
		d._check("by %s, \"%s\": %d of them; %s" % [q[0], q[1], v.size(), "they are number %d" % (at + 1) if at >= 0 else "and not they"], at >= 0 or v.size() >= 24)
	d._check("nobody is found who was never there", (await _asked(s, "name", "Zzxqy")).is_empty() and s.d["search"]["done"])
	for q: Array in [["name", ""], ["number", "red"]]:
		await _asked(s, q[0], q[1])
		d._check("asked for nothing by %s it says so: %s" % [q[0], _says()], s.bad)
	# ---- their page
	await _asked(s, "number", str(no))
	if s.no != no:
		await d._click("found0")
	d._check("their page lies open: %s; came %.1f days ago" % [s.page.get("state", ""), s.page.get("came", 0.0)], s.no == no and not s.page.is_empty() and s.page["steps"].size() > 0)
	d._check("and what comes next, and when: %s" % ", ".join(s.page["next"].map(func(n): return "%s %s" % [n["name"], s._in(n["secs"])])), s.page["next"].size() > 0)
	var next: Dictionary = s.page["next"][0]
	await _nine(s, no)
	await _pulls(s)
	# ---- an envelope, and had back
	var who := int(s.page["id"])
	var had := _coins()
	if s.page["on"]:
		await d._click("tip")
		d._check("something in an envelope: %s; %.2f" % [_says(), _coins() - had], absf(had - _coins() - 5.0) < 0.02 or s.bad)
	had = _coins()
	var costs: float = s.page["costs"]
	await d._click("back")
	d._check("had back, for %.2f: %s" % [had - _coins(), _says()], absf(had - _coins() - costs) < 0.02 and not s.bad)
	await d._click("back")
	d._check("and once is enough: %s" % _says(), s.bad and absf(had - _coins() - costs) < 0.02)
	var t := await _on(1500.0, func(): return int(w.droid(who).get("owner", 0)) == 1)
	d._check("they come up over the scales after %.0f seconds: %s, %s" % [t, w.droid(who).get("where", ""), w.droid(who).get("whose", "")], int(w.droid(who).get("owner", 0)) == 1)
	d._check("what hung round their neck is in the bag", _bag(func(x): return x["name"] == "docket on a wire").size() == 1)
	d._check("and it was said: %s" % " / ".join(game.hud.notes.rows.map(func(r): return r["text"])), await d._until(func(): return game.hud.notes.rows.any(func(r): return String(r["text"]).contains(_name(who))), 6.0))
	var _unused := next
	# ---- whole again: a head on the wall
	await _together(s)
	await _shuts("the counting-house")
	await _reads("third copy of a form")
	await _reads("docket on a wire")


## Form nine.
func _nine(s: Screen, no: int) -> void:
	await d._click("nine")
	d._check("form nine lies on it", await d._until(func(): return s.form, 1.0) and s.d["grounds"].size() == 5)
	d._check("without grounds it is not handed in", not d._lit("sign"))
	await d._click("grounddear")
	var kept: float = w.works_card(lot, no)["kept"]
	await d._click("sign")
	await d._wait(0.2)
	var c: Dictionary = w.works_card(lot, no)
	var paper := _bag(func(x): return x["name"] == "third copy of a form")
	d._check("handed in: %s; kept for %.1f days now, before %.1f" % ["granted" if s.heard == 1 else "noted", c["kept"], kept], s.heard >= 0 and paper.size() == 1 and (c["kept"] > 2.9) == (s.heard == 1 or kept > 2.9))
	await d._click("away")
	await d._wait(0.2)
	await d._click("nine")
	await d._click("groundmind")
	await d._click("sign")
	d._check("and there is one a day for each of them: %s" % _says(), s.bad and s.heard < 0)
	await d._click("away")


## Whatever there is to be pulled: the wheel, the hooter, the books, a floor, a main, all of it.
func _pulls(s: Screen) -> void:
	var due: float = s.d["due"]
	await d._click("more")
	d._check("more is due: %.0f kilos, and it was %.0f" % [w.works_tally(lot)["due"], due], w.works_tally(lot)["due"] > due)
	await d._click("less")
	d._check("and less again", absf(w.works_tally(lot)["due"] - due) < 1.0)
	await d._click("hooter")
	var first := _says()
	var jaws := func(): return w.works_desk(lot, "jaws")["state"] == "held"
	d._check("the hooter: %s" % first, not s.bad and await d._until(jaws, 14.0) or s.bad)
	await d._click("hooter")
	d._check("and nobody would believe it twice: %s" % _says(), s.bad)
	await d._click("books")
	d._check("the books are closed, and one has them on paper: %s" % _says(), _bag(func(x): return x["name"] == "third copy of a form").size() == 2)
	# ---- a floor
	await d._click("floor-14")
	d._check("a floor stands: %s" % _says(), w.works_desk(lot, "header")["state"] == "struck" and w.works_desk(lot, "strip")["state"] != "struck")
	await d._wait(0.4)
	await d._click("floor-14")
	d._check("and goes on", w.works_desk(lot, "header")["state"] != "struck")
	# ---- one of the mains, and all of it
	await d._click("main5")
	d._check("the foundry has no current: %s" % w.works_desk(lot, "cuber")["words"], w.works_desk(lot, "cuber")["state"] == "dark" and w.works_desk(lot, "header")["state"] != "dark")
	await d._wait(0.4)
	await d._click("main5")
	d._check("and has it again", w.works_desk(lot, "cuber")["state"] != "dark")
	await d._click("main2")
	d._check("what falls, falls: %s" % _says(), s.bad)
	await d._click("all")
	d._check("all of it stands: %s" % _says(), w.works_tally(lot)["all_still"] and w.works_desk(lot, "header")["state"] == "dark" and w.works_desk(lot, "cuber")["state"] == "dark")
	await d._wait(0.4)
	await d._click("byname")
	s.words = "anybody"
	await d._click("turn")
	d._check("and then the wall does not turn either: %s" % _says(), s.bad)
	await d._click("all")
	d._check("and all of it goes on", not w.works_tally(lot)["all_still"] and w.works_desk(lot, "header")["state"] != "dark")
	await _dials(s)


## The three dials behind the glass, which are for whoever has the say in that house: locked for everybody else; and then by the mouse, by the wheel, a notch at a time, and let go of.
func _dials(s: Screen) -> void:
	var mercy: float = w.works_tally(lot)["mercy"]
	if not s.d.get("mine", false):
		await d._click("dial0")
		d._check("the glass over the dials is locked: %s" % _says(), s.bad and w.works_tally(lot)["mercy"] == mercy)
	w.creative(true)
	if not d._check("whoever has the say there has a key to it", await d._until(func(): return s.d.get("mine", false), 2.0)):
		w.creative(false)
		return
	var at := func(k: String) -> Rect2:
		for h: Array in s._hot:
			if h[1] == k:
				return h[0]
		return Rect2()
	for q: Array in [["dial0", "mercy", Vector2(22, 8), 0.7, 1.0], ["dial1", "haste", Vector2(-20, 10), 0.0, 0.3], ["dial2", "price", Vector2(22, 8), 2.0, 3.0]]:
		var r: Rect2 = at.call(q[0])
		await d._drag(Vector2(r.position.x + 33.0, r.get_center().y - 16.0), q[2] + Vector2(0, 16))
		await d._wait(0.2)
		var v: float = w.works_tally(lot)[q[1]]
		d._check("%s, drawn round with the mouse: %.2f; %s" % [q[1], v, _says()], not s.bad and v >= q[3] and v <= q[4])
	s.over = "dial2"
	for i in 6:
		s.wheel(1)
	d._check("the price, rolled down as far as it goes: %.2f; %s" % [w.works_tally(lot)["price"], _says()], absf(w.works_tally(lot)["price"] - 0.2) < 0.01)
	s._notch(2)
	d._check("and a notch up again: %.2f; %s" % [w.works_tally(lot)["price"], _says()], absf(w.works_tally(lot)["price"] - 0.6) < 0.01)
	for i in 3:
		s._lets_go(i)
	d._check("let go of, they go by themselves again: the price is %.2f; %s" % [w.works_tally(lot)["price"], _says()], absf(w.works_tally(lot)["price"] - 1.0) < 0.01 and not s.bad)
	w.creative(false)
	await d._until(func(): return not s.d.get("mine", true), 2.0)


## Somebody of whom there is only the head, on the wall, is had back put together.
func _together(s: Screen) -> void:
	_rich(900.0)
	var them := {}
	for q: Dictionary in w.works_there():
		if int(q["id"]) > 0 and q["what"] == "head" and q["how"] == "kept" and q["where"] == "vault":
			var c: Dictionary = w.works_card(lot, int(q["lot"]))
			if not c.is_empty() and c["whole"] > 0.0:
				them = c
				break
	if them.is_empty():
		d._because("nobody is on the wall who could be put together: there is no trunk on the pegs")
		return
	s._open(int(them["lot"]))
	s._look()
	await d._wait(0.2)
	var had := _coins()
	await d._click("whole")
	d._check("%s is to be put together again, for %.2f: %s" % [them["name"], had - _coins(), _says()], absf(had - _coins() - them["whole"]) < 0.02 and not s.bad)
	var who := int(them["id"])
	await _on(1800.0, func(): return int(w.droid(who).get("owner", 0)) == 1)
	d._check("and stands there: %s; %s" % [w.droid(who).get("body", ""), _how(int(them["lot"]))], int(w.droid(who).get("owner", 0)) == 1 and w.droid(who)["parts"].has("torso"))


# ------------------------------------------------------------- whoever has been given up

## Somebody is sold over the scales, and one stands before the drawing and watches what becomes of them: every change in what the ledger says; and that they are where it says, and nowhere twice.
func _mill_follow() -> void:
	if not await _come() or not await _before("weigh"):
		return
	await _nothing_on_me()
	_rich(100.0)
	var id := await _mine({"grade": 4})
	var name := _name(id)
	var s := await _with(id)
	if not d._check("%s goes over the scales" % name, s != null):
		return
	await _signs(s)
	var no := int(s._done.get("lot", 0))
	if not d._check("and has a number: %d" % no, no > 0):
		return
	game.shut_all()
	s = await _page("tally")
	if not d._check("one stands before the drawing", s != null):
		return
	s._open(no)
	var secs := float(game.args.get("secs", "900"))
	var from := _clock()
	var was := ""
	var n := 0
	var wrong := []
	var t := 0.0
	w.live(true, 12.0)
	while t < secs:
		await d._wait(0.3)
		t = _clock() - from
		var c: Dictionary = w.works_card(lot, no)
		if c.is_empty():
			wrong.append("there is no page any more")
			break
		var there: Array = Array(w.works_there()).filter(func(q): return int(q["id"]) == id)
		if there.size() > 1:
			wrong.append("in %d places at once: %s" % [there.size(), there.map(func(q): return q["where"])])
		if c["state"] != was:
			was = c["state"]
			n += 1
			d._because("%5.0f s  %s  [%s]%s" % [t, was, c["letter"], "" if c["next"].is_empty() else "; next: %s" % ", ".join(c["next"].slice(0, 3).map(func(x): return "%s %s" % [x["name"], s._in(x["secs"])]))])
		if c["still"] in ["ended", "went"]:
			break
	w.live(true, EASY)
	var c: Dictionary = w.works_card(lot, no)
	d._check("%s has been followed for %.0f seconds through %d places; what was done: %s" % [name, t, n, ", ".join(c.get("steps", []).map(func(x): return x["text"]))], n > 3 and wrong.is_empty())
	for q in wrong.slice(0, 5):
		d._because(q)
	d._check("and the page that lies open says the same", s.page.get("state", "") == c.get("state", "?") or await d._until(func(): return s.page.get("state", "") == w.works_card(lot, no).get("state", "?"), 3.0))
	await _shuts("the counting-house")


# ------------------------------------------------------------- without a mouse

## Where the pointer goes from there in that direction, as the page has it (`droid_page.gd`).
func _next_from(s: Screen, at: Vector2, way: Vector2) -> Vector2:
	var best := INF
	var to := at
	for h: Array in s._hot:
		if not h[2].is_valid() or h[0].has_point(at):
			continue
		var by: Vector2 = h[0].get_center() - at
		var on := by.dot(way)
		if on >= 4.0 and on + 2.6 * absf(by.dot(way.orthogonal())) < best:
			best = on + 2.6 * absf(by.dot(way.orthogonal()))
			to = h[0].get_center()
	return to


## The arrows, or the cross, until the pointer is on that: by the shortest way there is, as somebody goes who sees the whole page.
func _steer_to(s: Screen, k: String, press: Callable) -> bool:
	for go in 4:
		if s.over == k:
			return true
		var from: Vector2 = s.pointer if s.pointer != Vector2.INF else s.size * 0.5
		var todo := [[from, []]]
		var been := {from.round(): true}
		var ways := []
		while not todo.is_empty() and ways.is_empty():
			var q: Array = todo.pop_front()
			for way: Vector2 in [Vector2.LEFT, Vector2.RIGHT, Vector2.UP, Vector2.DOWN]:
				var to := _next_from(s, q[0], way)
				if been.has(to.round()):
					continue
				been[to.round()] = true
				if s._hot.any(func(h): return h[1] == k and h[2].is_valid() and h[0].has_point(to)):
					ways = q[1] + [way]
					break
				todo.append([to, q[1] + [way]])
		if ways.is_empty():
			d._because("there is no way to \"%s\" with the arrows from %s; it can%s be pressed" % [k, s.over, "" if d._lit(k) else "not"])
			return false
		d._because("%d steps to \"%s\"" % [ways.size(), k])
		for way in ways:
			await press.call(way)
			await d._wait(0.1)
	return s.over == k


func _arrow(way: Vector2) -> void:
	d._type({Vector2.LEFT: KEY_LEFT, Vector2.RIGHT: KEY_RIGHT, Vector2.UP: KEY_UP, Vector2.DOWN: KEY_DOWN}[way])


func _cross(way: Vector2) -> void:
	await d._joy({Vector2.LEFT: JOY_BUTTON_DPAD_LEFT, Vector2.RIGHT: JOY_BUTTON_DPAD_RIGHT, Vector2.UP: JOY_BUTTON_DPAD_UP, Vector2.DOWN: JOY_BUTTON_DPAD_DOWN}[way])


func _mill_keys() -> void:
	if await _come():
		await _by_hand("the keys", _arrow, func(): d._type(KEY_ENTER), func(a: String): await d._press(a))


func _mill_pads() -> void:
	if await _come():
		await _by_hand("a controller", _cross, func(): await d._joy(JOY_BUTTON_A), func(a: String): await d._by_pad(a))


## One of one's own is sold, one pulls a lever, and buys an arm: with that in one's hands and nothing else.
func _by_hand(what: String, steer: Callable, enter: Callable, press: Callable) -> void:
	await _nothing_on_me()
	_rich(200.0)
	# ---- the Intake
	await _before("weigh")
	var id := await _mine({"grade": 3})
	await _before("weigh")
	await press.call("use")
	var s: Screen = null
	if d._check("with %s one opens the Intake" % what, await d._until(func(): return game.screen != null and String(game.screen.name) == "works_intake" and game.screen.age > 0.3 and game.screen.d["with"].size() > 0, 5.0)):
		s = game.screen
		d._check("goes to a square, and puts one's mark in it", await _steer_to(s, "tickoff", steer) and await _pressed(enter, func(): return s.ticks["off"]))
		var had := _coins()
		d._check("and signs at the foot of it: %s" % s.over, await _steer_to(s, "sign", steer) and await _pressed(enter, func(): return not s._done.is_empty()) and _coins() != had and int(w.droid(id)["owner"]) == 0)
	await press.call("menu") if what == "the keys" else await d._joy(JOY_BUTTON_B)
	d._check("and puts it away", await d._until(func(): return game.screen == null, 2.0))
	game.shut_all()
	# ---- a lever
	await _before("header")
	await press.call("use")
	if d._check("opens a desk", await d._until(func(): return game.screen != null and String(game.screen.name) == "works_desk" and game.screen.age > 0.3, 5.0)):
		s = game.screen
		for go in 40:
			if not String(w.works_try_out(lot, "header", "ring")["word"]).begins_with("It is at something"):
				break
			await d._wait(0.3)
		s._look()
		d._check("sets a lever", await _steer_to(s, "lever:ring", steer) and await _pressed(enter, func(): return s.chosen == "ring"))
		w.creative(true)
		if not await d._until(func(): return d._lit("go"), 4.0):
			d._because("it cannot be pulled: %s; %s" % [s.d["words"], _lever_of(s, "ring").get("why", "")])
			w.works_try_out(lot, "header", "ring")
			s._look()
		d._check("and pulls", await _steer_to(s, "go", steer) and await _pressed(enter, func(): return s.d["state"] == "work" and s.d["option"] == "ring"))
		w.creative(false)
	game.shut_all()
	# ---- the Store
	game.open("works_store", {"lot": lot})
	await d._until(func(): return game.screen.age > 0.35, 3.0)
	await _at_the_counter()
	s = game.screen
	if s:
		d._check("walks along the shelves", await _steer_to(s, "thing1", steer) and await _pressed(enter, func(): return s._those().size() < 2 or s.pick == s._those()[1]["key"]))
		var n := _bag(func(_x): return true).size()
		d._check("and has something for it: %s" % s._it().get("name", ""), await _steer_to(s, "buy", steer) and await _pressed(enter, func(): return _bag(func(_x): return true).size() > n))
	game.shut_all()
	await _nothing_on_me()


func _pressed(enter: Callable, done: Callable) -> bool:
	await enter.call()
	return await d._until(done, 3.0)


## Somewhere in the shop, so that one can have what is there; the page stays open.
func _at_the_counter() -> void:
	var at: Vector3 = w.works_house(int(black))["posts"].filter(func(q): return q["id"] == "store")[0]["at"]
	w.player_at(w.works_spot(Vector3(at.x, 1.0, at.z), false) + Vector3(0, 0.1, 0))
	await d._wait(0.3)


# ------------------------------------------------------------- when it is not as it ought to be

func _mill_odd() -> void:
	if not await _come():
		return
	await _nothing_on_me()
	_rich(0.0)
	await _no_money()
	await _no_room()
	await _somebody_goes()
	await _as_one_likes()


## Without a coin.
func _no_money() -> void:
	await _before("weigh")
	var id := await _mine({"grade": 3})
	var s := await _with(id)
	if d._check("without a coin, at the scales", s != null):
		await d._click("howkeep")
		await d._wait(0.1)
		d._check("nobody is kept for nothing: %s" % _tip(s, "sign"), not d._lit("sign") and _tip(s, "sign") != "")
		await d._click("howleave")
		await d._click("tickoff")
		await d._wait(0.1)
		d._check("and mercy is not to be had on tick: %s" % _tip(s, "sign"), not d._lit("sign") and _tip(s, "sign") != "")
		await d._click("howsell")
		await d._wait(0.1)
		d._check("but out of what is given for them", d._lit("sign"))
	game.shut_all()
	w.tweak(id, "kill", 1.0)
	await _at_the_counter()
	game.open("works_store", {"lot": lot})
	await d._until(func(): return game.screen.age > 0.35, 3.0)
	d._check("in the Store one can look: %s" % _tip(game.screen, "buy"), not d._lit("buy") and _tip(game.screen, "buy") != "")
	game.shut_all()
	s = await _page("tally")
	if s:
		for q: Dictionary in w.works_there():
			if int(q["id"]) > 0 and int(q["lot"]) > 0 and float(w.works_card(lot, int(q["lot"])).get("costs", 0.0)) > 0.0:
				s._open(int(q["lot"]))
				break
		s._look()
		await d._wait(0.2)
		d._check("and nobody is had back for nothing: %s; %s" % [_tip(s, "back"), _tip(s, "tip")], not d._lit("back") and not d._lit("tip") and _tip(s, "back") != "")
	game.shut_all()


## What a thing on a page says of itself.
func _tip(s: Screen, k: String) -> String:
	for h: Array in s._hot:
		if h[1] == k:
			return h[4]
	return ""


## With a bag that is full to the brim.
func _no_room() -> void:
	_rich(400.0)
	for i in 60:
		if not w.slots("me").has(null):
			break
		w.part_gain(w.part_new({"class": "basic", "model": 0, "seat": "right_arm", "grade": 2, "seed": 300 + i})["lump"])
	d._check("the bag is full: %d places" % w.slots("me").size(), not w.slots("me").has(null))
	await _before("weigh")
	var id := await _mine({"grade": 3})
	var s := await _with(id)
	if s:
		await d._click("dues")
		d._check("a list does not go in any more: %s" % _says(), s.bad)
		await _signs(s)
		d._check("whoever is sold is sold all the same: %s; %s" % [_says(), " / ".join(game.hud.notes.rows.map(func(r): return r["text"]))], int(w.droid(id)["owner"]) == 0 and int(s._done.get("lot", 0)) > 0)
	game.shut_all()
	await _at_the_counter()
	game.open("works_store", {"lot": lot, "board": "parts"})
	await d._until(func(): return game.screen.age > 0.35, 3.0)
	s = game.screen
	var had := _coins()
	await d._click("buy")
	d._check("a part is not had, and costs nothing: %s" % _says(), s.bad and _coins() == had)
	game.shut_all()
	s = await _page("tally")
	if s:
		await d._click("books")
		d._check("and the books are not closed: %s" % _says(), s.bad)
	game.shut_all()
	await _nothing_on_me()


## Whoever one looks at is dead, or somebody else has them, in the middle of it.
func _somebody_goes() -> void:
	await _before("weigh")
	var id := await _mine({"grade": 3})
	var s := await _with(id)
	if s:
		w.tweak(id, "kill", 1.0)
		await d._wait(0.8)
		d._check("whoever is on the form dies: they are not on it any more, and on it is %s" % s._it().get("name", "nobody"), int(s._it().get("id", 0)) != id and not s.d["with"].any(func(h): return int(h["id"]) == id) and (not s._it().is_empty() or not d._lit("sign")))
	game.shut_all()
	# ---- in a machine
	s = await _page("header")
	if s:
		var r := {}
		for go in 40:
			r = w.works_try_out(lot, "header", "ring")
			if not String(r["word"]).begins_with("It is at something"):
				break
			await d._wait(0.3)
		var who := int(r["id"])
		s._look()
		w.creative(true)
		await d._click("lever:ring")
		await d._click("go")
		await d._until(func(): return s.d["state"] == "work", 3.0)
		w.creative(false)
		w.tweak(who, "kill", 1.0)
		await d._wait(1.0)
		d._check("whoever is in it dies: %s, %s; %s" % [s.d["state"], s._who().get("name", "nobody"), s.d["words"]], int(s._who().get("id", 0)) != who)
		d._check("and one can still hold it, and let it go on", (await d._click("hold")) and await d._until(func(): return s.d["state"] == "held", 3.0) and (await d._click("go")) and await d._until(func(): return s.d["state"] in ["work", "idle", "waits"], 3.0))
		var turn := int(s.d.get("slip", {}).get("turn", 0))
		# (a moment later the house may have begun with the next one)
		var over := [false]
		await _on(90.0, func(): over[0] = over[0] or s.d["state"] in ["idle", "waits"] or int(s.d.get("slip", {}).get("turn", 0)) != turn; return over[0])
		d._check("it comes to an end: %s (%s, %.0f of %.0f seconds)" % [s.d["words"], s.d["state"], s.d["t"], s.d["long"]], over[0])
	game.shut_all()
	# ---- in the Store
	await _at_the_counter()
	game.open("works_store", {"lot": lot, "board": "heads"})
	await d._until(func(): return game.screen.age > 0.35, 3.0)
	s = game.screen
	if s.board == "heads" and int(s._it().get("id", 0)) > 0:
		var who := int(s._it()["id"])
		w.tweak(who, "kill", 1.0)
		var word: String = w.works_buy(lot, "who:%d" % who)["word"]
		d._check("whoever is under the lamp is not there any more: %s" % word, word != "" and await d._until(func(): return int(s._it().get("id", 0)) != who, 3.0))
	game.shut_all()


## In creative mode one can do it from anywhere, and nobody says anything about it.
func _as_one_likes() -> void:
	game.creative(true)
	await d._wait(0.3)
	w.player_at(house["entry"] + Vector3(0, 0.6, 0))
	await d._wait(0.3)
	for st in ["header", "cuber"]:
		game.open("works_desk", {"lot": lot, "st": st})
		await d._until(func(): return game.screen.age > 0.35, 3.0)
		var s: Screen = game.screen
		await d._click("red")
		d._check("in creative mode the red one of %s can be struck from the street: %s" % [st, _says()], w.works_desk(lot, st)["state"] == "struck")
		await d._wait(0.3)
		await d._click("red")
		d._check("and drawn out again", w.works_desk(lot, st)["state"] != "struck" and s.d.size() > 0)
		game.shut_all()
	game.creative(false)
