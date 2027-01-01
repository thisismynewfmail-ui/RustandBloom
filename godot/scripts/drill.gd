extends Node
## Every control that matters, pressed in order by somebody who knows what they are doing,
## and a look at whether it did what it should. (`soak.gd` is the other one: no idea at all.)
##   godot --headless --path godot -- play drill seed=5 culture=0
## Ends with "drilled: 0 failed", or says what did. With `drill=map,jar` it does only those parts of
## it, with `tell` it says how long each of them took, and with `far` the map is tried for every
## capital there is, which takes a few minutes. In a window it looks at the pointer as
## well; where there is no screen, that is
##   xvfb-run -a godot --display-driver x11 --rendering-driver dummy --audio-driver Dummy --path godot -- play drill
## From the front door, with a language model that tells the past (`tools/stand_in.py` will do), in any of its moods:
##   godot --headless --path godot -- title drill mind=http://127.0.0.1:5080/v1 [mood=refuse] [hush]
##
## Its world is written down in a folder of its own, which it takes away again at the end; the
## settings are played with as they come with the game, and put back as they were found. What there is
## to try about weapons is in `drill_arms.gd`, about the page with everything there is in `drill_plenty.gd`, about androids in `drill_droids.gd` and `drill_palms.gd`, about the display stand and the nests in `drill_nest.gd`, and in a scrap works in `drill_mill.gd` (with nothing but one's hands), `drill_desks.gd` (every page of it) and `drill_house.gd` (on foot), about whatever runs on a head out in the towns in `drill_attended.gd`, and about somebody of whom there are two afterwards in `drill_double.gd`. (`patience=900`: so many seconds may
## go by before the world has to be there, and as many more before all of it is done, on a machine that is busy with something else; and
## everything it waits for in between has that much longer as well.)

const Pad := preload("res://scripts/pad.gd")
const LONGEST := 1200.0  # seconds. Whatever is still going on then has got stuck
const WRITTEN := "The world is written down."
const WATCH := ["guard", "captain of the watch", "soldier"]  # who comes for one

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
var _late := 150.0


func _ready() -> void:
	_late = float(game.args.get("patience", "150"))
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
	if game.args.has("title"):
		await _door()
	elif not await _until(func(): return game.playing, 150.0):
		_check("the world opens", false)
	else:
		await _wait(3.0)
		_shelf = Worlds.free_name("drill %d" % OS.get_process_id())
		game.folder = _shelf
		var all: Array[Callable] = [_keys, _pad, _consoles, _edges, _lines, _frames, _pack, _menu, _iron, _jar, _wings, _words, _aloud, _things, _wreck, _rides, _rod, _wheels, _switches, _gardener, _glass, _papers, _town, _lost, _air, _map, _gun, _cell, _keep]
		var more: RefCounted = preload("res://scripts/drill_arms.gd").new(self)
		var made: RefCounted = preload("res://scripts/drill_droids.gd").new(self)
		for part: Callable in more.parts() + made.parts():
			all.insert(all.find(_cell), part)
		var plenty: RefCounted = preload("res://scripts/drill_plenty.gd").new(self)
		for part: Callable in plenty.parts():
			all.insert(all.find(_menu), part)
		var held: RefCounted = preload("res://scripts/drill_palms.gd").new(self)
		for part: Callable in held.parts():
			all.insert(all.find(_cell), part)
		var minds: RefCounted = preload("res://scripts/drill_minds.gd").new(self)
		for part: Callable in minds.parts():
			all.insert(all.find(_cell), part)
		var wounds: RefCounted = preload("res://scripts/drill_wounds.gd").new(self)
		for part: Callable in wounds.parts():
			all.insert(all.find(_cell), part)
		var nest: RefCounted = preload("res://scripts/drill_nest.gd").new(self)
		for part: Callable in nest.parts():
			all.insert(all.find(_cell), part)
		var under: RefCounted = preload("res://scripts/drill_mill.gd").new(self)
		var desks: RefCounted = preload("res://scripts/drill_desks.gd").new(self)
		# (a call does not hold on to whom it belongs: whoever is only made when they are asked for is kept here until everything has been done)
		var kept: Array[RefCounted] = []
		if String(game.args.get("drill", "")).contains("mill"):
			# (under the ground of a town with a scrap works in it: a day out of its own)
			for part: Callable in under.parts() + desks.parts():
				all.append(part)
		if String(game.args.get("drill", "")).contains("intake"):
			# (the row behind the Intake, where everything is taken off people that they have with them)
			var row: RefCounted = preload("res://scripts/drill_intake.gd").new(self, under)
			kept.append(row)
			for part: Callable in row.parts():
				all.append(part)
		if String(game.args.get("drill", "")).contains("house"):
			var house: RefCounted = preload("res://scripts/drill_house.gd").new(self)
			kept.append(house)
			for part: Callable in house.parts():
				all.append(part)
		var two: RefCounted = preload("res://scripts/drill_double.gd").new(self)
		if String(game.args.get("drill", "")).contains("double"):
			for part: Callable in two.parts():
				all.append(part)
		if String(game.args.get("drill", "")).contains("attended"):
			var out: RefCounted = preload("res://scripts/drill_attended.gd").new(self)
			kept.append(out)
			for part: Callable in out.parts():
				all.append(part)
		all.insert(all.find(_gun), _arrivals)
		all.insert(all.find(_gun), _afar)
		var some := all.filter(func(c): return String(c.get_method()).substr(1) in (String(game.args.get("only", "")) + "," + String(game.args.get("drill", ""))).split(","))
		for part: Callable in all if some.is_empty() else some:
			_part = String(part.get_method()).substr(1)
			var t := Time.get_ticks_msec()
			var from: Vector3 = game.world.player_spot()
			var bag: Array = game.world.slots("me")
			await part.call()
			if _over:
				return
			if _part in ["bench", "arms", "blaze"]:
				# (whoever comes next counts on there being room where there was some)
				_make_room(bag)
			if _part in ["rides", "rod"]:
				# (a day out: whoever comes next begins where the last one ended)
				await _stand(from)
			_tidy()
			if game.args.has("tell"):
				_because("(%s took %.1f s)" % [_part, (Time.get_ticks_msec() - t) * 0.001])
	_end()


func _process(dt: float) -> void:
	if _over:
		return
	# somebody has to notice when nothing happens any more
	if Time.get_ticks_msec() > (LONGEST + maxf(_late - 150.0, 0.0)) * 1000.0 and not game.args.has("far"):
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


## The bag as it was: what has had to move over goes back to its place, and what has come into it since then is out of it again.
func _make_room(bag: Array) -> void:
	var w: BloomWorld = game.world
	var same := func(a: Variant, b: Dictionary) -> bool: return a is Dictionary and a["id"] == b["id"] and a.get("look", 0) == b.get("look", 0)
	for i in bag.size():
		var now: Array = w.slots("me")
		if bag[i] == null or same.call(now[i], bag[i]):
			continue
		for j in now.size():
			# (there may be two of them, and the other one is where it belongs)
			if same.call(now[j], bag[i]) and not (bag[j] is Dictionary and same.call(now[j], bag[j])):
				w.move_item("me", j, "me", i, 999)
				break
	w.creative(true)
	for i in bag.size():
		var s = w.slots("me")[i]
		if s is Dictionary and s["n"] > (0 if bag[i] == null else int(bag[i]["n"])):
			w.plenty_back(i, s["n"] - (0 if bag[i] == null else int(bag[i]["n"])))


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

## In at the front door, with "Language model writes the lore" pressed, and out into a finished world: whatever whoever tells the
## past makes of it. Leaving off half-way comes first.
func _door() -> void:
	var t: Screen = game.screen
	if not _check("the front door opens", t != null and String(t.name) == "title"):
		return
	var mood: String = game.args.get("mood", "good")
	Prefs.v["llm_url"] = game.args.get("mind", "http://127.0.0.1:9/v1")
	Prefs.v["llm_key"] = ""
	await _wait(0.4)
	t.page = "new"
	await _wait(0.3)
	if not t.o["lore"]:
		_push("lore")
	await _wait(0.3)
	_check("the storyteller is wanted", t.o["lore"])
	_check("and one is told whether there is one (%s)" % t.signal_, await _until(func(): return t.signal_ not in ["", "..."], 15.0) and t.signal_.ends_with("listening.") == (mood != "refuse"))
	_because(t.signal_)
	t.o["seed"] = int(game.args.get("seed", "5"))
	t.o["name"] = "Drill"
	# ---- begun, and thought better of
	_push("go")
	_check("a world is begun", await _until(func(): return t.making and game.world != null, 3.0))
	await _wait(1.5)
	_push("leave")
	_check("one can leave off", await _until(func(): return not t.making and game.world == null, 3.0) and t.page == "new")
	await _wait(1.0)
	# ---- and once more, when it is made already and one is being set down in it (without the storyteller, who takes their time)
	_push("lore")
	await _wait(0.2)
	_push("go")
	if _check("it is made, and one is being set down in it", await _until(func(): return game.player != null and not game.playing, 200.0) and not game.playing):
		_push("leave")
		_check("one can leave off even then", await _until(func(): return not t.making and game.world == null, 3.0) and t.page == "new")
		await _wait(3.0)
		_check("and nobody is set down anywhere after all", not game.playing and game.world == null and game.screen == t)
	_push("lore")
	await _wait(0.2)
	# ---- and this time to the end
	var begun := Time.get_ticks_msec()
	_push("go")
	await _wait(0.3)
	if mood != "refuse":
		_check("the panel says that somebody is being listened to", await _until(func(): return t.listening or game.playing, 90.0) and t.listening)
	if game.args.has("hush") or mood in ["slow", "mute"]:
		await _wait(2.0)
		_check("one need not hear them out", t._hot.any(func(h): return h[1] == "hush"))
		_push("hush")
		_check("and it goes on at once", await _until(func(): return not t.listening, 8.0))
	if not _check("the world opens all the same", await _until(func(): return game.playing, 240.0)):
		_because(game.world.trouble() if game.world else "")
		return
	# (whatever is written of it goes away again at the end)
	_shelf = game.folder
	await _wait(1.0)
	var n: int = game.world.woven()
	print("         %d entries of the past were let in, %.0f s in all" % [n, (Time.get_ticks_msec() - begun) / 1000.0])
	_because(game.world.trouble())
	_check("what was told is in it" if mood in ["good", "malformed"] else "and nothing is in it that does not belong there", n > 20 if mood == "good" else (n > 0 if mood == "malformed" else n == 0))
	# whoever told it: every place has something to say for itself
	var dumb := 0
	var his := 0
	var v: Array = game.world.places()
	for p in v:
		if p["culture"] > 8 or p.get("hidden", false):
			continue
		var s: Dictionary = game.world.place_story(p["id"])
		if s["began"].is_empty() and not p["gone"]:
			dumb += 1
		if ("".join(s["souls"]) + "".join(s["began"]) + "".join(s["bonds"])).contains("Nobody has found the door") or "".join(s["began"]).contains("The goat would not"):
			his += 1
	_check("every place says how it began (%d of %d do not)" % [dumb, v.size()], v.size() > 60 and dumb * 20 < v.size())
	_check("and the storyteller is heard on the map (%d places)" % his, his > 8 if mood == "good" else true)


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


