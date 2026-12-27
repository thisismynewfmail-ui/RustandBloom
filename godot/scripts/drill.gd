extends Node
## Every control that matters, pressed in order by somebody who knows what they are doing,
## and a look at whether it did what it should. (`soak.gd` is the other one: no idea at all.)
##   godot --headless --path godot -- play drill seed=5 culture=0
## Only a part of it: `drill=map`, or several with commas (iron jar words things arms gardener glass wheels map blaze). With `far`
## the map is tried for every capital there is, which takes a few minutes.
## Ends with "drilled: 0 failed", or says what did.

var game: Node
var bad := 0


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	Prefs.quiet = true
	# (`patience=900` seconds, for a machine that is busy with something else)
	if not await _until(func(): return game.playing, float(game.args.get("patience", "150"))):
		_check("the world opens", false)
	else:
		await _wait(3.0)
		var part := Array(String(game.args.get("drill", "")).split(",", false))
		var all := {"iron": _iron, "jar": _jar, "words": _words, "things": _things, "arms": _arms, "gardener": _gardener, "glass": _glass, "wheels": _wheels, "map": _chart, "blaze": _blaze}
		for k: String in all:
			if k in part or not part.any(func(q): return all.has(q)):
				await all[k].call()
	print("drilled: %d failed" % bad)
	get_tree().quit(1 if bad > 0 else 0)


# ------------------------------------------------------------- what is checked

