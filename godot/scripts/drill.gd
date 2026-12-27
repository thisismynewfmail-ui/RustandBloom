extends Node
## Every control that matters, pressed in order by somebody who knows what they are doing,
## and a look at whether it did what it should. (`soak.gd` is the other one: no idea at all.)
##   godot --headless --path godot -- play drill seed=5 culture=0
## Ends with "drilled: 0 failed", or says what did. With `only=road,jar` it does only those parts of
## it, and with `tell` it says how long each of them took. In a window it looks at the pointer as
## well; where there is no screen, that is
##   xvfb-run -a godot --display-driver x11 --rendering-driver dummy --audio-driver Dummy --path godot -- play drill
##
## Its world is written down in a folder of its own, which it takes away again at the end; the
## settings are played with as they come with the game, and put back as they were found.

const LONGEST := 215.0  # seconds. Whatever is still going on then has got stuck
const WRITTEN := "The world is written down."

var game: Node
var bad := 0
var _part := "waiting for the world"
var _over := false
var _guilty := false  # has one done anything the watch would come for?
var _watch_t := 0.0
var _found := []  # the settings and the keys, as they were
var _shelf := ""  # the folder the world is kept in
var _held := {}  # which keys are down
var _ear := Ear.new()


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	OS.add_logger(_ear)
	Prefs.quiet = true
	_found = [Prefs.v.duplicate(true), Prefs.keys.duplicate(true)]
	Prefs.reset_keys()
	for k in ["vitals", "minimap", "names", "subtitles", "bubbles", "hold_crouch"]:
		Prefs.v[k] = true
	if DisplayServer.get_name() == "headless":
		# (without a screen the page is a small square: this is the one everything is laid out for)
		get_window().size = Vector2i(1600, 900)
	if not await _until(func(): return game.playing, 150.0):
		_check("the world opens", false)
	else:
		await _wait(3.0)
		_shelf = Worlds.free_name("drill %d" % OS.get_process_id())
		game.folder = _shelf
		for part: Callable in [_keys, _consoles, _edges, _lines, _frames, _pack, _menu, _road, _iron, _jar, _wings, _words, _aloud, _switches, _gardener, _glass, _gun, _cell]:
			_part = String(part.get_method()).substr(1)
			if game.args.has("only") and not _part in String(game.args["only"]).split(","):
				continue
			var t := Time.get_ticks_msec()
			await part.call()
			if _over:
				return
			_tidy()
			if game.args.has("tell"):
				_because("(%s took %.1f s)" % [_part, (Time.get_ticks_msec() - t) * 0.001])
	_end()


func _process(dt: float) -> void:
	if _over:
		return
	# somebody has to notice when nothing happens any more
	if Time.get_ticks_msec() > LONGEST * 1000.0:
		_check("it gets to the end in time (this far: %s)" % _part, false)
		_end()
		return
	_watch_t -= dt
	if _guilty and _watch_t <= 0.0:
		_watch_t = 0.3
		_look_away()


## However a part of it ended: nothing held down, no window open, and one is flesh and blood.
func _tidy() -> void:
	for a: String in _held.keys():
		_key(a, false)
	game.shut_all()
	if game.world.is_creative():
		game.creative(false)


func _end() -> void:
	_over = true
	_check("and nothing went wrong in the scripts meanwhile%s" % _ear.said(), _ear.heard.is_empty())
	OS.remove_logger(_ear)
	if _shelf != "":
		# (whoever still has something to write there begins as soon as the last one is done)
		for i in 2:
			await _until(func(): return not game._keeping, 30.0)
			await _wait(0.1)
		game.folder = ""
		Worlds.remove(_shelf)
	Prefs.v = _found[0]
	Prefs.keys = _found[1]
	Prefs.bind_all()
	print("drilled: %d failed" % bad)
	get_tree().quit(1 if bad > 0 else 0)


# ------------------------------------------------------------- what is checked

## The key that opens a window shuts it again.
func _keys() -> void:
	for v: Array in [["help", "the handbook"], ["bag", "the bag"]]:
		var k := Prefs.hint(v[0])
		await _press(v[0])
		_check("%s opens %s" % [k, v[1]], await _until(_shows.bind(v[0]), 2.0))
		await _press(v[0])
		_check("and %s shuts it" % k, await _until(_shows.bind(""), 2.0))
		game.shut_all()
	var odd := []
	var n := 0
	for c: String in Game.KEYS:
		# (whoever is saying something is typing, and there a letter is a letter)
		if c in ["help", "bag", "say"]:
			continue
		n += 1
		await _press(c)
		if not await _until(_shows.bind(Game.KEYS[c][0], Game.KEYS[c][1].get("page")), 2.0):
			odd.append("%s does not open" % Prefs.hint(c))
		await _press(c)
		if not await _until(_shows.bind(""), 2.0):
			odd.append("%s does not shut" % Prefs.hint(c))
		game.shut_all()
	_check("and so it is with every other window (%d of them) %s" % [n, ", ".join(odd)], odd.is_empty() and n > 6)