## And whoever has a pad in their hands, and neither keys nor a mouse, walks and looks and opens the same windows with that; and is told which button it is, and not which key.
func _pad() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	await _outside()
	_stick(JOY_AXIS_RIGHT_X, 0.9)
	var yaw := p.yaw
	await _wait(0.4)
	_stick(JOY_AXIS_RIGHT_X, 0.0)
	_check("the right stick turns one's head", absf(wrapf(p.yaw - yaw, -PI, PI)) > 0.2)
	var from: Vector3 = w.player_spot()
	for go in 4:
		_stick(JOY_AXIS_LEFT_Y, -1.0)
		await _wait(0.8)
		_stick(JOY_AXIS_LEFT_Y, 0.0)
		if from.distance_to(w.player_spot()) > 0.8:
			break
		p.yaw += 1.6
	_check("the left one walks (%.1f m)" % from.distance_to(w.player_spot()), from.distance_to(w.player_spot()) > 0.8)
	_check("and it is a button that the hints speak of", Prefs.hint("use") == Prefs.BUTTONS["use"])
	var slot: int = game.hud.me["slot"]
	await _joy(JOY_BUTTON_RIGHT_SHOULDER)
	_check("the shoulders go along the belt", await _until(func(): return game.hud.me["slot"] == posmod(slot + 1, 9), 1.0))
	await _by_pad("bag")
	_check("a button opens the bag", await _until(_shows.bind("bag"), 2.0))
	await _wait(0.4)
	_stick(JOY_AXIS_LEFT_X, 1.0)
	var at: Vector2 = game.screen.mouse
	await _wait(0.4)
	_stick(JOY_AXIS_LEFT_X, 0.0)
	_check("in it the left stick takes the pointer about", game.screen.mouse.x > at.x + 20.0 or game.screen.pointer != Vector2.INF)
	game.screen.pointer = Vector2.INF
	await _joy(JOY_BUTTON_B)
	_check("and the right-hand button puts it away", await _until(_shows.bind(""), 2.0))
	await _press("crouch")
	_check("whoever touches a key is told of keys again", Prefs.hint("use") != Prefs.BUTTONS["use"])


## The button of a pad that is for the same as a key.
func _by_pad(a: String, secs := 0.08) -> void:
	var b: Variant = Pad.KEYS.find_key(a)
	if b != null:
		await _joy(b, secs)
		return
	var x: Variant = Pad.PULLS.find_key(a)
	if not _check("there is a button for \"%s\"" % a, x != null):
		return
	_stick(x, 1.0)
	await _wait(secs)
	_stick(x, 0.0)
	await _wait(0.15)


func _joy(b: int, secs := 0.08) -> void:
	for down: bool in [true, false]:
		var e := InputEventJoypadButton.new()
		e.button_index = b as JoyButton
		e.pressed = down
		Input.parse_input_event(e)
		await _wait(secs if down else 0.15)


func _stick(axis: int, k: float) -> void:
	var e := InputEventJoypadMotion.new()
	e.axis = axis as JoyAxis
	e.axis_value = k
	Input.parse_input_event(e)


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
	# (it takes up the whole page, and the consoles make room for it)
	await _press("map")
	_check("and %s shuts it" % Prefs.hint("map"), await _until(_shows.bind(""), 2.0))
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
	var boxed := func() -> bool: return _plain() and p._outline.visible and p._outline.mesh != null and p._outline.global_position == Vector3(p.aimed["cell"])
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
			if there and p.aimed["verbs"].is_empty():
				# a hand's breadth out of reach
				await _press("forward", 0.25)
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
	# (half of it; the other half is still a loaf)
	if not _check("bread that is pressed twice is eaten", await _until(func(): return _count("loaf of bread") <= n and game.hud.me["needs"][0] > 0.35, 2.0) and game.screen.held.is_empty()):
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


func _iron() -> void:
	var w: BloomWorld = game.world
	_guilty = true
	var id := 0
	await _press("slot8")
	_check("the collar is in slot 8", game.player._holds("NPC collar"))
	for go in 3:
		id = await _find()
		await _press_at(id, "alt")
		if await _until(func(): return w.chained() == id, 1.0):
			break
	if not _check("right mouse closes it round their neck", w.chained() == id):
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
	var id := 0
	for go in 3:
		# (whoever has just gone in at a door is not there to be drawn)
		id = await _find()
		await _press_at(id, "capsule")
		if await _until(func(): return w.canister().size() == 1, 1.0):
			break
	if not _check("J draws them into the jar", w.canister().size() == 1):
		_because(_view(id))
	else:
		# (whoever that is: somebody may have stepped in between)
		id = w.canister()[0]["id"]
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
	var down := false
	for go in 12:
		game.player.pitch = -0.75
		await _wait(0.12)
		if game.player.aimed.get("kind", "") != "person":
			# (and if there is no room to stand there, somewhere else)
			await _press("capsule")
			down = await _until(func(): return w.canister().is_empty(), 0.8)
			if down:
				break
		game.player.yaw += 0.6
	if not _check("J sets them down again", down):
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
	# (and not under a gate or an awning: those are as solid from below as from above)
	var here: Vector3 = w.player_spot()
	for go in 24:
		var over := w.player_spot() + Vector3(0, 1.7, 0)
		if [Vector3.ZERO, Vector3(0.4, 0, 0.4), Vector3(-0.4, 0, 0.4), Vector3(0.4, 0, -0.4), Vector3(-0.4, 0, -0.4)].all(func(o): return w.clear_to(over + o, Vector3.UP, 20.0) > 14.0):
			break
		w.player_at(w.settle(here + Vector3(cos(go * 2.4), 0.05, sin(go * 2.4)) * (3.0 + go)))
		await _wait(0.4)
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
	if not _check("%s gives one a line to say something on" % Prefs.hint("say"), await _until(_shows.bind("say"), 2.0)):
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
	if not _check("whoever one looks at has a name over their head", await _until(named, 3.0)):
		_because("%s; names over %s" % [_view(id), game.world.faces(17.0).map(func(f): return "%s %d (%.1f m)" % [f["name"], f["id"], _gap(f["id"])])])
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
	for s: Array in [["bag", {}], ["map", {}], ["market", {}], ["settings", {}], ["pause", {}], ["sleep", {}], ["help", {}], ["person", {"id": id}], ["admin", {}], ["pages", {"page": "book", "title": "On bread", "text": "Flour, water, salt and time."}], ["pages", {"page": "book", "title": "Ada to Tom", "text": "Tom,\n\nIt rained.\n\nAda", "paper": "Letter", "sign": "letter"}], ["pages", {"page": "book", "title": "Tom Marsh", "text": "Tom Marsh\n560 to 611", "paper": "Gravestone", "sign": "skull"}]] + ["people", "party", "phone", "board", "standing"].map(func(q): return ["pages", {"page": q}]):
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
		_check("%s (%d of %d)" % [how[0], room - left, spare], left < room and await _until(func(): return rounds.call() == room, 8.0) and _count("cartridge") <= spare - (room - left))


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


## Furniture and goods: out of the bag and onto the ground, a cup set on a table, drunk up and
## broken, a lamp put out, a chair sat in.
func _things() -> void:
	var w: BloomWorld = game.world
	await _alone()
	if not _check("there is a bit of ground to furnish", await _open_ground()):
		return
	_check("right mouse stands a table there", await _set_down("table"))
	_check("and it is out of the bag", not _has("table"))
	var over := func() -> bool: return _at() == "table" and game.player.aimed.get("hand", "") == "Put it down"
	var cup := false
	for go in 3:
		await _take("mug of coffee")
		var may := await _seek(over)
		if go == 0:
			_check("over a table a mug would be put down (%s)" % game.player.aimed.get("hand", ""), may)
		game.hud.notes.rows.clear()
		await _press("alt")
		cup = await _sight("mug of coffee")
		if cup:
			break
		# (whoever walks through between is what one looks at, just then; and with nothing to put it down on one drinks it)
		_because("not there: looking at %s, with %s in the hand, told %s" % [_at(), game.player._held().get("name", "nothing"), game.hud.notes.rows.map(func(r): return r["text"])])
		await _sight("table")
	_check("and it stands on it", cup)
	await _press("use")
	await _press("use")
	_check("E drinks it, in two swallows", await _until(func(): return _at() == "empty mug", 1.5))
	await _press("attack")
	_check("and the left button breaks it", not await _sight("empty mug"))
	var stands := false
	for go in 3:
		await _sight("table")
		if game.player.aimed.get("kind", "") == "thing":
			# (somebody has dropped something just there)
			await _press("use")
			await _sight("table")
		if _at() != "table":
			# (it has gone the way of the cup, for one blow is enough for whoever is allowed everything)
			await _set_down("table")
		await _take("candelabra")
		# (its top, and not one of its legs)
		await _seek(func(): return _at() == "table" and game.player.aimed.get("hand", "") == "Put it down")
		await _press("alt")
		stands = await _sight("candelabra")
		if stands:
			break
	if not _check("there is room for a light", stands):
		_because("looking at %s, with %s in the hand" % [game.player.aimed, game.player._held().get("name", "nothing")])
		_because("and was told %s" % [game.hud.notes.rows.map(func(r): return r["text"])])
	var was: String = _verb()
	await _press("use")
	_check("it is put out (%s, %s)" % [was, _verb()], await _until(func(): return _verb() != was and _verb() != "", 1.5))
	await _press("other")
	_check("and picked up again", await _until(func(): return _has("candelabra"), 1.5))
	game.player.yaw += PI
	if await _open_ground():
		if _check("an armchair goes where one looks", await _set_down("armchair")):
			await _press("use")
			_check("and one sits down in it", await _until(func(): return w.is_seated(), 1.5))
			await _press("forward", 0.4)
			_check("and gets up again", await _until(func(): return not w.is_seated(), 2.0))