## The map, and everything on it that can be pressed; and then there and back again.
func _chart() -> void:
	var w: BloomWorld = game.world
	await _press("map")
	var m: Screen = game.screen
	if not _check("M opens the map", m != null and String(m.name).begins_with("map")):
		return
	await _wait(0.6)
	var me := Vector2(w.player_spot().x, w.player_spot().z)
	var at_me := func() -> bool: return (game.screen.mid * game.screen.WORLD).distance_to(me) * game.screen._v.size.y * game.screen.zoom / game.screen.WORLD < 6.0
	_check("with oneself in the middle of it", at_me.call())
	# ---- closer, and further off
	var spot: Vector2 = m._v.get_center() + Vector2(m._v.size.x * 0.17, m._v.size.y * 0.21)
	var under: Vector2 = m._at(spot)
	var was: float = m.zoom
	for i in 3:
		_mouse(spot, MOUSE_BUTTON_WHEEL_UP)
		await _wait(0.1)
	await _wait(0.7)
	_check("the wheel looks closer (%.1f to %.1f)" % [was, m.zoom], m.zoom > was * 1.5)
	_check("and what is under the pointer stays there (%.1f px)" % ((m._at(spot) - under).length() * m._v.size.y * m.zoom / m.WORLD), (m._at(spot) - under).length() * m._v.size.y * m.zoom / m.WORLD < 3.0)
	was = m.zoom
	_type(KEY_MINUS)
	await _wait(0.6)
	_check("minus looks from further off", m.zoom < was * 0.8)
	was = m.zoom
	_push("in")
	await _wait(0.6)
	_check("and the key with the glass on it closer", m.zoom > was * 1.3)
	# ---- pushed about
	var mid: Vector2 = m.mid
	await _drag(m._v.get_center() + Vector2(60, 60), Vector2(150, -90))
	_check("dragging pushes it along", m.mid.x < mid.x and m.mid.y > mid.y)
	_push("centre")
	await _wait(0.6)
	_check("and a key brings one back", at_me.call())
	_push("all")
	await _wait(1.0)
	_check("the whole world fits", m.zoom < 1.05)
	# ---- the key
	var n := 0
	for i in 5:
		m.page = i
		await _wait(0.12)
		n += int(m._hot.any(func(h): return String(h[1]).begins_with("key:")))
	_check("the key has five pages (%d)" % n, n == 5)
	m.page = 0
	var sum: int = m._entries().reduce(func(a, e): return a + e[4], 0)
	_check("and counts what is there (%d of %d)" % [sum, m.places.size()], sum == m.places.size() and sum > 8)
	var some: Array = m._entries().filter(func(e): return e[4] > 0).map(func(e): return e[0])
	await _wait(0.5)
	_push("key:towns:%d" % some[0])
	await _wait(0.5)
	_check("one kind, and only that", m.places.all(func(p): return m._place_shown(p) == (p["sort"] == some[0])))
	_push("key:towns:%d" % some[1])
	await _wait(0.5)
	_check("one more kind, and both", m.places.all(func(p): return m._place_shown(p) == (p["sort"] in [some[0], some[1]])))
	_push("key:towns:%d" % some[1])
	await get_tree().process_frame
	_push("key:towns:%d" % some[1])
	await _wait(0.1)
	_check("twice, and that alone", m.places.all(func(p): return m._place_shown(p) == (p["sort"] == some[1])))
	_push("key:towns:%d" % some[1])
	await _wait(0.5)
	_check("and once more for everything", m.places.all(func(p): return m._place_shown(p)))
	_check("explorers are on it (%d parties)" % m._life_of("party"), m._life_of("party") > 0)
	# ---- pins and addresses
	var pins: int = w.map_pins().size()
	_push("centre")
	await _wait(0.6)
	var by: Vector2 = m._v.get_center() + Vector2(24, 170)
	_mouse(by, MOUSE_BUTTON_RIGHT)
	await _wait(0.3)
	_check("the right button puts a pin in", w.map_pins().size() == pins + 1)
	await _wait(1.2)
	_check("which shows on the compass", game.marks().any(func(q): return q["icon"] == "pin" and String(q["name"]).begins_with("Pin")))
	_mouse(by, MOUSE_BUTTON_RIGHT)
	await _wait(0.3)
	_check("and takes it out again", w.map_pins().size() == pins)
	var told: Array = m.places.filter(func(p): return p["ken"] == 1 and not p["gone"])
	m._choose(told[0], "place")
	await _wait(0.2)
	_push("bookmark")
	await _wait(0.2)
	_check("a place can be written into the book", w.map_books().any(func(b): return b["place"] == told[0]["id"]))
	m.pick = {}
	_push("book0")
	await _wait(0.9)
	_check("and the book finds it on the map", m.pick.get("id", -1) == told[0]["id"] and (m.mid * m.WORLD).distance_to(Vector2(told[0]["at"].x, told[0]["at"].z)) < 900.0)
	_push("bookmark")
	await _wait(0.2)
	_check("and it can be struck out", w.map_books().is_empty())
	_push("walk")
	await _wait(0.3)
	_check("one cannot travel where one has never been: %s" % m.quote["why"], m.going.is_empty() and "never" in m.quote["why"])
	# ---- as one left it
	m._zoom(7.0 / m.want)
	await _wait(0.6)
	game.shut_all()
	await _wait(0.3)
	await _press("map")
	m = game.screen
	await _wait(0.5)
	_check("opened again it is as close as it was (%.1f), and one is in the middle" % m.zoom, absf(m.zoom - 7.0) < 0.2 and at_me.call())
	# ---- and off
	var id: int = await _collared()
	m = game.screen
	var to := []
	for k in [["metropolis", 1 if not game.args.has("far") else 9], ["city", 1 if not game.args.has("far") else 9], ["village", 1], ["hamlet", 1]]:
		var c := 0
		for p in w.places():
			var q: Array = m.places.filter(func(r): return r["id"] == p["id"])
			if c < k[1] and not p["gone"] and p["folk"] > 0 and not q.is_empty() and q[0]["what"] == k[0] and Vector2(p["at"].x, p["at"].z).distance_to(me) > 700.0:
				to.append(p["id"])
				c += 1
	var new: int = w.show_new_place()
	_check("a place is founded", new > 0)
	to.append(new)
	for i in to.size():
		w.map_learn(to[i], 3)
		if game.screen == null:
			await _press("map")
		m = game.screen
		await _wait(0.4)
		m._look()
		var there: Dictionary = m._by_id(to[i])
		m._choose(there, "place")
		await _wait(0.2)
		if not _check("one can go to %s, a %s of %s: %s" % [there.get("name", "?"), there.get("what", "?"), there.get("people_name", "?"), m.quote.get("why", "")], m.quote.get("why", "x") == ""):
			continue
		var t0: float = await _time()
		var hours: float = m.quote["foot"]
		_push("walk")
		var ok := await _until(func(): return game.screen == null, 240.0)
		var took: float = (await _time() - t0) / 60.0
		_check("and gets there, in %.0f hours of the world's time" % hours, ok and absf(took - hours) < 1.5)
		await _wait(1.2)
		var a: Vector3 = w.player_spot()
		var d: float = Vector2(a.x, a.z).distance_to(Vector2(there["at"].x, there["at"].z))
		_check("standing in it (%.0f m from the middle), on the ground, not in a wall" % d, d < there["radius"] + 30.0 and a.distance_to(w.settle(a)) < 0.8)
		await _wait(0.6)
		# (whoever is on the other end of a chain may have tugged one off the kerb)
		var b: Vector3 = w.player_spot()
		_check("and not falling", b.distance_to(a) < 5.0 and absf(b.y - w.settle(b).y) < 0.6)
		_check("with the sky overhead", w.clear_to(a + Vector3(0, 1.7, 0), Vector3.UP, 40.0) > 30.0)
		if i == 0 and id > 0:
			_check("and whoever one led comes too (%.1f m)" % _gap(id), _gap(id) < 4.5)
	game.shut_all()
	await _wait(0.4)