## What is let into the consoles can be pressed, while the pointer is free.
func _consoles() -> void:
	var k := Prefs.hint("pointer")
	if DisplayServer.has_feature(DisplayServer.FEATURE_MOUSE):
		_check("walking about, the pointer is caught", await _until(func(): return Input.mouse_mode == Input.MOUSE_MODE_CAPTURED, 1.0))
		_key("pointer", true)
		_check("holding %s down frees it" % k, await _until(func(): return Input.mouse_mode == Input.MOUSE_MODE_VISIBLE, 1.0))
		_key("pointer", false)
		_check("and letting go catches it again", await _until(func(): return Input.mouse_mode == Input.MOUSE_MODE_CAPTURED, 1.0))
	else:
		print("        (there is no pointer in a run without a window: that %s frees it was not looked at)" % k)
	# (eyes up: while the pointer is lent to one, the button may still be a blow as well, see `_gun`)
	game.player.pitch = 1.3
	await _tap("map")
	_check("the MAP key in the console opens the map", await _until(_shows.bind("map"), 2.0))
	await _tap("map")
	_check("and shuts it", await _until(_shows.bind(""), 2.0))
	# what stands over the left console slides down past it whenever a window opens or shuts: here
	# it is held half way
	var hud: Hud = game.hud
	hud.set_process(false)
	hud._quiet = 0.5
	hud._open = 0.5
	hud._arrange()
	await _wait(0.1)
	var met: String = hud.under(_spot("map").get_center())
	hud.set_process(true)
	if not _check("and what slides away past it does not get in the way of the pointer", met == "map"):
		_because("half way down, \"%s\" lies over it" % met)
	await _tap("side2")
	_check("the other console opens the bag", await _until(_shows.bind("bag"), 2.0))
	await _tap("map")
	_check("and with the bag open, the MAP key turns to the map", await _until(_shows.bind("map"), 2.0))
	game.shut_all()
	await _tap("belt4")
	_check("a place on the belt that is pressed is what is in the hand", await _until(func(): return game.hud.me["slot"] == 4, 2.0))
	await _tap("belt0")


## What stands over the left console, and the small map, can be put away.
func _edges() -> void:
	var hud: Hud = game.hud
	var k := Prefs.hint("vitals")
	await _press("vitals")
	_check("%s puts away what the body wants" % k, await _until(func(): return not Prefs.v["vitals"] and hud._open == 0.0 and not _stands("shut"), 2.0))
	await _press("vitals")
	_check("and %s brings it back" % k, await _until(func(): return Prefs.v["vitals"] and hud._open == 1.0 and _stands("shut"), 2.0))
	k = Prefs.hint("minimap")
	await _press("minimap")
	_check("%s puts away the small map" % k, await _until(func(): return not Prefs.v["minimap"] and not _stands("mini"), 2.0))
	await _press("minimap")
	_check("and %s brings it back" % k, await _until(func(): return Prefs.v["minimap"] and _stands("mini"), 2.0))


## What has happened is told at the upper left.
func _lines() -> void:
	var hud: Hud = game.hud
	hud.notes.rows.clear()
	var odd := []
	for k: String in Notes.KINDS:
		hud.toast("This is what %s looks like." % k, k)
		if hud.notes.rows[-1]["kind"] != k or hud.notes.rows[-1]["n"] != 1:
			odd.append(k)
	var n: int = hud.notes.rows.size()
	_check("a line of every sort can be told (%s)%s" % [", ".join(Notes.KINDS.keys()), " but not %s" % ", ".join(odd) if not odd.is_empty() else ""], odd.is_empty() and n == Notes.KINDS.size())
	hud.toast("This is what %s looks like." % Notes.KINDS.keys()[-1], Notes.KINDS.keys()[-1])
	_check("the same again is the same line, and says how often", hud.notes.rows.size() == n and hud.notes.rows[-1]["n"] == 2)
	_check("and they stand one under another", await _until(func(): return hud.notes.deep > n * 24.0, 2.0))
	hud.notes.rows.clear()


## What can be used has corners of light round it. Everything else has a box, and nothing has both.
func _frames() -> void:
	var p: Player = game.player
	var hud: Hud = game.hud
	var boxed := func() -> bool: return _plain() and p._outline.visible and p._outline.global_position == Vector3(p.aimed["cell"]) + Vector3.ONE * 0.5
	if not _check("a bit of ground has a black box round it, and no corners of light", await _ground() and await _until(func(): return boxed.call() and not Hud.framed(p.aimed) and hud._seen_t == 0.0, 2.0)):
		_because("looking at %s" % p.aimed)
		return
	for what: String in ["workbench", "chest", "oak door", "vending machine"]:
		var there := false
		for go in 6:
			if there or not await _take(what) or not await _ground():
				break
			var c := Vector3(p.aimed["cell"])
			await _press("alt")
			there = await _until(func(): return p.aimed.get("name", "") == what, 0.5)
			if not there:
				# (it stands to one side of where one was looking, or there was somebody in the way)
				p.look_at_point(c + Vector3(0.5, 1.5, 0.5))
				there = await _until(func(): return p.aimed.get("name", "") == what, 0.5)
			if not there:
				p.yaw += 0.9
		if not _check("a%s %s has corners of light, and no box" % ["n" if what[0] in "aeiou" else "", what], there and await _until(func(): return Hud.framed(p.aimed) and hud._seen_t == 1.0 and not p._outline.visible, 2.0)):
			_because("%s, looking at %s, box %s, corners %.1f" % ["it stands there" if there else "it could not be put down", p.aimed, p._outline.visible, hud._seen_t])
		if there:
			game.world.erase()