## Everything gives to bare hands in the end; a panel comes off its wall as a panel and goes back as one; and no black box is drawn
## round a thing, or through one.
func _wreck() -> void:
	var w: BloomWorld = game.world
	var p = game.player
	# (whoever is allowed everything needs one blow for anything)
	w.god(false)
	await _alone()
	for n: String in ["washing line", "wardrobe", "armchair"]:
		var there := false
		for go in 4:
			# (somebody may be walking through just there, or it has been set down behind something)
			if await _open_ground():
				await _take(n)
				await _press("alt")
				there = await _sight(n)
				if there:
					break
			p.yaw += 0.9
		if not _check("the %s stands there" % n, there):
			print("        looking at ", p.aimed, ", in the hand ", p._held().get("name", "nothing"))
			continue
		await _bare()
		_check("it has its corners marked, and no black box", Hud.framed(p.aimed) and not p._outline.visible)
		await _snap(n)
		await _press("attack")
		if not _check("one blow does not bring it down", await _sight(n)):
			continue
		_check("but whoever keeps at it has it in pieces", await _break(n, 14.0))
		p.yaw += 0.7
	# ---- a wall, and a panel on it
	w.set_form(0)
	await _take("stone brick")
	var at := Vector3i.ZERO
	var stood := false
	for go in 12:
		# (all round, and then somewhere else: there are props and rails in the way in a town of miners)
		if go in [4, 8]:
			await _open_ground()
		if p._held().get("name", "") != "stone brick":
			await _take("stone brick")
		# (a little further off than for a chair: nothing is built where somebody stands, and that goes for oneself)
		p.pitch = -0.62
		await _wait(0.2)
		if p.aimed.get("top", false) and p.aimed.get("dist", 0.0) > 2.2 and p.aimed.get("dist", 9.0) < 4.2:
			at = p.aimed["cell"]
			await _press("alt")
			stood = await _until(func(): return p.aimed.get("name", "") == "stone brick", 1.0) or await _sight("stone brick")
			# (where furniture stands next to it no edges are drawn: a line would go through that)
			if stood and p.aimed.get("frame", false):
				break
		p.yaw += 0.7
	if not _check("a block stands there", stood):
		print("        looking at ", p.aimed, ", in the hand ", p._held().get("name", "nothing"))
		return
	if not _check("a block has its edges drawn", await _until(func(): return p._outline.visible and p._outline.mesh != null, 1.0)):
		_because("looking at %s from %s" % [p.aimed, w.player_spot()])
	await _snap("block")
	# (at its side: where one looks from is a step or two away, or one more if it is right before one's feet)
	for step in 4:
		p.pitch = -0.3
		await _wait(0.2)
		for go in 14:
			if p.aimed.get("name", "") == "stone brick" and not p.aimed.get("top", true):
				break
			p.pitch -= 0.06
			await _wait(0.1)
		if p.aimed.get("name", "") == "stone brick" and not p.aimed.get("top", true):
			break
		await _press("back", 0.25)
	var side := func() -> bool: return p.aimed.get("name", "") == "stone brick" and not p.aimed.get("top", true)
	var wall: Vector3i = at
	var hung := false
	for go in 4:
		if not side.call():
			# (from another side, then)
			p.look_at_point(Vector3(at) + Vector3(0.5, 0.5, 0.5))
			await _wait(0.2)
			if not await _seek(side):
				await _press(["left", "right"][go % 2], 0.5)
				continue
		wall = p.aimed["cell"]
		# (somebody may be walking by just there, and nothing is hung up in anybody's face)
		await _take("oak panelling")
		w.set_form(9)
		await _press("alt")
		w.set_form(0)
		hung = await _sight("oak panelling")
		if hung:
			break
		await _wait(1.0)
	if not _check("a panel goes on the side of it", hung):
		_because("looking at %s from %s, with %s in the hand" % [p.aimed, w.player_spot(), p._held().get("name", "nothing")])
		return
	var b: AABB = p.aimed["box"]
	_check("it is as thin as it looks (%.2f m), with its corners marked and no black box" % b.get_shortest_axis_size(), b.get_shortest_axis_size() < 0.2 and Hud.framed(p.aimed) and not p._outline.visible)
	await _snap("panel")
	await _bare()
	_check("bare hands have it off again", await _break("oak panelling", 6.0))
	await _until(func(): return _has("oak panelling sheet"), 1.5)
	if not _has("oak panelling sheet"):
		# (it has fallen somewhere at the foot of the wall: one goes and stands on whatever lies about there)
		var stood_at: Vector3 = w.player_spot()
		var lies = w.loose_things()
		for t in lies if lies is Array else []:
			if not _has("oak panelling sheet") and (t["at"] as Vector3).distance_to(stood_at) < 7.0:
				w.player_at(t["at"] + Vector3(0, 0.1, 0))
				await _until(func(): return _has("oak panelling sheet"), 1.2)
		w.player_at(stood_at)
		await _wait(0.4)
	if not _check("and it is still a panel, in the bag", _has("oak panelling sheet")):
		_because("standing at %s, the wall at %s, and lying about: %s" % [w.player_spot(), wall, w.loose_things()])
	else:
		await _take("oak panelling sheet")
		# (one has taken a step or two since)
		await _sight("stone brick")
		for go in 14:
			if p.aimed.get("cell", at) == wall and not p.aimed.get("top", true):
				break
			p.pitch += -0.05 if p.aimed.get("cell", at) == wall else 0.03
			await _wait(0.1)
		await _press("alt")
		_check("which goes back on its wall, as thin as it was", await _sight("oak panelling") and p.aimed["box"].get_shortest_axis_size() < 0.2)


## A picture of it, for whoever asked for some (`snaps=/a/folder`, and not headless).
func _snap(n: String) -> void:
	if game.args.has("snaps"):
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png("%s/%s.png" % [game.args["snaps"], n.replace(" ", "_")])


## Nothing in the hand.
func _bare() -> void:
	var b: Array = game.world.me().get("belt", [])
	for i in b.size():
		if not (b[i] is Dictionary):
			await _press("slot%d" % (i + 1))
			return


## Keep the button down until it is no longer there.
func _break(n: String, secs: float) -> bool:
	var till := Time.get_ticks_msec() + int(secs * 1000.0)
	while Time.get_ticks_msec() < till:
		_key("attack", true)
		var seen := [0.0]
		if game.args.has("snaps"):
			await _until(func(): return game.hud.dig > 0.45, secs)
			await _snap(n + " giving")
		await _until(func(): seen[0] = maxf(seen[0], game.hud.dig); return seen[0] > 0.05 and _at() != n, (till - Time.get_ticks_msec()) / 1000.0)
		_key("attack", false)
		await _wait(0.4)
		# (somebody may just have walked through between)
		if _at() != n:
			return seen[0] > 0.05
	return false


## A thing to ride, and everything one does with it.
func _wheels() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	var c: int = int(game.args.get("culture", "0"))
	var kind: String = ["cart", "coach", "bicycle", "bicycle", "cart", "handcart", "cart", "handcart", "cart", "handcart"][c]
	await _outside()
	# somewhere with room for it: the first clear spot round about
	var from: Vector3 = w.player_spot()
	var id := 0
	for go in 60:
		var a := go * 0.79
		var at: Vector3 = w.settle(from + Vector3(cos(a), 0, sin(a)) * (4.0 + go * 0.7))
		# facing wherever there is the longest stretch of road, if there is any
		var room := 0.0
		for k in 16:
			var b := k * TAU / 16.0
			var far := minf(w.clear_to(at + Vector3(0, 0.7, 0), Vector3(-sin(b), 0, -cos(b)), 12.0), w.clear_to(at + Vector3(0, 0.7, 0), Vector3(sin(b), 0, cos(b)), 12.0) * 3.0)
			if far > room:
				room = far
				a = b
		if room < 8.0:
			continue
		id = w.loose_wheels(kind, at, a, c, 2, 77 + go)
		if await _until(func(): return int(w.wheels_near(at, kind).get("id", 0)) == id, 3.0):
			# (and nothing may stand between it and whoever gets on: a post, or a barrier)
			var q: Dictionary = w.wheels_near(at, kind)
			var way: Vector3 = q["sill"] - w.settle(q["door"]) - Vector3(0, 1.5, 0)
			if w.clear_to(q["sill"] - way, way.normalized(), way.length()) > way.length() - 0.2:
				from = at
				break
	var it: Dictionary = w.wheels_near(from, kind)
	if not _check("a %s stands there" % kind, id > 0 and not it.is_empty()):
		return
	w.player_at(w.settle(it["door"]))
	await _wait(0.25)
	p.look_at_point(it["sill"])
	await _wait(0.25)
	if p.aimed.get("kind", "") != "wheels":
		# (there may be a post right before one's nose)
		await _seek(func(): return p.aimed.get("kind", "") == "wheels")
	_check("one can point at it: %s" % p.aimed.get("name", "nothing"), p.aimed.get("kind", "") == "wheels")
	# (from where one happens to stand the basket may come first, and getting on second: then it is the other key)
	var first: PackedStringArray = p.aimed.get("verbs", PackedStringArray())
	await _press("other" if first.size() > 1 and first[0] != "Get on" and first[1] == "Get on" else "use")
	if not _check("E gets on", await _until(func(): return p.move.get("riding", false), 2.0)):
		_because("it offers %s and says %s" % [p.aimed.get("verbs", []), game.hud.notes.rows.map(func(r): return r["text"])])
		return
	await _wait(0.4)
	_check("and it is one's own to drive", p.ride.get("seat", 9) == 0 and p.ride["name"] == kind)
	var was: Vector3 = w.player_spot()
	var got := 0.0
	# forwards, and if there is a wall there, backwards
	# (an ox takes its time to get going)
	for k in ["forward", "back"]:
		if got < 1.2:
			_key(k, true)
			await _until(func(): return was.distance_to(w.player_spot()) > 1.4, 7.0)
			_key(k, false)
			await _wait(0.2)
			got = maxf(got, was.distance_to(w.player_spot()))
	if not _check("W and S drive it (%.1f m)" % got, got > 1.0):
		print("        ", w.all_about(w.player_spot()), " at ", w.player_spot(), " room ", w.clear_to(p.move["eye"], Vector3(-sin(p.move["yaw"]), 0, -cos(p.move["yaw"])), 12.0), " ", p.ride)
	await _press("jump", 1.2)
	_check("Space holds it", await _until(func(): return p.move.get("speed", 9.0) < 0.4, 4.0))
	var lit: bool = p.ride["lit"]
	await _press("lantern")
	_check("L is the lantern", await _until(func(): return p.ride["lit"] != lit, 1.0))
	await _press("bell")
	await _press("chase")
	# (as far behind as there is room)
	_check("V looks on from behind", p.third == 1 and await _until(func(): return p.cam.global_position.distance_to(p.move["eye"]) > 0.6, 1.5))
	await _press("chase")
	await _press("use")
	if _check("E gets off again", await _until(func(): return not p.move.get("riding", false), 2.0)):
		await _wait(0.4)
		var here: Vector3 = w.player_spot()
		# (a step up or down from where one lands is still beside it)
		if not _check("beside it, and not in a wall", await _until(func(): here = w.player_spot(); return here.distance_to(w.settle(here)) < 1.2, 2.0) and here.distance_to(w.wheels_near(here, kind)["at"]) < 5.0):
			_because("at %s, settled at %s, and it at %s" % [here, w.settle(here), w.wheels_near(here, kind).get("at", "nowhere")])
	_check("and it stays where it was left", w.wheels_near(w.player_spot(), kind).get("id", 0) == id)


