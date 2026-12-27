extends Node
## Every control that matters, pressed in order by somebody who knows what they are doing,
## and a look at whether it did what it should. (`soak.gd` is the other one: no idea at all.)
##   godot --headless --path godot -- play drill seed=5 culture=0
## Only a part of it: `drill=map`, or several with commas (iron jar words things wreck gardener glass wheels map keep air papers town lost). With `far`
## the map is tried for every capital there is, which takes a few minutes.
## From the front door, with a language model that tells the past (`tools/stand_in.py` will do), in any of its moods:
##   godot --headless --path godot -- title drill mind=http://127.0.0.1:5080/v1 [mood=refuse] [hush]
## Ends with "drilled: 0 failed", or says what did.

var game: Node
var bad := 0


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	Prefs.quiet = true
	if game.args.has("title"):
		await _door()
		print("drilled: %d failed" % bad)
		get_tree().quit(1 if bad > 0 else 0)
		return
	if not await _until(func(): return game.playing, 150.0):
		_check("the world opens", false)
	else:
		await _wait(3.0)
		var part := Array(String(game.args.get("drill", "")).split(",", false))
		# (the map goes last: when it is done one is somewhere else, with nobody in it)
		var all := {"iron": _iron, "jar": _jar, "words": _words, "things": _things, "wreck": _wreck, "gardener": _gardener, "glass": _glass, "wheels": _wheels, "papers": _papers, "town": _town, "lost": _lost, "air": _air, "keep": _keep, "map": _chart}
		for k: String in all:
			if k in part or not part.any(func(q): return all.has(q)):
				await all[k].call()
				# (whatever has been left open is not the next one's business)
				game.shut_all()
	print("drilled: %d failed" % bad)
	get_tree().quit(1 if bad > 0 else 0)


# ------------------------------------------------------------- what is checked

## Weather: it comes by degrees, leaves something on whoever is out in it, and no setting of the picture breaks it.
func _air() -> void:
	var w: BloomWorld = game.world
	for k in 4:
		Prefs.put("finery", k)
		await _wait(0.3)
	_check("the finest picture has light standing in the air", w.sky.environment().volumetric_fog_enabled)
	Prefs.put("finery", 0)
	await _wait(0.2)
	_check("the plainest has no halos either", not w.sky.environment().volumetric_fog_enabled and not w.sky.environment().glow_enabled)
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
	print("        ", t.signal_)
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
		print("        ", game.world.trouble() if game.world else "")
		return
	await _wait(1.0)
	var n: int = game.world.woven()
	print("         %d entries of the past were let in, %.0f s in all" % [n, (Time.get_ticks_msec() - begun) / 1000.0])
	print("        ", game.world.trouble())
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


## Books, boards, walls and letters: they open, there is something on them, and it is still there the next time.
func _papers() -> void:
	var w: BloomWorld = game.world
	# (what it says when the hand that writes it has stopped)
	var words := func() -> String: return game.screen.text if game.screen and game.screen.get("page") == "book" and game.screen.due.is_empty() else ""
	var here: Vector3 = w.player_spot()
	# ---- a book, in the hand
	await _hold_up("book")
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
	print("         ", words.call().replace("\n", " / ").left(170))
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
	print("         ", sorts)
	_check("each of it says something", all.all(func(p): return String(p["text"]).length() > 3 or p["name"] == "travelling trunk"))
	var read := 0
	for sort in sorts:
		for p in all.filter(func(q): return q["name"] == sort).slice(0, 3):
			if sort == "travelling trunk":
				continue
			# stand in front of it, and look at it
			var out := Vector3(-sin(p["yaw"]), 0, -cos(p["yaw"]))
			w.player_at(p["at"] + out * 1.3 - Vector3(0, 1.3, 0))
			await _wait(0.4)
			game.player.look_at_point(p["at"] + Vector3(0, 0.18, 0))
			await _wait(0.3)
			if _at() != sort and not await _sight(sort):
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
					print("         %s, %s, %.0f m off: %s, %s" % [how["name"], w.person(whom).get("role", "?"), _gap(whom), how["react"], how["status"]])
					for e in w.person(whom).get("memory", []).filter(func(q): return q["feel"] < -0.1 and q["sure"] > 0.3):
						print("            because %s, %.1f days ago (%s, sure %.2f)" % [e["text"], e["days"], "saw it" if e["from"] == "" else "had it from " + e["from"], e["sure"]])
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
		# (a tree or an awning is no house)
		var round_: Array = [Vector3.ZERO, Vector3(1.6, 0, 0), Vector3(-1.6, 0, 0), Vector3(0, 0, 1.6), Vector3(0, 0, -1.6)].map(func(o): return a + Vector3(0, 1.7, 0) + o)
		if not _check("and out of doors", round_.any(func(o): return w.clear_to(o, Vector3.UP, 40.0) > 30.0)):
			for o: Vector3 in round_:
				var up: float = w.clear_to(o, Vector3.UP, 40.0)
				print("         at ", o, " there is ", w.block_at(o + Vector3(0, up + 0.05, 0)), " %.1f m up" % up)
		if i == 0 and id > 0:
			_check("and whoever walks with one comes too (%.1f m)" % _gap(id), _gap(id) < 4.5)
	game.shut_all()
	await _wait(0.4)