## What one carries: put in order, and eaten out of the bag.
func _pack() -> void:
	var w: BloomWorld = game.world
	# a mess: one sort of thing in two places, and holes in between
	w.gain("egg", 5)
	w.move_item("me", _slot("egg"), "me", 27, 99)
	w.gain("stick", 10)
	w.move_item("me", _slot("stick"), "me", 33, 4)
	w.move_item("me", _slot("stick"), "me", 20, 99)
	var was: Array = w.slots("me")
	await _press("bag")
	await _click("sort")
	await _until(func(): return w.slots("me") != was, 1.0)
	var now: Array = w.slots("me")
	if not _check("SORT loses nothing out of the bag, and leaves the belt alone", _tally(now) == _tally(was) and now.slice(0, 9) == was.slice(0, 9)):
		_because("it was %s and is %s" % [_tally(was), _tally(now)])
	var pack := now.slice(9)
	_check("and what is alike lies together, with no holes in between", pack.filter(func(s): return s and s["name"] == "stick").size() == 1 and pack.slice(pack.find(null)).all(func(s): return s == null))
	w.tweak(1, "food", 0.3)
	var n := _count("loaf of bread")
	await _click("me/%d" % _slot("loaf of bread"), 2)
	if not _check("bread that is pressed twice is eaten", await _until(func(): return _count("loaf of bread") == n - 1 and game.hud.me["needs"][0] > 0.35, 2.0) and game.screen.held.is_empty()):
		_because("%d loaves were there and %d are, and one is %.2f full" % [n, _count("loaf of bread"), game.hud.me["needs"][0]])


## Save game: the menu goes away, life goes on, and meanwhile the world is written down.
func _menu() -> void:
	await _press("menu")
	if not _check("%s opens the menu" % Prefs.hint("menu"), await _until(_shows.bind("pause"), 2.0)):
		return
	await _wait(0.3)
	var h := _hour()
	await _wait(0.3)
	var still := _hour() == h
	game.hud.notes.rows.clear()
	var t := int(Time.get_unix_time_from_system())
	await _click("p1")
	_check("Save game puts it away", await _until(_shows.bind(""), 1.0))
	_check("and life goes on, which had stood still", still and await _until(func(): return _hour() > h, 3.0))
	_check("while the world is written down, and one is told", await _until(func(): return _told(WRITTEN) and not game._keeping, 60.0))
	var f := "%s/%s/world.json" % [Worlds.ROOT, _shelf]
	_check("and there it is, on the shelf", FileAccess.file_exists(f) and FileAccess.get_modified_time(f) >= t and Worlds.all().any(func(q): return q["folder"] == _shelf))


## From one town to the next by the map: at once in creative mode, otherwise on foot.
func _road() -> void:
	var w: BloomWorld = game.world
	var from: Vector3 = w.player_spot()
	var here: int = w.around().get("place", -1)
	var all: Array = w.places()
	all.sort_custom(func(a, b): return a["at"].distance_squared_to(from) < b["at"].distance_squared_to(from))
	var home: Array = all.filter(func(q): return q["id"] == here)
	# (somewhere with enough people in it to find company)
	all = all.filter(func(q): return q["id"] != here and not q["gone"] and q["kind"] in ["Capital", "Town", "Village"] and q["folk"] >= 12)
	if not _check("there is a town here, and another one to go to", not home.is_empty() and not all.is_empty()):
		return
	var back: Dictionary = home[0]
	var to: Dictionary = all[0]
	var there: bool = await _point_at(to)
	await _wait(0.4)
	_check("one cannot travel to where one has never been", there and not _lit("travel") and game.screen.way.has("say"))
	game.shut_all()
	await _press("creative")
	var h := _hour()
	game.hud.notes.rows.clear()
	if not _check("in creative mode one can go anywhere", await _point_at(to) and await _click("travel") and await _until(_shows.bind("journey"), 2.0)):
		_because(w.trip(to["id"]))
		return
	# there is always somebody who presses this when nothing seems to happen
	await _until(func(): return game.screen == null or game.screen._step == 1, 5.0)
	await _press("menu")
	await _until(_shows.bind(""), 50.0)
	_check("and is there at once (%s)" % to["name"], w.around().get("place", -1) == to["id"] and _hour() - h < 0.1)
	if not _check("%s on the road does not keep the world from being written down" % Prefs.hint("menu"), await _until(func(): return game._keeping or _told(WRITTEN), 2.0) and await _until(_told.bind(WRITTEN), 60.0)):
		_because("it put away the journey half done, with %s ms a frame still spent on the land" % w.budget_ms if w.budget_ms > 3.0 else "told: %s" % [game.hud.notes.rows.map(func(r): return r["text"])])
		await _until(w.player_ready, 40.0)
		w.player_at(w.settle(w.player_spot()))
		w.budget_ms = 3.0
	await _press("creative")
	# and back again, in company
	var id: int = await _find()
	if id > 0:
		w.order(id, "follow")
	await _until(func(): return w.trip(back["id"]).get("with", 0) > 0, 10.0)
	var way: Dictionary = w.trip(back["id"])
	game.hud.notes.rows.clear()
	await _until(func(): return not game._keeping, 30.0)
	h = _hour()
	if not _check("where one has been, one can go back to", way.has("hours") and await _point_at(back) and await _click("travel") and await _until(_shows.bind("journey"), 2.0)):
		_because(way)
		return
	await _until(_shows.bind(""), 60.0)
	var took := fposmod(_hour() - h, 24.0)
	_check("and there one stands, in %s" % back["name"], w.around().get("place", -1) == back["id"])
	_check("after as long on the road as the map had said (%.1f hours)" % took, absf(took - way["hours"]) < 0.12)
	_check("and the world has been written down since", await _until(func(): return _told(WRITTEN) and not game._keeping, 60.0) and _written_here())
	if not _check("whoever was following has come along, and keeps with one", way["with"] > 0 and await _until(func(): return _with_me(id), 20.0)):
		_because("%d of them set out; now there is %s, and one stands at %s" % [way["with"], w.party(), w.player_spot()])
	if id > 0:
		w.order(id, "home")