## Books, boards, walls and letters: they open, there is something on them, and it is still there the next time.
func _papers() -> void:
	var w: BloomWorld = game.world
	# (what it says when the hand that writes it has stopped)
	var words := func() -> String: return game.screen.text if game.screen and game.screen.get("page") == "book" and game.screen.due.is_empty() else ""
	var here: Vector3 = w.player_spot()
	# ---- a book, in the hand
	await _take("book")
	game.player.pitch = 0.9
	await _wait(0.3)
	await _press("alt")
	_check("a book opens in the hand", await _until(func(): return words.call().length() > 120, 9.0))
	var first: String = words.call()
	await _wait(0.5)
	_push("done")
	_check("and is put away", await _until(func(): return game.screen == null, 2.0))
	await _press("alt")
	_check("it says the same again", await _until(func(): return words.call() == first, 3.0))
	_push("done")
	await _until(func(): return game.screen == null, 2.0)
	# ---- the board, and a letter for whoever is standing there
	var id: int = w.show_letter()
	_check("somebody has written to one", id > 0)
	game.open("pages", {"page": "board"})
	await _wait(0.5)
	var d: Dictionary = w.board()
	_check("it hangs at the board (%d for you, %d for everybody)" % [d["letters"].size(), d["pinned"].size()], d["letters"].size() > 0)
	_push("l%d" % id)
	_check("and opens", await _until(func(): return words.call().length() > 60, 3.0))
	_because(words.call().replace("\n", " / ").left(170))
	await _wait(0.3)
	_push("done")
	_check("under it is the board again", await _until(func(): return game.screen and game.screen.page == "board", 2.0))
	_check("the letter is in the bag", w.me().get("belt", []).any(func(s): return s is Dictionary and s["name"].contains("letter")) or w.has_letter(id))
	game.shut(game.screen)
	await _wait(0.4)
	# ---- and under the skin, where it says who was asked what
	game._debug()
	await _wait(0.6)
	_check("F7 opens", game.overlay != null)
	for i in 4:
		if game.overlay != null:
			game._debug()
			await _wait(0.3)
	# ---- what hangs on the walls hereabouts
	if not _check("something hangs on the walls", await _until(func(): return w.papers().size() > 0, 25.0)):
		return
	await _wait(4.0)
	var all: Array = w.papers()
	var sorts := {}
	for p in all:
		sorts[p["name"]] = sorts.get(p["name"], 0) + 1
	_because(sorts)
	_check("each of it says something", all.all(func(p): return String(p["text"]).length() > 3 or p["name"] == "travelling trunk"))
	var read := 0
	for sort in sorts:
		for p in all.filter(func(q): return q["name"] == sort).slice(0, 8):
			if sort == "travelling trunk":
				continue
			# stand in front of it, and look at it
			var out := Vector3(-sin(p["yaw"]), 0, -cos(p["yaw"]))
			w.player_at(p["at"] + out * 1.3 - Vector3(0, 1.3, 0))
			await _wait(0.4)
			game.player.look_at_point(p["at"] + Vector3(0, 0.18, 0))
			await _wait(0.3)
			if _at() != sort and not await _sight(sort):
				_because("%s at %s, looking %s: from %s one sees %s" % [sort, p["at"], out, w.player_spot(), game.player.aimed])
				continue
			await _press("use")
			var ok := await _until(func(): return words.call().length() > 3, 9.0)
			_check("%s can be read: %s" % [sort, words.call().replace("\n", " / ").left(110)], ok)
			_push("done")
			await _until(func(): return game.screen == null, 2.0)
			read += 1
			break
	_check("one can read what hangs there (%d sorts of %d)" % [read, sorts.size()], read > 0)
	w.player_at(here)
	await _wait(0.5)
	# ---- and with somebody to ask, the words are their own
	if game.args.has("mind"):
		# what stands over the doors is what whoever keeps them would have there; and everybody has it from the same place
		var told := func() -> Array: return w.fronts().filter(func(f): return f["told"])
		_check("whoever keeps a business has been asked for its name", await _until(func(): return not told.call().is_empty() or w.mind_state()["log"].any(func(l): return l["what"].contains("over") and l["came"].contains("|")), 40.0))
		# (nothing changes while one looks at it)
		for go in 24:
			game.player.yaw += PI * 0.5
			await _wait(1.0)
			if told.call().size() > 1:
				break
		await _wait(2.0)
		var over: Array = told.call()
		var plain := func(n: String) -> String: return n.trim_prefix("the ").to_lower()
		_check("and it is up (%d of %d doors: %s)" % [over.size(), w.fronts().size(), ", ".join(over.slice(0, 4).map(func(f): return f["front"]))], not over.is_empty())
		_check("what is painted there is what it is called", w.fronts().all(func(f): return f["name"] == "" or plain.call(f["front"]) == plain.call(f["name"])))
		var plan: Dictionary = w.town_plan(over[0]["town"]) if not over.is_empty() else {}
		_check("and the map says so too", not over.is_empty() and over.all(func(f): return f["town"] != over[0]["town"] or Array(plan["names"]).any(func(n): return String(n).begins_with(f["name"] + ","))))
		_check("no two are called the same", over.map(func(f): return plain.call(f["name"])).size() == over.reduce(func(d, f): d[plain.call(f["name"])] = true; return d, {}).size())
		_check("the model has been asked to write", await _until(func(): return w.papers().any(func(p): return p["told"]) or w.mind_state()["log"].any(func(l): return l["what"].contains("writ")), 30.0))
		# whoever has to decide something is asked, and what they say leans on the scale
		var n: int = w.show_questions()
		_check("somebody is asked before it is done (%d)" % n, n > 0)
		_check("and has said something to it", await _until(func(): return w.mind_state()["asked"].any(func(v): return v["said"] != ""), 40.0))
		for v in w.mind_state()["asked"]:
			var moved: float = v["ways"].map(func(x): return absf(x["moved"])).max() if v["ways"].size() > 0 else 0.0
			print("          %s: \"%s\" (moved by %.2f at most) %s" % [v["about"], v["said"], moved, v["done"]])
			_check("no further than it may", moved <= 0.351)
		for l in w.mind_state()["log"].slice(0, 6):
			print("          ", l["what"], ": ", String(l["came"]).left(120))