## Everything that weapons do to the air, to walls and to people, all of it at once and in front of one: whatever is
## missing from it says so, and it may not cost much.
func _blaze() -> void:
	var w: BloomWorld = game.world
	var b = game.fx.blaze
	var air: BloomBlaze = b.air
	var at: Vector3 = game.player.cam.global_position + game.player.look_dir() * Vector3(3, 0, 3)
	var how: Dictionary = b.How
	var ground := int(air.under(w, at).x)
	for k in b.Mixes.ALL:
		b._toss(k, at, Vector3.UP, Color.SKY_BLUE, 1.0, 0, ground)
	await _wait(0.15)
	var n: Dictionary = air.count()
	_check("a hundred mixtures are thrown (%d grains, %d puffs, %d plates)" % [n["grains"], n["puffs"], n["plates"]], n["grains"] > 200 and n["puffs"] > 200)
	var floor_at: Vector3 = w.settle(at)
	for h in how.values():
		b.take({"kind": "scar", "at": floor_at + Vector3((h % 5) * 0.8 - 1.6, 0, (h / 5) * 0.8), "normal": Vector3.UP, "on": ground, "how": h, "size": 0.7})
		b.take({"kind": "strike", "who": 0, "part": "chest", "dir": Vector3.FORWARD, "force": 0.5, "how": h, "at": at})
		b.take({"kind": "hurt", "part": "chest", "force": 0.3, "how": h})
	await _wait(0.4)
	_check("and leave their marks (%d pieces)" % air.count()["scars"], air.count()["scars"] > 10)
	b.take({"kind": "burst", "at": at, "how": how["BLAST"], "size": 3.0})
	b.air.leap(PackedVector3Array([at, at + Vector3(2, 0, 0), at + Vector3(2, 0, 2)]), 0, Color.SKY_BLUE, 1.0, 0.4)
	await _wait(0.2)
	_check("current goes from one to the next (%d bolts)" % air.count()["bolts"], air.count()["bolts"] > 0)
	await _wait(1.5)
	_check("and all of it is done in %.2f ms a frame" % air.count()["ms"], air.count()["ms"] < 4.0)


## What time it is, as soon as anybody will say.
func _time() -> float:
	await _until(func(): return not game.world.me().is_empty(), 5.0)
	return game.hud.me["t"] if game.world.me().is_empty() else game.world.me()["t"]


## Somebody on the end of a chain, to be taken along.
func _collared() -> int:
	game.shut_all()
	await _wait(0.3)
	var id: int = await _find()
	await _press("slot8")
	await _up_to(id)
	await _press("alt")
	await _until(func(): return game.world.chained() == id, 2.0)
	var on: int = game.world.chained()
	await _press("map")
	await _wait(0.4)
	return on


## The mouse itself: one press of a button somewhere on the open window.
func _mouse(at: Vector2, b: MouseButton, down := true, up := true) -> void:
	for v in [true, false]:
		if v and not down or not v and not up:
			continue
		var e := InputEventMouseButton.new()
		e.button_index = b
		e.pressed = v
		e.position = at
		e.global_position = at
		game.screen._gui_input(e)


func _drag(at: Vector2, by: Vector2) -> void:
	var m: Screen = game.screen
	_mouse(at, MOUSE_BUTTON_LEFT, true, false)
	for i in 8:
		var e := InputEventMouseMotion.new()
		e.position = at + by * (i + 1) / 8.0
		e.relative = by / 8.0
		m._gui_input(e)
		m.pointer = e.position
		await get_tree().process_frame
		await get_tree().process_frame
	_mouse(at + by, MOUSE_BUTTON_LEFT, false, true)
	m.pointer = Vector2.INF