func _iron() -> void:
	var w: BloomWorld = game.world
	_guilty = true
	var id: int = await _find()
	await _press("slot8")
	_check("the collar is in slot 8", game.player._holds("NPC collar"))
	await _press_at(id, "alt")
	if not _check("right mouse closes it round their neck", await _until(func(): return w.chained() == id, 2.0)):
		_because(_view(id))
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
	if not _check("held, the left button hauls them in (%.1f m)" % _gap(id), _gap(id) < 2.1):
		_because(_view(id))
	await _press("attack")
	await _press("drop")
	_check("Q lets go of the end", w.chained() == 0 and w.person(id)["collared"])
	await _press("drop")
	_check("and picks it up again", w.chained() == id)
	await _press_at(id, "alt")
	if not _check("right mouse takes it off", await _until(func(): return w.chained() == 0 and not w.person(id)["collared"], 2.0)):
		_because(_view(id))
	_check("and it is remembered", w.talk_log(id).any(func(e): return e["by"] == "deed"))
	var child: int = await _find(false)
	if child > 0:
		await _press_at(child, "alt")
		_check("never a child", w.chained() == 0)


func _jar() -> void:
	var w: BloomWorld = game.world
	var jar: Canister = game.hud.jar
	_check("there is no tray of capsules out of creative mode", jar.shown() == 0.0)
	# (nothing but the flower is to keep one from harm now)
	w.god(false)
	await _press("creative")
	_check("F4 is creative mode", w.is_creative())
	var full := func(): return Array(game.hud.me["needs"]).min() > 0.99 and game.hud.me["wind"] > 0.99
	_check("and everything is full", await _until(full, 2.0))
	_check("and the tray slides in", await _until(func(): return jar.shown() == 1.0, 2.0))
	var id: int = await _find()
	await _press_at(id, "capsule")
	if not _check("J draws them into the jar", await _until(func(): return w.canister().size() == 1, 2.0)):
		_because(_view(id))
	_check("and they are not in the street any more", w.who_near(0) != id)
	await _press("creative")
	_check("with F4 off the tray is gone, though somebody is still inside", await _until(func(): return jar.shown() == 0.0, 2.0) and w.canister().size() == 1)
	await _press("capsule")
	_check("and J is the list of people again", await _until(_shows.bind("pages", "people"), 2.0) and w.canister().size() == 1)
	game.shut_all()
	await _press("creative")
	_check("with F4 on it comes back, with the same one in it", await _until(func(): return jar.shown() == 1.0 and jar.inside.map(func(e): return e["id"]) == [id], 2.0))
	await _wait(0.5)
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
		_because("%s, looking at %s from %s" % [w.capsule(), game.player.aimed.get("kind", "nothing"), w.player_spot()])
	_check("where one is looking (%.1f m)" % _gap(id), await _until(func(): return _gap(id) < 4.5, 1.0))
	await _press("creative")
	_check("F4 again, and it is over", not w.is_creative())
	w.god(true)