## A town by day and by night: what its parts are called, shops that shut, where the lights are, and what one has on.
func _town() -> void:
	var w: BloomWorld = game.world
	w.god(true)
	# ---- names
	var night: Dictionary = w.quarter_near("Night")
	var homes: Dictionary = w.quarter_near("Homes")
	if not _check("there is a quarter that lives at night and one that does not (%s, %s)" % [night.get("name", "none"), homes.get("name", "none")], not night.is_empty() and not homes.is_empty()):
		return
	await _stand(homes["at"])
	var me: Dictionary = await _self()
	_check("one is told where one has come to: %s, %s" % [me["ward"], me["ward_is"]], me["ward"] == homes["name"] and me["ward_is"] != "")
	_check("the town is written under it, and the street: %s" % me["street"], game.hud._ward == homes["name"] and me["street"] != "")
	var plan: Dictionary = w.town_plan(homes["place"])
	_check("the map has them too (%d quarters, %d streets)" % [plan["wards"].size(), plan["ways"].size()], plan["wards"].size() > 2 and plan["ways"].size() > 8)
	# ---- a shop, in the morning and in the small hours
	var shop: Dictionary = {}
	for k in ["tailor", "grocer", "general store", "butcher", "bookshop"]:
		if shop.is_empty() or not w.premises(shop["town"], shop["lot"]).get("open", false):
			w.set_time(11.0, 0.8)
			shop = w.lot_near(k, -1)
	var door: Vector3 = shop["entry"]
	await _stand(door + (door - shop["mid"]).normalized() * 5.0)
	await _until(func(): return w.premises(shop["town"], shop["lot"])["lamps"] > 0, 12.0)
	await _wait(6.0)
	var p: Dictionary = w.premises(shop["town"], shop["lot"])
	_check("%s keeps hours: %s" % [shop["name"], p["hours"]], p["hours"] != "" and p["board"] >= 0.0)
	# (whoever has only just come in with the clock still has the key in their hand)
	var right := func() -> bool:
		p = w.premises(shop["town"], shop["lot"])
		# (whoever keeps it may have stepped out for a moment: then it is open still, and nobody has locked up)
		return (p["board"] > 0.5 and not p["bolted"]) if p["open"] and not p["barred"] else p["board"] < 0.5
	if not _check("at eleven it is open, or its board says why not", await _until(right, 20.0)):
		print("        ", w.premises(shop["town"], shop["lot"]))
	# the clock is moved on, and nobody has stood at the counter all that time waiting to be looked at
	w.set_time(2.5, 0.8)
	# (now and then somebody goes home and forgets the key, and the watch finds it so. Then it is for the next shop to show that they do
	# lock up)
	var forgot := []
	for k in ["tailor", "grocer", "general store", "butcher", "bookshop"]:
		if not w.premises(shop["town"], shop["lot"])["forgotten"]:
			break
		forgot.append(shop["name"])
		var other: Dictionary = w.lot_near(k, -1)
		if not other.is_empty() and not forgot.has(other["name"]):
			shop = other
			door = shop["entry"]
			await _stand(door + (door - shop["mid"]).normalized() * 5.0)
	await _until(func(): return w.premises(shop["town"], shop["lot"])["bolted"], 8.0)
	p = w.premises(shop["town"], shop["lot"])
	if not _check("at half past two in the night %s is locked%s" % [shop["name"], "" if forgot.is_empty() else " (and not %s, where somebody forgot)" % ", ".join(forgot)], p["bolted"] and p["barred"] and forgot.size() < 3):
		_because(p)
	_check("the board is turned and the lamps are out (%d of %d burn)" % [p["lit"], p["lamps"]], p["board"] < 0.5 and await _until(func(): return w.premises(shop["town"], shop["lot"])["lit"] == 0, 8.0))
	var says := func() -> bool: return String(game.player.aimed.get("sub", "")).begins_with("locked")
	var from_it: Vector3 = (door - shop["mid"]).normalized()
	# (straight in front of it, nearer, or to one side: there are houses with a post before the door)
	for o: Vector3 in [Vector3.ZERO, from_it * 2.0, from_it * 3.0, from_it * 2.5 + from_it.cross(Vector3.UP) * 1.5, from_it * 2.5 - from_it.cross(Vector3.UP) * 1.5]:
		if o != Vector3.ZERO:
			await _stand(p["door"] + o)
		game.player.look_at_point(p["door"] + Vector3(0, 1.1, 0))
		if await _until(says, 1.5):
			break
	if not _check("and the door says so itself: %s" % game.player.aimed.get("sub", "nothing"), says.call()):
		_because("the door is at %s, one stands at %s and looks at %s" % [p["door"], w.player_spot(), game.player.aimed])
	# ---- eleven at night, in the one street and in the other
	w.set_time(22.9, 0.8)
	await _stand(night["at"])
	await _wait(5.0)
	# (in a small town the one is just round the corner from the other, and nobody is to be counted twice)
	var round_about := minf(48.0, Vector2(night["at"].x, night["at"].z).distance_to(Vector2(homes["at"].x, homes["at"].z)) * 0.5)
	var out: Dictionary = w.out_and_about(round_about)
	var loud := 0
	# (on a feast they are out everywhere, and that is another matter)
	for k in out:
		loud += 0 if k == "Revel" else out[k]
	# (in the middle of it: `quarter_near` looks for the street with the most inns in it, and that is right for the one quarter only)
	var mid: Vector3 = homes["at"]
	for q: Dictionary in plan["wards"]:
		if q["name"] == homes["name"]:
			mid = Vector3(q["at"].x, w.terrain.ground_height(q["at"].x, q["at"].y), q["at"].y)
	await _stand(mid)
	await _wait(5.0)
	var still: Dictionary = w.out_and_about(round_about)
	var calm := 0
	for k in still:
		calm += 0 if k == "Revel" else still[k]
	if not _check("at eleven there are people out for the evening in %s (%d: %s) and hardly any in %s (%d: %s)" % [night["name"], loud, out, homes["name"], calm, still], loud > 0 and calm <= maxi(loud / 2, 3)):
		for q: Dictionary in w.people():
			var who: Dictionary = w.person(q["id"])
			if w.feet_of(q["id"]).distance_to(w.player_spot()) < round_about and not String(who.get("status", "")).begins_with("sleep"):
				_because("%s, %s, %.0f m off: %s" % [who.get("name", "?"), who.get("role", "?"), w.feet_of(q["id"]).distance_to(w.player_spot()), who.get("status", "?")])
	# ---- what one has on
	w.set_time(12.0, 0.8)
	var id: int = await _find()
	await _up_to(id)
	var had := {}
	for g in w.person(1)["wear"]:
		if g["slot"] in ["OuterTop", "OuterBottom", "Jacket"] and g.has("item"):
			had[g["item"]["name"]] = true
	w.wear(1, "OuterTop", -1)
	w.wear(1, "Jacket", -1)
	w.wear(1, "OuterBottom", -1)
	for go in 16:
		me = await _self()
		if me["dress"]["shame"] > 0.3:
			break
		await _wait(0.5)
	_check("without one's %s one stands there in %s, and feels it (%.2f, %d looking)" % [", ".join(had.keys()), me["dress"]["in"], me["dress"]["shame"], me["dress"]["eyes"]], me["dress"]["shame"] > 0.25)
	var bag: Array = w.person(1)["bag"]
	for i in bag.size():
		if bag[i] is Dictionary and had.has(bag[i]["name"]):
			w.wear(1, "", i)
	# (not from one moment to the next)
	for go in 16:
		await _wait(0.5)
		me = await _self()
		if me["dress"]["shame"] < 0.25:
			break
	_check("and dressed again it passes (%.2f)" % me["dress"]["shame"], me["dress"]["shame"] < 0.25)
	# ---- a bench makes a shop of a house, whoever carries it in
	var made: Dictionary = w.open_shop("baker's oven")
	if _check("somebody carries an oven into a house, and it is a bakery: %s" % made.get("name", "nobody does"), not made.is_empty()):
		await _stand(made["entry"] + (made["entry"] - made["mid"]).normalized() * 4.0)
		await _until(func(): return w.premises(made["town"], made["lot"])["board"] >= 0.0, 8.0)
		p = w.premises(made["town"], made["lot"])
		var bench: String = w.block_at(made["bench"] + Vector3(0, 0.5, 0))
		if not _check("the oven stands in it, and by the door hangs a board: %s" % p["hours"], bench == "baker's oven" and p["board"] >= 0.0 and p["hours"] != ""):
			_because("in the place of the oven: %s; the board: %s; %s" % [bench, p["board"], made])
	w.god(false)


## A city that is on nobody's map, and is not empty: somebody looks up, and has had the words ready for a very long time.
func _lost() -> void:
	var w: BloomWorld = game.world
	var from: Vector3 = w.player_spot()
	var at: Vector3 = w.find_place(-1, "kept")
	if not _check("there is a city that nobody has found", at != Vector3.ZERO):
		return
	_check("and nothing on the map says so", not w.map_places().any(func(p): return p["hidden"]))
	w.god(true)
	w.set_time(10.0, 0.8)
	await _stand(at)
	var there := func() -> Array: return range(24).map(func(k): return w.who_near(k)).filter(func(i): return i > 1)
	_check("there are people in it (%d in sight)" % there.call().size(), await _until(func(): return there.call().size() > 2, 30.0))
	var said := func() -> Array:
		var v := []
		for i: int in there.call():
			v.append_array(w.talk_log(i).filter(func(e): return e["by"] == "them").map(func(e): return "%s: %s" % [w.person(i)["name"], e["text"]]))
		return v
	# (whoever sees one first comes over; and if they are all indoors one goes and looks)
	var heard: bool = await _until(func(): return not said.call().is_empty(), 25.0)
	if not heard:
		await _up_to(await _find())
		heard = await _until(func(): return not said.call().is_empty(), 25.0)
	_check("and somebody has a word for whoever comes in (%s)" % ("; ".join(said.call().slice(0, 3)) if heard else "nobody said anything"), heard)
	var mark: Array = w.map_places().filter(func(p): return p["hidden"])
	_check("from now on it is on one's own map: %s" % ", ".join(mark.map(func(p): return "%s, a %s of %s, %d people" % [p["name"], p["what"], p["people_name"], p["folk"]])), mark.size() == 1 and mark[0]["folk"] > 30 and not mark[0]["gone"])
	await _stand(from)


## Stand somewhere, once the ground is there to stand on.
func _stand(at: Vector3) -> void:
	game.world.player_at(at + Vector3(0, 2, 0))
	var t := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t < 20000 and (Time.get_ticks_msec() - t < 1500 or game.world.frame(0.0, game.player.cam.global_position) > 0):
		await get_tree().process_frame
	game.world.player_at(game.world.settle(at))
	await _wait(2.0)


## What moves in a building is as solid as the rest of it, and takes along whoever stands on it.
func _rides() -> void:
	var w: BloomWorld = game.world
	var p = game.player
	var l: Dictionary = w.lot_near("carousel", -1)
	if l.is_empty():
		return
	await _stand(l["entry"])
	# the largest thing in its middle is what goes round
	var wheel: Node3D = null
	for n in w.get_children():
		if n is MeshInstance3D and n.mesh and n.mesh.get_aabb().size.x > 12.0 and Vector2(n.global_position.x - l["mid"].x, n.global_position.z - l["mid"].z).length() < 4.0:
			wheel = n
	if not _check("there is a roundabout in the middle of it", wheel != null):
		return
	var c := wheel.global_position
	var round := func() -> float: return atan2(p.move["pos"].x - c.x, p.move["pos"].z - c.z)
	# on its boards, between the glass and the horses
	w.player_at(c + Vector3(3.4, 1.2, 0))
	var on := await _until(func(): return p.move.get("ground", false) and absf(p.move["pos"].y - c.y - 0.5) < 0.2, 4.0)
	if not _check("one stands on its boards (%.2f above them)" % (p.move["pos"].y - c.y - 0.5), on):
		return
	var was := [round.call(), wheel.rotation.y, p.yaw]
	await _wait(4.0)
	var by := [round.call(), wheel.rotation.y, p.yaw]
	for i in 3:
		by[i] = wrapf(by[i] - was[i], -PI, PI)
	var out := Vector2(p.move["pos"].x - c.x, p.move["pos"].z - c.z).length()
	_check("and it takes one round with it (%.2f of %.2f, %.1f m from the middle)" % [by[0], by[1], out], absf(by[1]) > 0.3 and absf(by[0] - by[1]) < 0.25 and absf(out - 3.4) < 0.5)
	_check("and turns one with it (%.2f)" % by[2], absf(by[2] - by[1]) < 0.1)
	# through the glass in the middle nobody goes
	var d: Vector3 = c - p.move["pos"]
	p.yaw = atan2(-d.x, -d.z)
	await _press("forward", 1.6)
	out = Vector2(p.move["pos"].x - c.x, p.move["pos"].z - c.z).length()
	_check("and what stands in the middle keeps one out (%.1f m)" % out, out > 1.4)