func _type(k: Key) -> void:
	for v in [true, false]:
		var e := InputEventKey.new()
		e.physical_keycode = k
		e.keycode = k
		e.pressed = v
		Input.parse_input_event(e)


## A thing to ride, and everything one does with it.
func _wheels() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	var c: int = int(game.args.get("culture", "0"))
	var kind: String = ["cart", "coach", "bicycle", "bicycle", "cart", "handcart", "cart", "handcart", "cart", "handcart"][c]
	# somewhere with room for it: the first clear spot round about
	var from: Vector3 = w.player_spot()
	var id := 0
	for go in 16:
		var a := go * 0.79
		var at: Vector3 = w.settle(from + Vector3(cos(a), 0, sin(a)) * (4.0 + go * 0.7))
		id = w.loose_wheels(kind, at, a, c, 2, 77 + go)
		if await _until(func(): return int(w.wheels_near(at, kind).get("id", 0)) == id, 3.0):
			break
	var it: Dictionary = w.wheels_near(from, kind)
	if not _check("a %s stands there" % kind, id > 0 and not it.is_empty()):
		return
	it = w.wheels_near(w.player_spot(), kind)
	w.player_at(w.settle(it["door"]))
	await _wait(0.25)
	p.look_at_point(it["sill"])
	await _wait(0.25)
	_check("one can point at it: %s" % p.aimed.get("name", "nothing"), p.aimed.get("kind", "") == "wheels")
	await _press("use")
	if not _check("E gets on", await _until(func(): return p.move.get("riding", false), 2.0)):
		print("        it offers ", p.aimed.get("verbs", []), " and says ", game.hud.toasts)
		return
	await _wait(0.4)
	_check("and it is one's own to drive", p.ride.get("seat", 9) == 0 and p.ride["name"] == kind)
	var was: Vector3 = w.player_spot()
	var got := 0.0
	# forwards, and if there is a wall there, backwards
	for k in ["forward", "back"]:
		await _press(k, 2.6)
		got = maxf(got, was.distance_to(w.player_spot()))
	_check("W and S drive it (%.1f m)" % got, got > 1.0)
	await _press("jump", 1.2)
	_check("Space holds it", await _until(func(): return p.move.get("speed", 9.0) < 0.4, 4.0))
	var lit: bool = p.ride["lit"]
	await _press("lantern")
	_check("L is the lantern", await _until(func(): return p.ride["lit"] != lit, 1.0))
	await _press("bell")
	await _press("chase")
	_check("V looks on from behind", p.third == 1 and p.cam.global_position.distance_to(p.move["eye"]) > 1.0)
	await _press("chase")
	await _press("use")
	if _check("E gets off again", await _until(func(): return not p.move.get("riding", false), 2.0)):
		await _wait(0.4)
		var here: Vector3 = w.player_spot()
		_check("beside it, and not in a wall", here.distance_to(w.settle(here)) < 0.8 and here.distance_to(w.wheels_near(here, kind)["at"]) < 5.0)
	_check("and it stays where it was left", w.wheels_near(w.player_spot(), kind).get("id", 0) == id)


func _iron() -> void:
	var w: BloomWorld = game.world
	var id: int = await _find()
	await _press("slot8")
	_check("the collar is in slot 8", game.player._holds("NPC collar"))
	await _up_to(id)
	await _press("alt")
	_check("right mouse closes it round their neck", await _until(func(): return w.chained() == id, 2.0))
	_check("and they know it", w.person(id)["collared"])
	# off down the street with them
	w.god(true)
	game.player.yaw += PI
	var from: Vector3 = w.player_spot()
	# (the strong and the stubborn haul back: it is how far one got that counts, not where one ends)
	var got := 0.0
	for i in 10:
		await _press("forward", 0.5)
		got = maxf(got, from.distance_to(w.player_spot()))
	var gap: float = _gap(id)
	_check("walking off, they are never further than the chain is long (%.1f m)" % gap, gap < 3.9)
	_check("and one does get somewhere (%.1f m)" % got, got > 0.6)
	await _press("attack", 3.0)
	_check("held, the left button hauls them in (%.1f m)" % _gap(id), _gap(id) < 2.1)
	await _press("attack")
	await _press("drop")
	_check("Q lets go of the end", w.chained() == 0 and w.person(id)["collared"])
	await _press("drop")
	_check("and picks it up again", w.chained() == id)
	await _up_to(id)
	await _press("alt")
	if not _check("right mouse takes it off", await _until(func(): return w.chained() == 0 and not w.person(id)["collared"], 2.0)):
		print("        looking at ", game.player.aimed.get("kind", "nothing"), " ", game.player.aimed.get("name", ""), ", ", snappedf(game.player.aimed.get("dist", 0.0), 0.1), " m, for ", id, " who is ", snappedf(_gap(id), 0.1), " m away: ", w.person(id)["status"], "; standing at ", w.player_spot())
	_check("and it is remembered", w.talk_log(id).any(func(e): return e["by"] == "deed"))
	var child: int = await _find(false)
	if child > 0:
		await _up_to(child)
		await _press("alt")
		_check("never a child", w.chained() == 0)