## Off the ground, in creative mode and at no other time, and back to it.
func _wings() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	var high := func() -> float: return w.player_spot().y
	w.god(false)
	await _outside()
	await _twice("jump")
	_check("out of creative mode, jumping twice is only that", not p.aloft)
	await _wait(1.0)
	await _press("creative")
	game.hud.notes.rows.clear()
	await _press("vitals")
	_check("there one's body wants nothing, and %s says so" % Prefs.hint("vitals"), Prefs.v["vitals"] and game.hud.notes.rows.any(func(r): return "nothing to show" in r["text"]))
	await _twice("jump")
	_check("%s twice, and one flies" % Prefs.hint("jump"), p.aloft)
	var from: float = high.call()
	await _press("jump", 1.2)
	await _wait(0.6)
	var up: float = high.call()
	await _wait(0.6)
	_check("up (%.1f m), and there one stays" % (up - from), up - from > 3.0 and absf(high.call() - up) < 0.05)
	await _press("creative")
	var landed: bool = await _until(func(): return not p.aloft and p.move.get("ground", false), 8.0)
	await _wait(0.3)
	if not _check("without creative mode one comes down, and unhurt", landed and game.hud.me["pain"] < 0.05 and game.hud.me["bleeding"] == 0.0):
		_because("landed: %s, from %.1f m to %.1f m, pain %.2f" % [landed, up, high.call(), game.hud.me["pain"]])
	await _press("creative")
	await _twice("jump")
	await _press("jump", 0.4)
	_key("crouch", true)
	_check("whoever comes down to the ground stands on it", await _until(func(): return not p.aloft and p.move.get("ground", false), 8.0))
	_key("crouch", false)
	await _press("creative")
	w.god(true)


func _words() -> void:
	var w: BloomWorld = game.world
	var id: int = await _find()
	await _press_at(id, "use")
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


## Something said aloud in the middle of everything, to whoever hears it.
func _aloud() -> void:
	const LINE := "Fine weather for it."
	var w: BloomWorld = game.world
	var id: int = await _find()
	await _up_to(id)
	await _press("say")
	if not _check("%s gives one a line to say something on" % Prefs.hint("say"), await _until(func(): return _shows("say") and game.screen.whom > 1, 5.0)):
		return
	# (a third of a second more than it says just now)
	var h := _hour() + 0.0035
	_check("and life goes on meanwhile", await _until(func(): return _hour() > h, 3.0) and _shows("say"))
	# (whoever has somewhere to go has walked on, and one turns after them)
	for go in 20:
		if _gap(id) > 2.5:
			w.player_at(w.beside(id, 1.3))
			await get_tree().process_frame
		_face(id, go % 2 == 1)
		await _wait(0.2)
		if game.screen.whom == id:
			break
	game.screen.words = LINE
	game.screen._type()
	var whom: int = game.screen.whom
	# (they say good day as well, but that is no answer)
	var answered := func() -> bool:
		var v: Array = w.talk_log(whom)
		return v.size() > 1 and v[-1]["by"] == "them" and v.slice(-5).any(func(e): return e["by"] == "you" and e["text"] == LINE)
	_check("what one says stands at the left", await _until(func(): return game.hud.notes.said.any(func(l): return l["text"] == LINE and l["tone"] == 2), 2.0))
	if not _check("and whoever hears it answers", await _until(answered, 20.0)):
		_because("%s; between us: %s" % [_view(whom), w.talk_log(whom).slice(-4).map(func(e): return "%s: %s" % [e["by"], e["text"]])])
	await _press("menu")
	_check("%s puts the line away" % Prefs.hint("menu"), await _until(_shows.bind(""), 2.0))
	_check("and they go about their business again", await _until(func(): return w.talk_now().is_empty(), 20.0))


## Names over people's heads, and what is said written out: whoever does not want them can do without.
func _switches() -> void:
	var hud: Hud = game.hud
	var id: int = await _find()
	await _up_to(id)
	var named := func() -> bool: return hud._tags.has(id) and hud._tags[id]["on"]
	var heard := func(s: String) -> bool:
		hud.said({"who": id, "to": 1, "name": "somebody", "text": s, "secs": 2.0, "loud": 1.0, "at": game.world.head_of(id)})
		return hud.notes.said.any(func(l): return l["text"] == s)
	_check("whoever one looks at has a name over their head", await _until(named, 3.0))
	_check("and what they say to one is written out", heard.call("One, two."))
	for k in ["names", "subtitles", "bubbles"]:
		await _throw(k)
	_check("both can be switched off, and speech bubbles", not Prefs.v["names"] and not Prefs.v["subtitles"] and not Prefs.v["bubbles"])
	game.shut_all()
	await _up_to(id)
	await _until(func(): return hud._quiet == 0.0, 2.0)
	await _wait(0.6)
	_check("then there are no names, and nothing is written out", hud._tags.is_empty() and not heard.call("Three, four."))
	for k in ["names", "subtitles", "bubbles"]:
		await _throw(k)
	_check("and on again", Prefs.v["names"] and Prefs.v["subtitles"] and Prefs.v["bubbles"])
	game.shut_all()
	await _up_to(id)
	_check("and there it all is again", await _until(named, 3.0) and heard.call("Five, six."))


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