## The rod, by the water: a line that goes out, somebody at the end of it after a while, and a fish in the bag. And what needle and compass do.
func _rod() -> void:
	var w: BloomWorld = game.world
	var p = game.player
	var l := {}
	for n: String in ["fishery", "wharf", "boatyard"]:
		if l.is_empty():
			l = w.lot_near(n, -1)
	if l.is_empty():
		return
	await _stand(l["entry"])
	var wet := func(v: Vector3) -> bool:
		var h: float = w.terrain.ground_height(v.x, v.z)
		return "water" in [w.block_at(Vector3(v.x, h - 0.5, v.z)), w.block_at(Vector3(v.x, h + 0.5, v.z))]
	# somewhere dry, with a good deal of water before it, and no wall or railing in between
	var spots := []
	for i in 2400:
		var a := i * 2.4
		var c: Vector3 = l["entry"] + Vector3(cos(a), 0, sin(a)) * (2.0 + i * 0.03)
		if wet.call(c) or spots.any(func(s): return s[0].distance_to(c) < 4.0):
			continue
		for d: Vector3 in [Vector3.FORWARD, Vector3.BACK, Vector3.LEFT, Vector3.RIGHT]:
			if range(2, 9).all(func(k): return wet.call(c + d * k) and wet.call(c + d * k + d.cross(Vector3.UP) * 2.0) and wet.call(c + d * k - d.cross(Vector3.UP) * 2.0)):
				spots.append([Vector3(c.x, w.terrain.ground_height(c.x, c.z), c.z), d])
				break
		if spots.size() == 5:
			break
	if not _check("there is water by the %s" % l.get("name", "harbour"), not spots.is_empty()):
		return
	# (asked just when nobody has time to answer there is no answer)
	var line := func() -> Array:
		var all = w.ropes()
		return [] if all == null else all.filter(func(r): return r.get("thin", 1.0) < 1.0)
	var out := func() -> bool: return not line.call().is_empty()
	for s: Array in spots:
		await _stand(s[0])
		p.yaw = atan2(-s[1].x, -s[1].z)
		await _take("fishing rod")
		for down: float in [-0.42, -0.3, -0.55, -0.2]:
			p.pitch = down
			await _wait(0.4)
			await _press("alt")
			if await _until(out, 0.6):
				break
		if out.call():
			break
	var fish := _count("fish")
	var bites := func() -> bool: return line.call().any(func(r): return r["strain"] > 0.0)
	for go in 5:
		if not out.call():
			await _wait(0.4)
			await _press("alt")
		if not _check("the line goes out", await _until(out, 1.5)):
			_because([p.aimed, p._held(), game.hud.notes.rows.map(func(r): return r["text"])])
			return
		if go == 0:
			_snap("rod")
			# (whoever leaves their finger on the button has not pressed it twice)
			await _press("alt")
			await _until(func(): return not out.call(), 1.5)
			await _wait(0.2)
			await _press("alt", 0.9)
			_check("a long press is one throw, and the line stays out", await _until(out, 1.0) and out.call())
		if not _check("and something takes it", await _until(bites, 50.0)):
			return
		await _press("alt")
		await _wait(0.3)
		# (there may be nothing but weed on it)
		if _count("fish") > fish:
			break
	_check("whoever strikes in time has a fish (%d)" % (_count("fish") - fish), _count("fish") > fish)
	for q: Array in [["compass", "You are looking ", "the compass says where one looks"], ["needle and thread", "thread", "and the needle finds something to do, or says so"]]:
		await _take(q[0])
		await _wait(0.4)
		await _press("alt")
		if not _check(q[2], game.hud.notes.rows.any(func(r): return q[1] in String(r["text"]))):
			_because([p._held(), game.hud.notes.rows.map(func(r): return r["text"])])


## Weather: it comes by degrees, leaves something on whoever is out in it, and no setting of the picture breaks it.
func _air() -> void:
	var w: BloomWorld = game.world
	for k in 4:
		Prefs.put("finery", k)
		await _wait(0.3)
	_check("the finest picture has the smoothest edges", game.get_viewport().msaa_3d == Viewport.MSAA_4X and w.sky.environment().glow_enabled)
	Prefs.put("finery", 0)
	await _wait(0.2)
	_check("the plainest has no halos", not w.sky.environment().glow_enabled and game.get_viewport().msaa_3d == Viewport.MSAA_DISABLED)
	Prefs.put("finery", 2)
	w.pin_weather({"cloud": 0.1, "temp": 14.0})
	await _wait(0.5)
	w.pin_weather({"cloud": 1.0, "rain": 0.9, "temp": 14.0, "wet": 1.0, "slow": 1})
	await _wait(0.4)
	var first: float = w.weathered()["rain"]
	await _wait(6.0)
	var d: Dictionary = w.weathered()
	_check("rain begins with single drops (%.2f, and then %.2f)" % [first, d["rain"]], first < 0.25 and d["rain"] > first + 0.3)
	_check("out in it one gets wet, and under a roof one does not (%.2f)" % d["wet"], d["wet"] > 0.2 if d["open"] else d["wet"] < 0.9)
	w.pin_weather({"cloud": 1.0, "rain": 0.8, "temp": -6.0, "snow": 0.6, "slow": 1})
	await _wait(12.0)
	d = w.weathered()
	_check("it turns to snow, flake by flake (%.2f of water left in it)" % d["rain"], d["snow"] > 0.3 and d["rain"] < d["snow"])
	_check("and that stays on one's shoulders (%.2f)" % d["white"], d["white"] > 0.05 if d["open"] else true)
	w.pin_weather({"cloud": 0.2, "dust": 0.8, "temp": 32.0, "wind": 14.0})
	await _wait(1.0)
	_check("and the eye bears all of it (%s)" % w.sky.eye(), w.sky.eye().y > 0.5 and w.sky.eye().y < 1.7)
	w.free_weather()


## The map, and everything on it that can be pressed; and then there and back again.
func _map() -> void:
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
		_button(spot, MOUSE_BUTTON_WHEEL_UP)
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
	# (toward the middle of the world: at the edge of it there is nothing to push it to)
	var way := Vector2(1.0 if mid.x > 0.5 else -1.0, 1.0 if mid.y > 0.5 else -1.0)
	# (by a bit of the country, and not by the sign of a town)
	var grip: Vector2 = m._v.get_center() + Vector2(60, 60)
	for go in 40:
		var at := grip
		var on: Array = m._hot.filter(func(h): return h[0].has_point(at))
		if on.is_empty() or on[-1][1] == "map":
			break
		grip = m._v.get_center() + Vector2.from_angle(go * 2.4) * (40.0 + go * 4.0)
	await _drag(grip, way * Vector2(150, 90))
	if not _check("dragging pushes it along", (m.mid - mid).sign() == -way):
		_because("from %s to %s, at %.1f" % [mid, m.mid, m.zoom])
	_push("centre")
	await _wait(0.6)
	_check("and a key brings one back", at_me.call())
	_push("all")
	await _wait(1.0)
	_check("the whole world fits", m.zoom < m._least() * 1.05)
	# ---- the key
	var n := 0
	for i in 5:
		m.page = i
		await _wait(0.12)
		n += int(m._hot.any(func(h): return String(h[1]).begins_with("key:")))
	_check("the key has five pages (%d)" % n, n == 5)
	m.page = 0
	var sum: int = m._entries().reduce(func(a, e): return a + e[4], 0)
	_check("and counts what is there (%d of %d)" % [sum, m.places.size()], sum == m.places.size() and sum > 4)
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
	# ---- what there is to find besides, and of that only where androids are taken apart
	m.page = 1
	await _wait(0.5)
	_check("whatever there is to find has its line in the key", Array(BloomWorld.map_kinds()) == m.PLACES.keys())
	var yards: Array = m.finds.filter(func(f): return f["kind"] == "reclaim")
	_check("the reclamation areas of the towns one has heard of are on it, and no others (%d)" % yards.size(), yards.size() > 0 and yards.all(func(f): return m.places.any(func(p): return p["name"] in f["note"])))
	_push("key:places:reclaim")
	await _wait(0.5)
	_check("one can have only those", m.PLACES.keys().all(func(k): return m._shown("places", k) == (k == "reclaim")))
	# (from close by: seen from far off, the sign of the town lies over it)
	var yard: Dictionary = yards.back()
	m._go(Vector2(yard["at"].x, yard["at"].z))
	m.want = 24.0
	await _wait(1.2)
	_push("find%d" % m.finds.find(yard))
	_check("and choose one: %s. %s" % [m.pick.get("name", "nothing"), m.pick.get("note", "")], m.pick.get("at") == yard["at"])
	await _wait(1.3)
	_check("which stays chosen while the map is brought up to date", m.pick.get("at") == yard["at"])
	m.pick = {}
	_push("key:places:reclaim")
	m.page = 0
	_push("all")
	await _wait(1.0)
	_check("explorers are on it (%d parties)" % m._life_of("party"), m._life_of("party") > 0)
	# ---- pins and addresses
	var pins: int = w.map_pins().size()
	_push("centre")
	await _wait(0.6)
	var by: Vector2 = m._v.get_center() + Vector2(24, 170)
	_button(by, MOUSE_BUTTON_RIGHT)
	await _wait(0.3)
	_check("the right button puts a pin in", w.map_pins().size() == pins + 1)
	await _wait(1.2)
	_check("which shows on the compass", await _until(func(): return game.marks().any(func(q): return q["icon"] == "pin" and String(q["name"]).begins_with("Pin")), 4.0))
	_button(by, MOUSE_BUTTON_RIGHT)
	await _wait(0.3)
	_check("and takes it out again", w.map_pins().size() == pins)
	var told: Array = m.places.filter(func(p): return p["ken"] == 1 and not p["gone"])
	# (an empty book, whatever has been written into it before)
	for b in w.map_books():
		w.map_book(b["place"], b["at"], b["name"])
	m._choose(told[0], "place")
	await _wait(0.2)
	_push("bookmark")
	await _wait(0.2)
	var line: int = w.map_books().map(func(b): return b["place"]).find(told[0]["id"])
	_check("a place can be written into the book", line >= 0)
	m.pick = {}
	_push("book%d" % line)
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
	# (somebody led by the neck through the streets brings the watch, and with the watch after one one does not travel)
	game.shut_all()
	await _wait(0.3)
	await _calm()
	var id: int = await _find()
	w.show_friend(id)
	await _press("map")
	await _wait(0.4)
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
			# (who it is, and what they think they are doing)
			for k in 30:
				var whom: int = w.who_near(k)
				var how: Dictionary = w.inner(whom) if whom > 1 else {}
				if how.get("react", "") in ["Fight", "Arrest"]:
					_because("%s, %s, %.0f m off: %s, %s" % [how["name"], w.person(whom).get("role", "?"), _gap(whom), how["react"], how["status"]])
					for e in w.person(whom).get("memory", []).filter(func(q): return q["feel"] < -0.1 and q["sure"] > 0.3):
						_because("   because %s, %.1f days ago (%s, sure %.2f)" % [e["text"], e["days"], "saw it" if e["from"] == "" else "had it from " + e["from"], e["sure"]])
			continue
		game.hud.notes.rows.clear()
		var t0: float = await _time()
		var hours: float = m.quote["foot"]
		_push("walk")
		var ok := await _until(func(): return game.screen == null, 240.0)
		var took: float = (await _time() - t0) / 60.0
		_check("and gets there, in %.0f hours of the world's time" % hours, ok and absf(took - hours) < 1.5)
		if i == 0:
			_check("where the world is written down at once", await _until(func(): return _told(WRITTEN) and not game._keeping, 60.0) and _written_here())
		await _wait(1.2)
		var a: Vector3 = w.player_spot()
		var d: float = Vector2(a.x, a.z).distance_to(Vector2(there["at"].x, there["at"].z))
		_check("standing in it (%.0f m from the middle), on the ground, not in a wall" % d, d < there["radius"] + 30.0 and a.distance_to(w.settle(a)) < 0.8)
		var since := Time.get_ticks_msec()
		var whole := await _until(func(): return _gaps().is_empty(), 30.0)
		if not _check("with the ground there all round one, and lit (after %.0f s)" % ((Time.get_ticks_msec() - since) / 1000.0), whole):
			_because("seeing %d columns far" % w.terrain.view)
			for g: String in _gaps().slice(0, 5):
				_because(g)
		await _wait(0.6)
		# (whoever is on the other end of a chain may have tugged one off the kerb)
		var b: Vector3 = w.player_spot()
		_check("and not falling", b.distance_to(a) < 5.0 and absf(b.y - w.settle(b).y) < 0.6)
		# (a tree or an awning is no house)
		var round_: Array = [Vector3.ZERO, Vector3(1.6, 0, 0), Vector3(-1.6, 0, 0), Vector3(0, 0, 1.6), Vector3(0, 0, -1.6)].map(func(q): return a + Vector3(0, 1.7, 0) + q)
		if not _check("and out of doors", round_.any(func(q): return w.clear_to(q, Vector3.UP, 40.0) > 30.0)):
			for q: Vector3 in round_:
				var up: float = w.clear_to(q, Vector3.UP, 40.0)
				_because("at %s there is %s %.1f m up" % [q, w.block_at(q + Vector3(0, up + 0.05, 0)), up])
		if i == 0 and id > 0:
			var first := _gap(id)
			_check("and whoever walks with one comes too (%.1f m)" % first, await _until(func(): return _gap(id) < 4.5, 10.0))
	game.shut_all()
	await _wait(0.4)