## What time it is, as soon as anybody will say.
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
	var me: Dictionary = w.me()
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
	_check("at eleven it is open, or its board says why not", (p["board"] > 0.5 and not p["bolted"]) if p["open"] and p["manned"] else p["board"] < 0.5)
	# the clock is moved on, and nobody has stood at the counter all that time waiting to be looked at
	w.set_time(2.5, 0.8)
	await _until(func(): return w.premises(shop["town"], shop["lot"])["bolted"], 8.0)
	p = w.premises(shop["town"], shop["lot"])
	_check("at half past two in the night it is locked", p["bolted"] and p["barred"])
	_check("the board is turned and the lamps are out (%d of %d burn)" % [p["lit"], p["lamps"]], p["board"] < 0.5 and await _until(func(): return w.premises(shop["town"], shop["lot"])["lit"] == 0, 8.0))
	game.player.look_at_point(p["door"] + Vector3(0, 1.1, 0))
	await _wait(0.4)
	_check("and the door says so itself: %s" % game.player.aimed.get("sub", "nothing"), String(game.player.aimed.get("sub", "")).begins_with("locked") or game.player.aimed.get("kind", "") != "block")
	# ---- eleven at night, in the one street and in the other
	w.set_time(22.9, 0.8)
	await _stand(night["at"])
	await _wait(5.0)
	var out: Dictionary = w.out_and_about(48.0)
	var loud := 0
	for k in out:
		loud += out[k]
	await _stand(homes["at"])
	await _wait(5.0)
	var still: Dictionary = w.out_and_about(48.0)
	var calm := 0
	for k in still:
		calm += still[k]
	_check("at eleven there are people out for the evening in %s (%d: %s) and hardly any in %s (%d: %s)" % [night["name"], loud, out, homes["name"], calm, still], loud > calm)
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
	await _until(func(): return not w.me().is_empty() and w.me()["dress"]["shame"] > 0.3, 8.0)
	me = w.me()
	_check("without one's %s one stands there in %s, and feels it (%.2f, %d looking)" % [", ".join(had.keys()), me["dress"]["in"], me["dress"]["shame"], me["dress"]["eyes"]], me["dress"]["shame"] > 0.25)
	var bag: Array = w.person(1)["bag"]
	for i in bag.size():
		if bag[i] is Dictionary and had.has(bag[i]["name"]):
			w.wear(1, "", i)
	await _wait(2.5)
	_check("and dressed again it passes (%.2f)" % w.me()["dress"]["shame"], w.me()["dress"]["shame"] < 0.25)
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
	w.god(false)
	await _stand(from)


## Stand somewhere, once the ground is there to stand on.
func _stand(at: Vector3) -> void:
	game.world.player_at(at + Vector3(0, 2, 0))
	var t := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t < 20000 and (Time.get_ticks_msec() - t < 1500 or game.world.frame(0.0, game.player.cam.global_position) > 0):
		await get_tree().process_frame
	game.world.player_at(game.world.settle(at))
	await _wait(2.0)


func _time() -> float:
	await _until(func(): return not game.world.me().is_empty(), 5.0)
	return game.hud.me["t"] if game.world.me().is_empty() else game.world.me()["t"]