## What is on the screen: one's face in its window, every window there is and every page of it.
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
	_check("and the face in the window stays in the middle of it (%.3f m)" % bust.distance_to(ducked), bust.x > 0.4 and bust.distance_to(ducked) < 0.05)
	var id: int = await _find()
	var bare := []
	var n := 0
	for s: Array in [["bag", {}], ["map", {}], ["market", {}], ["settings", {}], ["pause", {}], ["sleep", {}], ["help", {}], ["person", {"id": id}], ["admin", {}], ["pages", {"page": "book", "title": "On bread", "text": "Flour, water, salt and time."}]] + ["people", "party", "phone", "board", "standing"].map(func(q): return ["pages", {"page": q}]):
		game.open(s[0], s[1])
		await _until(func(): return game.screen != null and game.screen._hot.size() > 1, 1.0)
		var v: Screen = game.screen
		if v == null:
			bare.append(s[0])
			continue
		# its first page, and then whatever its tabs lead to
		var tabs := v._hot.filter(func(h): return h[2].is_valid() and _leaf(h[1]) != "").map(func(h): return h[1])
		for t: String in [""] + tabs:
			if t != "":
				await _click(t)
				await _wait(0.05)
			n += 1
			if game.screen != v or v._hot.size() < 2 or t != "" and not _turned(v, t):
				bare.append("%s %s" % [s[0], t])
		game.shut_all()
		await _wait(0.1)
	_check("every window opens, turns its pages and shuts (%d of them) %s" % [n, ", ".join(bare)], bare.is_empty() and n > 50 and game.screen == null)


## Last, for it is heard all over town.
func _gun() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	w.gain("cartridge", 20)
	if not _check("a pistol can be held", await _take("pistol") and await _until(func(): return p.hold.get("gun", false), 2.0)):
		return
	p.pitch = 1.3
	var at := _slot("pistol")
	var rounds := func() -> int: return w.slots("me")[at]["load"]
	var room: int = rounds.call()
	await _tap("belt%d" % at)
	if not _check("a press on the console is not a pull of the trigger as well", rounds.call() == room):
		_because("there were %d in it, and now there are %d" % [room, rounds.call()])
	for how: Array in [["%s puts what is missing out of the bag into the gun" % Prefs.hint("shape"), _press.bind("shape")], ["and so does the key in the console", _tap.bind("reload")]]:
		for i in 2:
			var was: int = rounds.call()
			_key("attack", true)
			await _until(func(): return rounds.call() < was, 4.0)
			_key("attack", false)
			await _wait(0.1)
		var left: int = rounds.call()
		var spare := _count("cartridge")
		await how[1].call()
		# (or more than that, if it has gone off once again for being pressed)
		_check("%s (%d of %d)" % [how[0], room - left, spare], left < room and await _until(func(): return rounds.call() == room, 2.0) and _count("cartridge") <= spare - (room - left))


## What becomes of whoever does that. No key opens the door of a cell before the time is up.
func _cell() -> void:
	const OWED := 2.0
	var h := _hour()
	game.jailed(OWED)
	await _wait(0.4)
	await _press("menu")
	_check("%s does not get one out of a cell" % Prefs.hint("menu"), _shows("sleep"))
	await _until(_shows.bind(""), 60.0)
	var gone := fposmod(_hour() - h, 24.0)
	_check("the hours one owes do (%.1f)" % gone, absf(gone - OWED) < 0.2 and game.screen == null)


# ------------------------------------------------------------- what there is to see

## Is that the window that is open? With "": is none?
func _shows(n: String, page: Variant = null) -> bool:
	var s: Screen = game.screen
	if n == "":
		return s == null
	return s != null and String(s.name).begins_with(n) and (page == null or s.get("page") == page)


## Where something stands at the edges of the page, if it does.
func _spot(id: String) -> Rect2:
	for i in range(game.hud._spots.size() - 1, -1, -1):
		if game.hud._spots[i][1] == id:
			return game.hud._spots[i][0]
	return Rect2()


func _stands(id: String) -> bool:
	return _spot(id).size.x > 0.0


## For whoever has to find out why: what one looks at, instead of at somebody.
func _view(id: int) -> String:
	var a: Dictionary = game.player.aimed
	var w: BloomWorld = game.world
	return "looking at %s %s %s, %.1f m, for %d who is %.1f m away: %s, %s; standing at %s, with %s in the hand; told: %s" % [a.get("kind", "nothing"), a.get("name", ""), a.get("id", ""), a.get("dist", 0.0), id, _gap(id), w.person(id).get("status", "nobody"), w.inner(id).get("react", ""), w.player_spot(), game.player._held().get("name", "nothing"), game.hud.notes.rows.map(func(r): return r["text"])]


func _told(s: String) -> bool:
	return game.hud.notes.rows.any(func(r): return r["text"] == s)


func _hour() -> float:
	return game.hud.me["hour"]


## Is somebody beside one, and of a mind to stay there?
func _with_me(id: int) -> bool:
	var w: BloomWorld = game.world
	return w.feet_of(id) != Vector3.ZERO and w.feet_of(id).distance_to(w.player_spot()) < 6.0 and w.faces(12.0).any(func(f): return f["id"] == id and f["doing"] == "with you")