## Set down in one town after the other in no time at all, as the overseer can. There the people are about, and see to their doors
## and their lamps, before the ground has come (on a journey it is the other way round).
func _arrivals() -> void:
	var w: BloomWorld = game.world
	var from: Vector3 = w.player_spot()
	var far := func(p: Dictionary) -> float: return p["at"].distance_to(from * Vector3(1, 0, 1))
	var to: Array = w.map_places().filter(func(p): return p["folk"] > 0 and not p["gone"] and far.call(p) > 700.0)
	to.sort_custom(func(a, b): return far.call(a) < far.call(b))
	for p: Dictionary in to.slice(0, 5):
		w.player_at(p["at"] + Vector3(0, w.terrain.ground_height(p["at"].x, p["at"].z) + 1.0, 0))
		await _wait(1.5)
		if not _check("set down in %s, and the ground comes whole, and lit" % p["name"], await _until(func(): return _gaps().is_empty(), 40.0)):
			for g: String in _gaps().slice(0, 5):
				_because(g)
	w.player_at(from)
	await _until(func(): return _gaps().is_empty(), 40.0)


## What is too far off to be seen is not even made: grass, cups, the furniture in the houses. It is all there as soon as somebody
## can see it, though, and that is not only whoever comes nearer.
func _afar() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	var from: Vector3 = w.quarter_near("Homes")["at"]
	var full := func(c: Vector3i) -> bool: return w.terrain.furnished(c)
	var off := func(c: Vector3i) -> float:
		var h := Vector3i((w.player_spot() / 32.0).floor())
		return Vector2(c.x - h.x, c.z - h.z).length()
	var whole := func() -> bool: return _gaps().is_empty()
	# (what lies at the edge of what one sees has no neighbours, and cannot be made anew. So the edge is to stay where it is)
	var was := [Prefs.v["smooth"], Prefs.v["view"]]
	Prefs.v["smooth"] = false
	Prefs.v["view"] = 8
	await _stand(from)
	await _until(whole, 40.0)
	await _wait(3.0)
	# (near by, and not only for having been near by a moment ago: that is not forgotten at once)
	var rooms := range(9 * 9 * 10).map(func(i): return Vector3i(floori(from.x / 32.0) + i % 9 - 4, i / 81, floori(from.z / 32.0) + i / 9 % 9 - 4)).filter(func(c): return off.call(c) <= 4.0 and full.call(c))
	if not _check("there are cups and chairs about (in %d places)" % rooms.size(), rooms.size() > 4):
		Prefs.v["smooth"] = was[0]
		Prefs.v["view"] = was[1]
		return
	# ---- somebody goes away, and comes back
	await _stand(from + Vector3(7 * 32, 0, 0))
	var far := rooms.filter(func(c): return off.call(c) > 5.6 and off.call(c) < 8.0)
	_check("from two hundred metres off nobody makes them (%d places)" % far.size(), far.size() > 0 and await _until(func(): return not far.any(full), 20.0))
	await _stand(from)
	if not _check("whoever comes back finds every one of them", await _until(func(): return rooms.all(full), 20.0)):
		_because(rooms.filter(func(c): return not full.call(c)))
	# ---- somebody takes the roofs off
	await _stand(from + Vector3(7 * 32, 0, 0))
	await _until(func(): return not far.any(full), 20.0)
	await _stand(from + Vector3(5 * 32, 0, 0))
	await _wait(2.0)
	var there := far.filter(func(c): return off.call(c) > 4.2 and off.call(c) < 5.4)
	_check("from a hundred and sixty metres they are not there yet (%d places)" % there.size(), there.size() > 0 and not there.any(full))
	await _press("admin")
	await _until(func(): return there.all(full), 20.0)
	var missing := there.filter(func(c): return not full.call(c))
	if not missing.is_empty():
		_because("seeing %d columns far; not there from %s columns off, of %s" % [w.terrain.view, missing.map(func(c): return snappedf(off.call(c), 0.1)), there.map(func(c): return snappedf(off.call(c), 0.1))])
	game.shut_all()
	if not missing.is_empty():
		# (somebody may have drunk it up in the meantime. Then it is not there for whoever stands beside it either)
		await _stand(from)
		await _wait(5.0)
		missing = missing.filter(full)
	# (a bill or an inscription is only put up on its wall when somebody comes near enough to read it)
	_check("with the roofs off they are (%d of %d)" % [there.size() - missing.size(), there.size()], missing.size() * 5 <= there.size())
	# ---- somebody looks through a glass (once all of that has been forgotten again)
	await _stand(from + Vector3(15 * 32, 0, 0))
	await _wait(2.0)
	await _stand(from + Vector3(5 * 32, 0, 0))
	await _until(whole, 40.0)
	await _wait(2.0)
	_check("and gone again with the roofs back on, for whoever comes from far away", not there.any(full))
	var l: Dictionary = w.arm_lists()
	var long: Dictionary = w.arm_roll({"class": Array(l["class"]).find("long rifle"), "maker": Array(l["maker"]).find("Union Arms"), "grade": 5, "load": 0}, 3)
	w.arm_gain(long["look"])
	if _check("a long rifle comes to hand", await _take(long["name"]) and await _until(func(): return p.hold.get("arm", false) and not p.hold.get("busy", false), 4.0)):
		# (first the other way, and then round to where the houses are: it is made for whoever looks, and not for whoever holds a glass)
		var at: Vector3 = Vector3(there[there.size() / 2]) * 32.0 + Vector3(16, 16, 16)
		p.look_at_point(w.player_spot() * 2.0 - at)
		_key("alt", true)
		var up := await _until(func(): return p._raise > 0.9 and p._trig.get("glass", 1.0) > 1.0, 4.0)
		await _wait(2.0)
		var glass: float = p._trig.get("glass", 1.0)
		_check("a glass (%.1f times) that looks the other way brings nothing of it" % glass, up and not there.any(full))
		p.look_at_point(at)
		_check("and one that looks at the houses shows what is in them", await _until(func(): return full.call(there[there.size() / 2]), 8.0))
		_key("alt", false)
		await _press("drop")
	await _press("slot1")
	Prefs.v["smooth"] = was[0]
	Prefs.v["view"] = was[1]


## Ground round one that is not to be seen though it is there, and ground whose light nobody has worked out: what arrives while
## somebody opens a door in it, or puts out a lamp, has to come as whole as the rest.
func _gaps() -> Array:
	var w: BloomWorld = game.world
	var c: Vector3 = (w.player_spot() / 32.0).floor()
	var out := []
	for i in 121:
		var o := Vector3(c.x + i % 11 - 5, 0, c.z + i / 11 - 5) * 32.0
		for q in 16:
			var at: Vector3 = o + Vector3(4.5 + q % 4 * 8, 0, 4.5 + q / 4 * 8)
			at.y = w.terrain.ground_height(at.x, at.z) - 0.5
			if w.block_at(at + Vector3.UP) == "air" and w.block_at(at) not in ["air", "water"] and not w.terrain.shows(Vector3i((at / 32.0).floor())):
				out.append("at %s there is %s, and one cannot see it" % [at, w.block_at(at)])
				break
		# (the sky does not shine at the bottom of the rock)
		if w.light_at(o + Vector3(16.5, 1.5, 16.5)).w > 0.5:
			out.append("round %s it is as light in the rock as in the open" % (o + Vector3(16, 0, 16)))
	return out


## How one is, as soon as anybody has time to say: in the middle of something the simulation says nothing at all.
func _self() -> Dictionary:
	while true:
		var d: Dictionary = game.world.me()
		if not d.is_empty():
			return d
		await get_tree().process_frame
	return {}


## What time it is, as soon as anybody will say.
func _time() -> float:
	await _until(func(): return not game.world.me().is_empty(), 5.0)
	# (asked once, for a moment later there may be nobody with time to answer)
	return game.world.me().get("t", game.hud.me["t"])