## Everything that matters, before the world is put away and after it has been opened again.
func _tally() -> Dictionary:
	var w: BloomWorld = game.world
	await _until(func(): return not w.me().is_empty(), 5.0)
	var me: Dictionary = w.me()
	var c: Dictionary = {}
	await _until(func(): c.merge(w.council(), true); return not c.is_empty(), 5.0)
	return {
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
	await _wait(6.0)
	game.folder = Worlds.free_name("Drill")
	var name_was: String = game.folder
	w.life(false)
	await _wait(0.5)
	var was: Dictionary = await _tally()
	var wrong: String = await game.keep(true)
	_check("the world is put away" if wrong == "" else "it cannot be put away: " + wrong, wrong == "" and w.saving() != "busy")
	var old := w.get_instance_id()
	w = null
	game.resume(name_was)
	_check("and opened again", await _until(func(): return game.playing and game.world.get_instance_id() != old, 200.0))
	game.world.life(false)
	await _wait(1.0)
	var is_now: Dictionary = await _tally()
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
		elif k == "explorers":
			# (it has gone on for a moment before it was held still again: somebody has got up from their fire, or come home)
			var gone: Array = was[k].filter(func(t): return t not in is_now[k])
			var come: Array = is_now[k].filter(func(t): return t not in was[k])
			same = gone.size() + come.size() <= 6
			if gone.size() + come.size() > 0:
				print("         (of %d parties: was " % was[k].size(), gone, ", is ", come, ")")
		if not _check("as it was: %s" % k, same):
			print("        was ", var_to_str(was[k]).left(400), "\n        is  ", var_to_str(is_now[k]).left(400))
	game.world.life(true)
	game.folder = ""
	Worlds.remove(name_was)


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
	# (from where one happens to stand the basket may come first, and getting on second: then it is the other key)
	var first: PackedStringArray = p.aimed.get("verbs", PackedStringArray())
	await _press("other" if first.size() > 1 and first[0] != "Get on" and first[1] == "Get on" else "use")
	if not _check("E gets on", await _until(func(): return p.move.get("riding", false), 2.0)):
		print("        it offers ", p.aimed.get("verbs", []), " and says ", game.hud.toasts)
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
			print("        at ", here, ", settled at ", w.settle(here), ", and it at ", w.wheels_near(here, kind).get("at", "nowhere"))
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
	_check("held, the left button hauls them in (%.1f m)" % _gap(id), _gap(id) < 2.4)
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
	if not _check("J draws them into the jar", await _until(func(): return w.canister().size() == 1, 2.0)):
		print("         because: somebody %d, %.1f m off, looking at %s, screen %s, at %s, %s" % [id, _gap(id), game.player.aimed.get("name", "nothing"), game.screen, w.player_spot(), w.whereabouts() if w.has_method("whereabouts") else ""])
	_check("and they are not in the street any more", w.who_near(0) != id)
	await _wait(1.5)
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
	game.player.yaw += PI
	if await _ground():
		await _hold_up("armchair")
		await _press("alt")
		if _check("an armchair goes where one looks", await _sight("armchair")):
			await _press("use")
			_check("and one sits down in it", await _until(func(): return w.is_seated(), 1.5))
			await _press("forward", 0.4)
			_check("and gets up again", await _until(func(): return not w.is_seated(), 2.0))


## Everything gives to bare hands in the end; a panel comes off its wall as a panel and goes back as one; and no black box is drawn
## round a thing, or through one.
func _wreck() -> void:
	var w: BloomWorld = game.world
	var p = game.player
	for n: String in ["washing line", "wardrobe", "armchair"]:
		if not _check("there is ground to stand a %s on" % n, await _ground()):
			return
		await _hold_up(n)
		await _press("alt")
		if not _check("a %s stands there" % n, await _sight(n)):
			continue
		await _bare()
		_check("it has its corners marked, and no black box", p.aimed.has("box") and not p._outline.visible)
		await _press("attack")
		if not _check("one blow does not bring it down", await _sight(n)):
			continue
		_check("but whoever keeps at it has it in pieces", await _break(n, 14.0))
		p.yaw += 0.7
	# ---- a wall, and a panel on it
	if not _check("there is ground to build on", await _ground()):
		return
	var at: Vector3i = p.aimed["cell"]
	await _hold_up("stone bricks")
	w.set_form(0)
	await _press("alt")
	if not _check("a block stands there", await _until(func(): return p.aimed.get("name", "") == "stone bricks", 1.0) or await _sight("stone bricks")):
		return
	_check("a block has its edges drawn", p._outline.visible and p._outline.mesh != null)
	# (at its side: where one looks from is a step or two away)
	p.pitch = -0.5
	await _wait(0.2)
	for go in 12:
		if p.aimed.get("name", "") == "stone bricks" and not p.aimed.get("top", true):
			break
		p.pitch -= 0.06
		await _wait(0.1)
	var wall: Vector3i = p.aimed.get("cell", at)
	await _hold_up("oak panelling")
	w.set_form(9)
	await _press("alt")
	w.set_form(0)
	if not _check("a panel goes on the side of it", await _sight("oak panelling")):
		return
	var b: AABB = p.aimed["box"]
	_check("it is as thin as it looks (%.2f m), with its corners marked and no black box" % b.get_shortest_axis_size(), b.get_shortest_axis_size() < 0.2 and not p._outline.visible)
	var was: Array = [p.aimed["cell"], b]
	await _bare()
	_check("bare hands have it off again", await _break("oak panelling", 6.0))
	await _until(func(): return _has("oak panelling sheet"), 1.5)
	if not _has("oak panelling sheet"):
		# (it has fallen at the foot of the wall)
		await _press("forward", 0.5)
		await _until(func(): return _has("oak panelling sheet"), 2.0)
		await _press("back", 0.4)
	if _check("and it is still a panel, in the bag", _has("oak panelling sheet")):
		await _hold_up("oak panelling sheet")
		p.pitch = -0.5
		for go in 14:
			if p.aimed.get("cell", at) == wall and not p.aimed.get("top", true):
				break
			p.pitch -= 0.06
			await _wait(0.1)
		await _press("alt")
		_check("which goes back just as it was", await _sight("oak panelling") and p.aimed["box"].is_equal_approx(was[1]))


## Nothing in the hand.
func _bare() -> void:
	var b: Array = game.world.me().get("belt", [])
	for i in b.size():
		if not (b[i] is Dictionary):
			await _press("slot%d" % (i + 1))
			return


## Keep the button down until it is no longer there.
func _break(n: String, secs: float) -> bool:
	_key("attack", true)
	var seen := [0.0]
	var gone: bool = await _until(func(): seen[0] = maxf(seen[0], game.hud.dig); return seen[0] > 0.05 and _at() != n, secs)
	_key("attack", false)
	await _wait(0.2)
	return gone and _at() != n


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
	var w: BloomWorld = game.world
	w.gain(n, 1)
	await _until(func(): return _has(n), 1.0)
	var b: Array = w.me().get("belt", [])
	for i in b.size():
		if b[i] is Dictionary and b[i]["name"] == n:
			await _press("slot%d" % (i + 1))
			break
	await _wait(0.2)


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
			if p.get("adult", false) == grown and p.get("alive", false) and not String(p.get("status", "")).begins_with("sleep") and not p["collared"] and not p.get("riding", false) and "Talk" in game.world.verbs_for(id) and game.world.head_of(id) != Vector3.ZERO:
				return id
		await _wait(0.5)
	return 0


## In front of them, and looking at them.
func _up_to(id: int) -> void:
	for go in 24:
		var h: Vector3 = game.world.head_of(id)
		if h != Vector3.ZERO:
			if go % 4 == 0 and _gap(id) > 2.0 and go < 4:
				game.world.player_at(game.world.beside(id, 1.3))
				await get_tree().process_frame
			elif go >= 4 and go % 3 == 1:
				# there is a lamp post in the way: from another side
				var a := go * 1.3
				game.world.player_at(game.world.settle(h - Vector3(0, 1.5, 0) + Vector3(cos(a), 0, sin(a)) * 1.25))
				await get_tree().process_frame
			game.player.look_at_point(game.world.head_of(id) - Vector3(0, 0.25, 0))
		await _wait(0.12)
		if game.player.aimed.get("kind", "") == "person" and int(game.player.aimed.get("id", 0)) == id and game.player.aimed.get("dist", 9.0) < 3.0:
			return