func _jar() -> void:
	var w: BloomWorld = game.world
	await _press("creative")
	_check("F4 is creative mode", w.is_creative())
	var full := func(): return Array(w.me()["needs"]).min() > 0.99 and w.me()["wind"] > 0.99
	_check("and everything is full", await _until(full, 2.0))
	var id: int = await _find()
	await _up_to(id)
	await _press("capsule")
	_check("J draws them into the jar", await _until(func(): return w.canister().size() == 1, 2.0))
	_check("and they are not in the street any more", w.who_near(0) != id)
	await _wait(1.5)
	await _press("back", 1.0)
	# at the ground a step or two ahead, and at nobody: J at somebody would draw them in too
	for go in 12:
		game.player.pitch = -0.75
		await _wait(0.12)
		if game.player.aimed.get("kind", "") != "person":
			break
		game.player.yaw += 0.6
	await _press("capsule")
	if not _check("J sets them down again", await _until(func(): return w.canister().is_empty(), 2.0)):
		print("        because: ", w.capsule(), " looking at ", game.player.aimed.get("kind", "nothing"), " from ", w.player_spot())
	_check("where one is looking (%.1f m)" % _gap(id), await _until(func(): return _gap(id) < 4.5, 1.0))
	await _press("creative")
	_check("F4 again, and it is over", not w.is_creative())


func _words() -> void:
	var w: BloomWorld = game.world
	var id: int = await _find()
	await _up_to(id)
	await _press("use")
	if not _check("E opens the talk window", await _until(func(): return game.screen != null and String(game.screen.name).begins_with("meet"), 2.0)):
		return
	await _wait(0.5)
	game.screen.words = "Good day to you."
	game.screen._type()
	_check("what is typed is on the page", await _until(func(): return w.talk_log(id).any(func(e): return e["text"] == "Good day to you."), 2.0))
	_check("and is answered", await _until(func(): return w.talk_log(id)[-1]["by"] == "them", 20.0))
	var n: int = w.talk_log(id).size()
	game.shut_all()
	await _wait(0.6)
	_check("it shuts", game.screen == null)
	game.meet(id)
	await _wait(0.6)
	_check("and what was said is still there (%d lines)" % n, w.talk_log(id).size() >= n and game.screen.log.size() >= n)
	game.shut_all()
	await _wait(0.4)


## Furniture and goods: out of the bag and onto the ground, a cup set on a table, drunk up and
## broken, a lamp put out, a chair sat in.
func _things() -> void:
	var w: BloomWorld = game.world
	if not _check("there is a bit of ground to furnish", await _ground()):
		return
	await _hold_up("table")
	await _press("alt")
	_check("right mouse stands a table there", await _sight("table"))
	_check("and it is out of the bag", not _has("table"))
	await _hold_up("mug of coffee")
	_check("over a table a mug would be put down (%s)" % game.player.aimed.get("hand", ""), game.player.aimed.get("hand", "") == "Put it down")
	await _press("alt")
	_check("and it stands on it", await _sight("mug of coffee"))
	await _press("use")
	await _press("use")
	_check("E drinks it, in two swallows", await _until(func(): return _at() == "empty mug", 1.5))
	await _press("attack")
	_check("and the left button breaks it", not await _sight("empty mug"))
	await _sight("table")
	await _hold_up("candelabra")
	await _press("alt")
	_check("there is room for a light", await _sight("candelabra"))
	var was: String = _verb()
	await _press("use")
	_check("it is put out (%s, %s)" % [was, _verb()], await _until(func(): return _verb() != was and _verb() != "", 1.5))
	await _press("other")
	_check("and picked up again", await _until(func(): return _has("candelabra"), 1.5))
	# (there is one place left on the belt, and it is wanted)
	await _sight("table")
	await _press("alt")
	game.player.yaw += PI
	if await _ground():
		await _hold_up("armchair")
		await _press("alt")
		if _check("an armchair goes where one looks", await _sight("armchair")):
			await _press("use")
			_check("and one sits down in it", await _until(func(): return w.is_seated(), 1.5))
			await _press("forward", 0.4)
			_check("and gets up again", await _until(func(): return not w.is_seated(), 2.0))


