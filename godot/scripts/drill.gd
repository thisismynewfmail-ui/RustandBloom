extends Node
## Every control that matters, pressed in order by somebody who knows what they are doing,
## and a look at whether it did what it should. (`soak.gd` is the other one: no idea at all.)
##   godot --headless --path godot -- play drill seed=5 culture=0
## Ends with "drilled: 0 failed", or says what did.

var game: Node
var bad := 0


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	Prefs.quiet = true
	if not await _until(func(): return game.playing, 150.0):
		_check("the world opens", false)
	else:
		await _wait(3.0)
		await _iron()
		await _jar()
		await _words()
		await _gardener()
		await _glass()
		await _wheels()
	print("drilled: %d failed" % bad)
	get_tree().quit(1 if bad > 0 else 0)


# ------------------------------------------------------------- what is checked

## A thing to drive, and everything one does with it.
func _wheels() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	var c: int = int(game.args.get("culture", "0"))
	var kind: String = ["cart", "coach", "city car", "kei van", "cart", "handcart", "steam wagon", "handcart", "cart", "handcart"][c]
	# somewhere with room for it: the first clear spot round about
	var from: Vector3 = w.player_spot()
	var id := 0
	for go in 16:
		var a := go * 0.79
		var at: Vector3 = w.settle(from + Vector3(cos(a), 0, sin(a)) * (4.0 + go * 0.7))
		id = w.loose_wheels(kind, at, a, c, 2, 77 + go)
		if await _until(func(): return int(w.wheels_near(at, kind).get("id", 0)) == id, 3.0):
			break
	var car: Dictionary = w.wheels_near(from, kind)
	if not _check("a %s stands there" % kind, id > 0 and not car.is_empty()):
		return
	var look := func() -> void:
		car = w.wheels_near(w.player_spot(), kind)
		w.player_at(w.settle(car["door"]))
		await _wait(0.25)
		p.look_at_point(car["sill"])
		await _wait(0.25)
	await look.call()
	_check("one can point at it: %s" % p.aimed.get("name", "nothing"), p.aimed.get("kind", "") == "wheels")
	await _press("use")
	if not _check("E gets in", await _until(func(): return p.move.get("riding", false), 2.0)):
		print("        it offers ", p.aimed.get("verbs", []), " and says ", game.hud.toasts)
		return
	await _wait(0.4)
	_check("and there is a dashboard", p.ride.get("seat", 9) == 0 and game.hud.dash.shown() > 0.9)
	var was: Vector3 = w.player_spot()
	var got := 0.0
	# forwards, and if there is a wall there, backwards
	for k in ["forward", "back"]:
		await _press(k, 2.6)
		got = maxf(got, was.distance_to(w.player_spot()))
	_check("W and S drive it (%.1f m)" % got, got > 1.0)
	await _press("jump", 1.2)
	_check("Space holds it", await _until(func(): return p.move.get("speed", 9.0) < 0.4, 4.0))
	if p.ride.get("sort", "") in ["motor", "steam", "beast"]:
		var lit: bool = p.ride["lit"]
		await _press("lamps")
		_check("L is the lamps", await _until(func(): return p.ride["lit"] != lit, 1.0))
	await _press("horn")
	await _press("chase")
	_check("V looks on from behind", p.third == 1 and p.cam.global_position.distance_to(p.move["eye"]) > 1.0)
	await _press("chase")
	await _press("use")
	if _check("E gets out again", await _until(func(): return not p.move.get("riding", false), 2.0)):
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


func _gardener() -> void:
	var w: BloomWorld = game.world
	await _press("admin")
	if not _check("F6 opens the gardener's view", await _until(func(): return game.screen != null and String(game.screen.name).begins_with("admin"), 2.0)):
		return
	var id: int = w.who_near(0)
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