## Everything that matters, before the world is put away and after it has been opened again.
func _whole() -> Dictionary:
	var w: BloomWorld = game.world
	await _until(func(): return not w.me().is_empty(), 5.0)
	var me: Dictionary = w.me()
	var c: Dictionary = {}
	await _until(func(): c.merge(w.council(), true); return not c.is_empty(), 5.0)
	# (whoever has a language model for a mind, and what they remember: it has a folder of its own, beside the world)
	var minds := []
	await _until(func(): minds.assign(w.true_minds()); return not minds.is_empty(), 1.0)
	return {
		"whose mind is a model's": minds.map(func(m): return [m["name"], m["on"], m["memories"]]),
		"where one stands": w.player_spot().round(), "what is on the belt": me["belt"].map(func(s): return "%s %d" % [s["name"], s["n"]] if s is Dictionary else ""), "coins": snappedf(me["coins"], 0.1),
		"how many live": w.vitals().get("souls", 0), "every place": w.places().map(func(p): return [p["name"], p["kind"], p["folk"]]), "what one knows of": w.map_places().map(func(p): return [p["id"], p["ken"]]),
		"addresses": w.map_books(), "pins": w.map_pins(), "how close one looked": snappedf(w.map_zoom(0.0), 0.01), "explorers": w.treks(0.0).map(func(t): return [t["id"], t["lead"], t["leg"], t["found"]]),
		"what the council wants": c.get("wants", []).map(func(q): return q["name"]), "the yard": c.get("yard", []).map(func(q): return int(q["have"])), "building sites": c.get("sites", []).map(func(s): return [s["name"], s["why"], s["foreman"]]),
		"what was laid": range(4).map(func(i): return w.block_at(_laid + Vector3(0, i, 0))), "roads": w.map_lines()["roads"],
	}


var _laid := Vector3.ZERO


func _keep() -> void:
	var w: BloomWorld = game.world
	# leave some marks on the world
	w.show_new_place()
	w.break_ground()
	var p: Array = w.map_places()
	w.map_book(p[1]["id"], Vector2(p[1]["at"].x, p[1]["at"].z), p[1]["name"])
	w.map_pin(Vector2(w.player_spot().x + 60.0, w.player_spot().z), 1.0)
	w.map_learn(p[2]["id"], 3)
	w.map_zoom(9.25)
	w.gain("rope", 3)
	_laid = w.player_spot().floor() + Vector3(3, 4, 0)
	w.show_marks(_laid)
	for i in 30:
		if w.who_near(i) > 1 and w.true_llm(w.who_near(i), true)["ok"]:
			break
	await _wait(6.0)
	await _until(func(): return not game._keeping, 60.0)
	game.folder = Worlds.free_name("Drill")
	var name_was: String = game.folder
	w.life(false)
	await _wait(0.5)
	var was: Dictionary = await _whole()
	var wrong: String = await game.keep(true)
	_check("the world is put away" if wrong == "" else "it cannot be put away: " + wrong, wrong == "" and w.saving() != "busy")
	var old := w.get_instance_id()
	w = null
	game.resume(name_was)
	_check("and opened again", await _until(func(): return game.playing and game.world.get_instance_id() != old, 200.0))
	game.world.life(false)
	await _wait(1.0)
	var is_now: Dictionary = await _whole()
	for k: String in was:
		var same: bool = (was[k] as Vector3).distance_to(is_now[k]) < 1.6 if was[k] is Vector3 else var_to_str(was[k]) == var_to_str(is_now[k])
		# (whoever lay bleeding when the world was put away may not have lived to see it opened)
		if k == "how many live":
			same = absi(was[k] - is_now[k]) <= 2
		elif k == "every place":
			var off := 0
			for i in was[k].size():
				off += absi(was[k][i][2] - is_now[k][i][2]) if i < is_now[k].size() and was[k][i][0] == is_now[k][i][0] and was[k][i][1] == is_now[k][i][1] else 100
			same = off <= 2 and was[k].size() == is_now[k].size()
		elif k == "whose mind is a model's":
			# (something may have come into their heads before it was held still. Nothing that was in there may be gone)
			same = was[k].size() == is_now[k].size() and range(was[k].size()).all(func(i): return was[k][i].slice(0, 2) == is_now[k][i].slice(0, 2) and is_now[k][i][2] - was[k][i][2] in [0, 1, 2, 3])
		elif k == "explorers":
			# (it has gone on for a moment before it was held still again: somebody has got up from their fire, or come home)
			var gone: Array = was[k].filter(func(t): return t not in is_now[k])
			var come: Array = is_now[k].filter(func(t): return t not in was[k])
			same = gone.size() + come.size() <= 6
			if gone.size() + come.size() > 0:
				print("         (of %d parties: was " % was[k].size(), gone, ", is ", come, ")")
		if not _check("as it was: %s" % k, same):
			print("        was ", var_to_str(was[k]).left(400), "\n        is  ", var_to_str(is_now[k]).left(400))
	# `again=4`: put away and opened so many times more, to see whether each of them leaves something behind
	for go in int(game.args.get("again", "0")):
		print("        %d MB, and of worlds that are gone: %s" % [_room(), game.world.leftovers()])
		var one: int = game.world.get_instance_id()
		await game.keep(true)
		game.resume(name_was)
		await _until(func(): return game.playing and game.world.get_instance_id() != one, 200.0)
		await _wait(8.0)
	if game.args.has("again"):
		print("        %d MB, and of worlds that are gone: %s" % [_room(), game.world.leftovers()])
	game.world.life(true)
	game.folder = _shelf
	Worlds.remove(name_was)


## How much memory all of it takes, in megabytes; where the system says so.
func _room() -> int:
	var out := []
	OS.execute("ps", ["-o", "rss=", "-p", str(OS.get_process_id())], out)
	return int(String(out[0]).strip_edges()) / 1024 if out.size() > 0 else 0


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


## Press whatever is called that on the open window.
func _push(k: String) -> void:
	for h in game.screen._hot:
		if h[1] == k and h[2].is_valid():
			h[2].call()
			return


## The mouse itself: one press of a button somewhere on the open window.
func _button(at: Vector2, b: MouseButton, down := true, up := true) -> void:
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
	_button(at, MOUSE_BUTTON_LEFT, true, false)
	for i in 8:
		var e := InputEventMouseMotion.new()
		e.position = at + by * (i + 1) / 8.0
		e.relative = by / 8.0
		m._gui_input(e)
		m.pointer = e.position
		await get_tree().process_frame
		await get_tree().process_frame
	_button(at + by, MOUSE_BUTTON_LEFT, false, true)
	m.pointer = Vector2.INF


func _type(k: Key) -> void:
	for v in [true, false]:
		var e := InputEventKey.new()
		e.physical_keycode = k
		e.keycode = k
		e.pressed = v
		Input.parse_input_event(e)


## Cast about a little until the crosshair is on something of that name.
func _sight(n: String) -> bool:
	return await _seek(func(): return _at() == n)


## Look round, in wider and wider circles, until it is as it should be.
func _seek(right: Callable) -> bool:
	var p := Vector2(game.player.pitch, game.player.yaw)
	for go in 40:
		var r := 0.03 * sqrt(go)
		game.player.pitch = p.x + 0.04 * minf(go, 6.0) * 0.3 + r * sin(go * 2.4)
		game.player.yaw = p.y + r * cos(go * 2.4)
		await _wait(0.1)
		if right.call():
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


## Anywhere in the bag: the belt may be full.
func _has(n: String) -> bool:
	var v = game.world.slots(null)
	return v is Array and v.any(func(s): return s is Dictionary and s["name"] == n)


## Look at open ground a step or two ahead, whichever way there is some.
func _open_ground() -> bool:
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


## Out of the bag, and onto the ground one looks at; somewhere else, if somebody is walking through just there.
func _set_down(what: String) -> bool:
	for go in 4:
		if await _open_ground():
			await _take(what)
			await _press("alt")
			if await _sight(what):
				return true
		game.player.yaw += 0.9
	return false


func _check(what: String, ok: bool) -> bool:
	print("%s %s" % ["ok     " if ok else "FAILED ", what])
	bad += 0 if ok else 1
	return ok


func _because(what: Variant) -> void:
	print("        ", what)


func _wait(secs: float) -> void:
	await get_tree().create_timer(secs, true, false, true).timeout


func _until(f: Callable, secs: float) -> bool:
	# (whoever has been asked for more patience has it with every single thing: on a busy machine a frame may take half a second)
	secs *= maxf(_late / 150.0, 1.0)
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
		if go == 14 or go == 27:
			# (one may have come to a place that was founded an hour ago, and nobody lives there yet; or it is the middle of the night)
			var q: Dictionary = game.world.quarter_near("Homes" if go == 14 else "Market")
			if not q.is_empty():
				game.world.set_time(11.0, 0.8)
				await _stand(q["at"])
		for k in 40:
			var id: int = game.world.who_near(k)
			if id < 2:
				break
			var p: Dictionary = game.world.person(id)
			if p.get("adult", false) == grown and p.get("alive", false) and not String(p.get("status", "")).begins_with("sleep") and not p["collared"] and not p.get("riding", false) and not p["role"] in WATCH and "Talk" in game.world.verbs_for(id) and game.world.head_of(id) != Vector3.ZERO:
				return id
		await _wait(0.5)
	return 0


## The watch stands still and sees nothing: what comes to whoever is caught is another story, and a
## long one.
func _look_away() -> void:
	for q: Dictionary in game.world.people():
		if q["role"] in WATCH and not game.world.is_posed(q["id"]):
			game.world.pose(q["id"], "standing", "None")


## Away from whoever is after one: a few streets on, until nobody near by is.
func _calm() -> void:
	var w: BloomWorld = game.world
	for go in 8:
		var me: Vector3 = w.player_spot()
		var v: Array = w.people().filter(func(q): return w.inner(q["id"]).get("react", "") in ["Arrest", "Fight"] and w.feet_of(q["id"]).distance_to(me) < 80.0)
		if v.is_empty():
			return
		w.player_at(w.settle(me + Vector3(sin(go * 2.1), 0, cos(go * 2.1)) * 120.0))
		await _until(w.player_ready, 10.0)
		w.player_at(w.settle(w.player_spot()))
		await _wait(1.0)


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
		if not _sees(id) and go < 5 and game.world.head_of(id) != Vector3.ZERO:
			# somebody else has stepped in between, and is not meant
			continue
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


## Somewhere nobody walks through between one's hands and what they are at.
func _alone() -> void:
	var w: BloomWorld = game.world
	var from: Vector3 = w.player_spot()
	for go in 40:
		var id: int = w.who_near(0)
		if id < 2 or _gap(id) > 18.0:
			break
		var far := 16.0 + go * 3.0
		w.player_at(w.settle(from + Vector3(sin(go * 2.4) * far, 0.5, cos(go * 2.4) * far)))
		await _wait(0.4)
	await _outside()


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