## A weapon: in the hand, let off, loaded, thrown down, looked at where it lies, left there, and picked up again.
func _arms() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	await _press("slot7")
	_check("the shock stick is in slot 7, and comes to hand", await _until(func(): return p.hold.get("arm", false) and p.hold.get("cross", "") == "prod", 3.0))
	_check("it hums when the button is held down", await _held_down("attack", func(): return p.hold.get("charge", 0.0) > 0.5))
	# a rifle in particular, and what goes into it
	var l: Dictionary = w.arm_lists()
	var it: Dictionary = w.arm_roll({"class": Array(l["class"]).find("rifle"), "maker": 0, "grade": 4, "load": 0}, 11)
	if not _check("somebody makes rifles: %s" % it.get("name", "nobody"), it.has("tone")):
		return
	_check("its card says what it does", UI.arm(it, w).get("stats", []).size() > 6 and UI.arm_card(null, Vector2.ZERO, it, w) > 200.0)
	_check("and there is a picture of it", await _until(func(): return w.arm_picture(it["look"], 344, 100) != null and w.arm_icon(it["look"], 50) != null, 5.0))
	w.arm_gain(it["look"])
	if not _check("it is on the belt", await _until(func(): return _has(it["name"]), 2.0)):
		return
	await _take(it["name"])
	_check("and in the hand", await _until(func(): return p.hold.get("gun", false) and int(p.hold.get("look", 0)) == it["look"], 3.0))
	_check("the right button brings it up to the eye", await _held_down("alt", func(): return p.hold.get("raised", false) and game.hud.scoped))
	var was: int = p.hold["load"]
	p.pitch = 0.5
	_check("the left one lets it off (%d in it)" % was, await _held_down("attack", func(): return p.hold["load"] < was))
	await _wait(1.6)
	await _press("shape")
	_check("R loads it", await _until(func(): return p.hold["load"] == was, 9.0))
	# down with it
	if not _check("there is a bit of ground to put it on", await _ground()):
		return
	await _press("drop")
	await _wait(1.4)
	_check("thrown away, it is out of the hand", not p.hold.get("arm", false) and not _has(it["name"]))
	var seen := 0
	for i in 40:
		var v = w.loose_things()
		seen += int(v == null or v.any(func(t): return t.get("look", 0) == it["look"]))
		await get_tree().process_frame
	_check("and lies there without going away (%d of 40 looks)" % seen, seen == 40)
	_check("one can look at it", await _sight(it["name"]) and p.aimed.get("item", {}).get("look", 0) == it["look"])
	var eyes := Vector2(p.pitch, p.yaw)
	await _press("forward", 0.5)
	await _wait(1.5)
	_check("and walk over it, and it stays where it is", not _has(it["name"]))
	await _press("back", 0.6)
	p.pitch = eyes.x
	p.yaw = eyes.y
	await _sight(it["name"])
	await _press("use")
	_check("until E picks it up", await _until(func(): return _has(it["name"]), 1.5))
	# (and out of the way of whatever comes after)
	await _take(it["name"])
	await _press("drop")
	await _press("slot1")
	await _wait(0.6)


## Hold a button down until something comes of it, or does not.
func _held_down(a: String, f: Callable, secs := 2.5) -> bool:
	_key(a, true)
	var ok: bool = await _until(f, secs)
	_key(a, false)
	await _wait(0.3)
	return ok