## Does the world on the shelf know where one stands, and what time it is?
func _written_here() -> bool:
	var dir := "%s/%s" % [Worlds.ROOT, _shelf]
	var card = JSON.parse_string(FileAccess.get_file_as_string(dir + "/world.json"))
	if not card is Dictionary:
		return false
	var at := String(card["when"]).get_slice(", ", 2).split_floats(":")
	if at.size() != 2 or absf(at[0] + at[1] / 60.0 - _hour()) > 0.2:
		_because("it was written down at %s, and it is %s" % [card["when"], game.hud.me["time"]])
		return false
	for d in DirAccess.get_directories_at(dir + "/npcs"):
		for f in DirAccess.get_files_at("%s/npcs/%s" % [dir, d]):
			if f.begins_with("1 "):
				var q = JSON.parse_string(FileAccess.get_file_as_string("%s/npcs/%s/%s" % [dir, d, f]))
				var spot := Vector3(q["at"][0], q["at"][1], q["at"][2])
				if spot.distance_to(game.world.player_spot()) < 60.0:
					return true
				_because("as it is written, one stands at %s, and not at %s" % [spot, game.world.player_spot()])
				return false
	return false


## Which page a tab of a window leads to: its number or its name, or nothing if it is no tab.
static func _leaf(k: String) -> String:
	for t in ["page", "tool", "t"]:
		if k.begins_with(t):
			var s := k.substr(t.length())
			return s if t == "tool" or s.is_valid_int() else ""
	return ""


## Has the window turned to it?
static func _turned(v: Screen, k: String) -> bool:
	var at = v.get("tool") if k.begins_with("tool") else (v.get("page") if k.begins_with("page") else v.get("tab"))
	# (or is it something else that is called so)
	return at == null or str(at) == _leaf(k)


# ------------------------------------------------------------- what one carries

## Where in the bag something is.
func _slot(what: String) -> int:
	var v: Array = game.world.slots("me")
	for i in v.size():
		if v[i] is Dictionary and v[i]["name"] == what:
			return i
	return -1


func _count(what: String) -> int:
	var n := 0
	for s in game.world.slots("me"):
		if s is Dictionary and s["name"] == what:
			n += s["n"]
	return n


## So many of everything.
func _tally(v: Array) -> Dictionary:
	var d := {}
	for s in v:
		if s is Dictionary:
			var k := "%s, grade %d, %d in it" % [s["name"], s["q"], s["load"]]
			d[k] = d.get(k, 0) + s["n"]
	return d


## One of those in the hand: out of the bag, or out of the air if there is none.
func _take(what: String) -> bool:
	var w: BloomWorld = game.world
	if _slot(what) < 0:
		w.gain(what, 1)
	var i := _slot(what)
	if i > 8:
		var free: int = w.slots("me").slice(0, 9).find(null)
		w.move_item("me", i, "me", free if free >= 0 else 8, 999)
		i = _slot(what)
	if i < 0 or i > 8:
		return false
	await _press("slot%d" % (i + 1))
	return await _until(func(): return game.player._holds(what), 2.0)


# ------------------------------------------------------------- hands and eyes

## Is there a key called that on the open window, and is it lit?
func _lit(k: String) -> bool:
	return game.screen != null and game.screen._hot.any(func(h): return h[1] == k and h[2].is_valid())


## Press it, where it stands on the page: once, or twice running. False if there is no such key, or
## it stays dark.
func _click(k: String, times := 1) -> bool:
	# (a window that has only just been opened is still sliding in)
	if not await _until(func(): return _lit(k) and game.screen.age > 0.25, 2.0):
		return false
	for h: Array in game.screen._hot:
		if h[1] == k and h[2].is_valid():
			await _mouse(h[0].get_center(), times)
			break
	return true


## Press what stands at the edge of the page. With no window open, that wants the pointer key.
func _tap(k: String) -> bool:
	var hud: Hud = game.hud
	# (whoever presses something waits until it stands still, and is lit)
	if not await _until(func(): return hud._quiet in [0.0, 1.0] and hud._open in [0.0, 1.0] and hud._away in [0.0, 1.0] and hud._spots.any(func(s): return s[1] == k and s[2].is_valid()), 3.0):
		_because("there is nothing called %s to press" % k)
		return false
	var lend: bool = not game.busy()
	if lend:
		_key("pointer", true)
		await get_tree().process_frame
	await _mouse(_spot(k).get_center())
	if lend:
		_key("pointer", false)
	await get_tree().process_frame
	return true


## The left button, down and up again at a point of the page.
func _mouse(p: Vector2, times := 1) -> void:
	var at: Vector2 = get_viewport().get_final_transform() * p
	if DisplayServer.has_feature(DisplayServer.FEATURE_MOUSE):
		Input.warp_mouse(at)
		await _wait(0.1)
	for i in times:
		for down in [true, false]:
			var e := InputEventMouseButton.new()
			e.button_index = MOUSE_BUTTON_LEFT
			e.pressed = down
			e.double_click = down and i % 2 == 1
			e.position = at
			e.global_position = at
			Input.parse_input_event(e)
			await get_tree().process_frame
			await get_tree().process_frame


## One of the switches on the first page of the settings.
func _throw(k: String) -> void:
	if not _shows("settings"):
		game.open("settings", {"tab": 0})
	await _click(k)


## The map, and a place on it. False if there is no map.
func _point_at(to: Dictionary) -> bool:
	await _press("map")
	if not await _until(_shows.bind("map"), 2.0):
		return false
	game.screen._choose(to)
	return true