## Cast about a little until the crosshair is on something of that name.
func _sight(n: String) -> bool:
	var p := Vector2(game.player.pitch, game.player.yaw)
	for go in 40:
		var r := 0.03 * sqrt(go)
		game.player.pitch = p.x + 0.04 * minf(go, 6.0) * 0.3 + r * sin(go * 2.4)
		game.player.yaw = p.y + r * cos(go * 2.4)
		await _wait(0.1)
		if _at() == n:
			return true
	game.player.pitch = p.x
	game.player.yaw = p.y
	return false


## What the crosshair is on, and what E would do.
func _at() -> String:
	return game.player.aimed.get("name", "")


func _verb() -> String:
	var v: PackedStringArray = game.player.aimed.get("verbs", PackedStringArray())
	return v[0] if v.size() > 0 else ""


func _has(n: String) -> bool:
	return game.world.me().get("belt", []).any(func(s): return s is Dictionary and s["name"] == n)


## Look at open ground a step or two ahead, whichever way there is some.
func _ground() -> bool:
	for go in 24:
		game.player.pitch = -0.85
		await _wait(0.12)
		var a: Dictionary = game.player.aimed
		if a.get("kind", "") == "block" and a.get("dist", 0.0) > 1.2 and a.get("top", false):
			return true
		game.player.yaw += 0.5
		if go % 8 == 7:
			await _press("back", 0.6)
	return false


## One of these, and in the hand.
func _hold_up(n: String) -> void:
	game.world.gain(n, 1)
	await _until(func(): return _has(n), 1.0)
	await _take(n)


## Whatever it is on the belt, in the hand.
func _take(n: String) -> void:
	# (as the screen has it: the simulation may be busy, and says nothing then)
	var at := func() -> int: return Array(game.hud.me.get("belt", [])).find_custom(func(q): return q is Dictionary and q["name"] == n)
	if await _until(func(): return at.call() >= 0, 1.5):
		await _press("slot%d" % (at.call() + 1))
	await _wait(0.2)


func _gardener() -> void:
	var w: BloomWorld = game.world
	var id: int = await _find()
	await _press("admin")
	if not _check("F6 opens the gardener's view", await _until(func(): return game.screen != null and String(game.screen.name).begins_with("admin"), 2.0)):
		return
	game.screen._choose(id)
	await _wait(0.4)
	for k in ["god", "paused", "sated"]:
		game.screen._ordain(id, k)
		await _wait(0.2)
		_check("%s, for one of them" % k, w.person(id)["fate"][k])
		_check("%s, and not for everybody" % k, not w.decrees()[k])
		game.screen._ordain(id, k)
		await _wait(0.2)
		_check("%s, and off again" % k, not w.person(id)["fate"][k])
	# ---- the gunsmith's bench
	_push("toolarms")
	await _wait(0.3)
	var s: Screen = game.screen
	_check("the weapons have a page of their own, with %d to choose from" % s.rack.size(), s.tool == "arms" and s.rack.size() > 10 and s.piece.has("tone"))
	for k in ["more class", "more maker", "less maker", "more grade", "less class", "less grade", "another", "rack/3"]:
		_push(k)
		await _wait(0.1)
	_check("one can choose sort, maker and grade: %s" % s.piece.get("name", "nothing"), s.piece.has("tone"))
	s._choose(id)
	await _wait(0.4)
	_push("give")
	await _wait(0.4)
	_check("and put it into somebody's hands", int(w.person(id).get("arm", 0)) == s.piece["look"])
	_push("rack")
	await _wait(0.5)
	var v = w.loose_things()
	_check("or lay them all out", v == null or v.filter(func(t): return t.has("look")).size() > 9)
	game.shut_all()
	await _wait(0.4)


## What is on the screen: the face in the dial, every window and every page of it, a switch.
func _glass() -> void:
	var p: Player = game.player
	await _wait(0.5)
	var bust: Vector2 = p.hold.get("bust", Vector2.ZERO)
	var eye: float = p.cam.global_position.y - game.world.player_spot().y
	_key("crouch", true)
	await _wait(1.0)
	var ducked: Vector2 = p.hold.get("bust", Vector2.INF)
	var low: float = p.cam.global_position.y - game.world.player_spot().y
	_key("crouch", false)
	await _wait(0.4)
	if p._low:
		await _press("crouch")
	_check("ducking, one's eyes go down (%.2f m)" % (eye - low), eye - low > 0.2)
	_check("and the face in the dial stays in the middle of it (%.3f m)" % bust.distance_to(ducked), bust.x > 0.4 and bust.distance_to(ducked) < 0.05)
	var id: int = await _find()
	var bare := []
	var n := 0
	for s: Array in [["bag", {}], ["map", {}], ["market", {}], ["settings", {}], ["pause", {}], ["sleep", {}], ["person", {"id": id}], ["admin", {}], ["pages", {"page": "book", "title": "On bread", "text": "Flour, water, salt and time."}]] + ["people", "party", "phone", "board", "standing"].map(func(q): return ["pages", {"page": q}]):
		game.open(s[0], s[1])
		await _wait(0.35)
		var v: Screen = game.screen
		# its first page, and then whatever its tabs lead to
		var tabs := v._hot.filter(func(h): return h[2].is_valid() and (String(h[1]).begins_with("t") and String(h[1]).substr(1).is_valid_int() or String(h[1]).begins_with("tool"))).map(func(h): return h[1])
		for t in [""] + tabs:
			if t != "":
				_push(t)
				await _wait(0.2)
			n += 1
			if game.screen != v or v._hot.size() < 2:
				bare.append("%s %s" % [s[0], t])
		game.shut_all()
		await _wait(0.2)
	_check("every window opens, turns its pages and shuts (%d of them) %s" % [n, ", ".join(bare)], bare.is_empty() and n > 30 and game.screen == null)
	game.open("settings", {"tab": 0})
	await _wait(0.4)
	var was: bool = Prefs.v["bubbles"]
	_push("bubbles")
	await _wait(0.2)
	_check("speech bubbles can be switched off", Prefs.v["bubbles"] != was)
	_push("bubbles")
	await _wait(0.2)
	_check("and on again", Prefs.v["bubbles"] == was)
	game.shut_all()
	await _wait(0.4)


# ------------------------------------------------------------- hands and eyes

## Press whatever is called that on the open window.
func _push(k: String) -> void:
	for h in game.screen._hot:
		if h[1] == k and h[2].is_valid():
			h[2].call()
			return


func _check(what: String, ok: bool) -> bool:
	print("%s %s" % ["ok     " if ok else "FAILED ", what])
	bad += 0 if ok else 1
	return ok


func _wait(secs: float) -> void:
	await get_tree().create_timer(secs, true, false, true).timeout


func _until(f: Callable, secs: float) -> bool:
	var t := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t < secs * 1000.0:
		if f.call():
			return true
		await get_tree().process_frame
	return f.call()


## The very key or button that is bound to it, down and up again.
func _press(a: String, secs := 0.08) -> void:
	_key(a, true)
	await _wait(secs)
	_key(a, false)
	await _wait(0.15)


func _key(a: String, down: bool) -> void:
	var e: InputEvent = InputMap.action_get_events(a)[0].duplicate()
	e.pressed = down
	if e is InputEventMouse:
		e.position = get_viewport().get_visible_rect().size * 0.5
	Input.parse_input_event(e)


func _gap(id: int) -> float:
	var h: Vector3 = game.world.head_of(id)
	return 99.0 if h == Vector3.ZERO else (h - game.player.cam.global_position).length()


## Somebody near, awake and on their feet: grown, or not.
func _find(grown := true) -> int:
	for go in 40:
		for k in 40:
			var id: int = game.world.who_near(k)
			if id < 2:
				break
			var p: Dictionary = game.world.person(id)
			if p.get("adult", false) == grown and p.get("alive", false) and not p["collared"] and not p.get("riding", false) and "Talk" in game.world.verbs_for(id) and game.world.head_of(id) != Vector3.ZERO:
				return id
		await _wait(0.5)
	return 0


## In front of them, and looking at them.
func _up_to(id: int) -> void:
	for go in 12:
		var h: Vector3 = game.world.head_of(id)
		if h != Vector3.ZERO:
			if go % 4 == 0 and _gap(id) > 2.0:
				game.world.player_at(game.world.beside(id, 1.3))
				await get_tree().process_frame
			game.player.look_at_point(game.world.head_of(id) - Vector3(0, 0.25, 0))
		await _wait(0.12)
		if game.player.aimed.get("kind", "") == "person" and int(game.player.aimed.get("id", 0)) == id and game.player.aimed.get("dist", 9.0) < 3.0:
			return