func _check(what: String, ok: bool) -> bool:
	print("%s %s" % ["ok     " if ok else "FAILED ", what])
	bad += 0 if ok else 1
	return ok


func _because(what: Variant) -> void:
	print("        ", what)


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


## The same key twice running, as fast as a finger can.
func _twice(a: String) -> void:
	for i in 2:
		for down: bool in [true, false]:
			_key(a, down)
			await get_tree().process_frame
			await get_tree().process_frame


func _key(a: String, down: bool) -> void:
	var e: InputEvent = InputMap.action_get_events(a)[0].duplicate()
	e.pressed = down
	if e is InputEventMouse:
		e.position = get_viewport().get_visible_rect().size * 0.5
		e.global_position = e.position
	Input.parse_input_event(e)
	if down:
		_held[a] = true
	else:
		_held.erase(a)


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
			if p.get("adult", false) == grown and p.get("alive", false) and not p["collared"] and "Talk" in game.world.verbs_for(id) and game.world.head_of(id) != Vector3.ZERO:
				return id
		await _wait(0.5)
	return 0


## The watch stands still and sees nothing: what comes to whoever is caught is another story, and a
## long one.
func _look_away() -> void:
	for q: Dictionary in game.world.people():
		if q["role"] in ["guard", "captain of the watch", "soldier"] and not game.world.is_posed(q["id"]):
			game.world.pose(q["id"], "standing", "None")


## Does the crosshair rest on them, and near enough?
func _sees(id: int) -> bool:
	var a: Dictionary = game.player.aimed
	return a.get("kind", "") == "person" and int(a.get("id", 0)) == id and a.get("dist", 9.0) < 3.0


## Turn to where they are. (Whoever walks is a little ahead of the picture there is of them.)
func _face(id: int, ahead := false) -> void:
	var h: Vector3 = game.world.head_of(id)
	var f: Vector3 = game.world.feet_of(id) if ahead else h
	if h != Vector3.ZERO and f != Vector3.ZERO:
		game.player.look_at_point(Vector3(f.x, h.y - 0.25, f.z))


## In front of them, and looking at them. They have places to go to, so it may take a few goes.
func _up_to(id: int) -> void:
	var w: BloomWorld = game.world
	for go in 36:
		var to: Vector3 = w.beside(id, 1.3)
		if to != Vector3.ZERO and (go % 4 == 0 and _gap(id) > 2.0 or go % 12 == 11):
			w.player_at(to)
			await get_tree().process_frame
		_face(id, go % 2 == 1)
		await _wait(0.12)
		if _sees(id):
			return


## Go up to somebody and press that with one's eyes on them. Somebody who has walked on in the same
## moment has not had it, and one goes after them.
func _press_at(id: int, a: String) -> void:
	for go in 6:
		await _up_to(id)
		_key(a, true)
		for i in 2:
			_face(id, true)
			await get_tree().process_frame
		var met := _sees(id)
		await _wait(0.06)
		_key(a, false)
		await _wait(0.15)
		if met or game.busy():
			return


## Is it only a bit of ground one is looking at, near enough to put something on?
func _plain() -> bool:
	var a: Dictionary = game.player.aimed
	return a.get("kind", "") == "block" and a["verbs"].is_empty() and a["dist"] < 3.2 and absf(a["cell"].y + 1.0 - game.world.player_spot().y) < 1.1


## Somewhere near, with nothing but the sky overhead.
func _outside() -> void:
	var w: BloomWorld = game.world
	var from: Vector3 = w.player_spot()
	for go in 60:
		if w.clear_to(w.player_spot() + Vector3(0, 1.9, 0), Vector3.UP, 30.0) > 29.0:
			return
		var far := 3.0 + go * 0.7
		w.player_at(w.settle(from + Vector3(sin(go * 2.4) * far, 0.5, cos(go * 2.4) * far)))
		await _wait(0.15)


## Turn round until it is.
func _ground() -> bool:
	for go in 16:
		game.player.pitch = -0.7
		await _wait(0.12)
		if _plain():
			return true
		game.player.yaw += 0.45
	return false


## Hears whatever goes wrong in the scripts, on any thread.
class Ear:
	extends Logger

	var heard := {}  # what, and how often
	var _one := Mutex.new()

	func _log_error(function: String, file: String, line: int, code: String, rationale: String, _editor: bool, kind: int, _trail: Array[ScriptBacktrace]) -> void:
		# (where nothing is drawn, there is nothing to take a picture of)
		if kind == ERROR_TYPE_WARNING or file.contains("/dummy/"):
			return
		var s := "%s (%s:%d, %s)" % [rationale if rationale != "" else code, file.get_file(), line, function]
		_one.lock()
		heard[s] = heard.get(s, 0) + 1
		_one.unlock()

	func said() -> String:
		if heard.is_empty():
			return ""
		var v := heard.keys().map(func(k): return "%s ×%d" % [k, heard[k]])
		return ": " + "; ".join(v.slice(0, 5)) + (" and %d more" % (v.size() - 5) if v.size() > 5 else "")
