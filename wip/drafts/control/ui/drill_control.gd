extends RefCounted
## The part of the self-test (`drill.gd`) about the master desk of a great works, over the middle of its hall. Whoever stands there has hold of all of it; so every station of the house is picked out here, one after the other, and something is
## done with each, and after every step the world is asked whether it has really happened. A line for each.
##   `drill=control_door`    up to the cabin, before the desk; what one sees there has a name, the key for it opens the page, and it is put away again
##   `drill=control_all`     every station: picked out, looked at out of whoever runs it, held and let go if it is at work, set going if it can be; every row, road, wheel, ring and main, the brake, the beat, the dark, and everything at once
##   `drill=control_people`  somebody is picked out by their point, sent elsewhere, and gets there; and somebody is let go, and stands in the street
##   `drill=control_eye`     however the page is shut, the eye comes home
##   `drill=control_cost`    what an open page costs; and that nothing that it asks for by itself waits for the world
## With `BLOOM_GREAT=1` in the environment it is the house itself (`lot_near`); without it any works of a town is made to go on as a great one, and then only the last four of them can be done.
##   BLOOM_GREAT=1 bin/room timeout 1500 godot --headless --path godot -- play open=works5 drill=control_all seed=5 culture=2 patience=400

var d: Node  # `drill.gd`
var game: Node
var w: BloomWorld
var lot := Vector2i.ZERO
var real := false  # is it a house with walls?


func _init(drill: Node) -> void:
	d = drill
	game = drill.game


func parts() -> Array[Callable]:
	return [_control_door, _control_all, _control_people, _control_eye, _control_cost]


## A great works, whichever way there is to one; and by day.
func _come() -> bool:
	w = game.world
	if lot != Vector2i.ZERO:
		return true
	var house := {}
	var people := int(game.args.get("of", game.args.get("culture", "-1")))
	for n in ["great reclamation works", "great reclamation yard", "recycling centre", "reclamation yard"]:
		if house.is_empty():
			house = w.lot_near(n, people)
			real = not house.is_empty() and n.begins_with("great")
	if not d._check("there is a scrap works: %s, %s" % [house.get("name", "none"), house.get("place", "nowhere")], not house.is_empty()):
		return false
	w.god(true)
	w.creative(not real)
	w.player_at(house["entry"] + Vector3(0, 0.6, 0))
	await d._until(w.player_ready, 60.0)
	lot = Vector2i(house["town"], house["lot"])
	if not real:
		w.works_becomes(lot, 3 if people == 3 else 2)
	return d._check("and it has a master desk", await d._until(func(): return not w.works_drawing(lot).is_empty() and not w.works_board(lot, 0).is_empty(), 90.0))


func _page() -> Screen:
	game.shut_all()
	game.open("works_control", {"lot": lot})
	await d._until(func(): return game.screen != null and String(game.screen.name) == "works_control" and game.screen.age > 0.3, 5.0)
	return game.screen


## How it stands, asked until the world has a moment for it.
func _board() -> Dictionary:
	for go in 400:
		var b: Dictionary = w.works_board(lot, 1 << 30)
		if not b.is_empty():
			return b
		OS.delay_msec(1)
	return {}


func _is_home() -> bool:
	var p: Player = game.player
	return not p.hovering and p.cam.global_position.distance_to(w.player_spot()) < 3.2


# ------------------------------------------------------------- up there

func _control_door() -> void:
	if not await _come() or not real:
		d._because("there is no such house to walk about in: BLOOM_GREAT=1 makes one")
		return
	var k: Dictionary = w.works_desk(lot, "control")
	var room: Vector3 = k["eye"]
	w.player_at(k["stand"] + Vector3(0, 0.1, 0))
	await d._until(w.player_ready, 60.0)
	var seen := false
	for go in 40:
		game.player.look_at_point(room + Vector3(0, 0.1 * (go % 5) - 0.2, 0))
		await d._wait(0.1)
		var a: Dictionary = game.player.aimed
		if String(a.get("name", "")) == "the master desk":
			seen = true
			break
	d._check("before the desk one reads what it is, and what one would do: %s, %s; %s" % [game.player.aimed.get("name", "nothing"), game.player.aimed.get("sub", ""), game.player.aimed.get("verbs", [])], seen)
	await d._press("use")
	d._check("%s opens it" % Prefs.hint("use"), await d._until(func(): return game.screen != null and String(game.screen.name) == "works_control", 4.0))
	await d._wait(0.5)
	await d._press("menu")
	d._check("and it is put away again, and gives the mouse back", await d._until(func(): return game.screen == null and _is_home(), 4.0))


# ------------------------------------------------------------- every station, and something with each

func _control_all() -> void:
	if not await _come():
		return
	var s: Screen = await _page()
	var boxes: Array = s.plan["boxes"]
	var did := {"looked at": 0, "held": 0, "set going": 0, "why not": 0}
	var silent := []
	var blind := []
	var n := 0
	for i in boxes.size():
		if not boxes[i]["works"]:
			continue
		n += 1
		var id: String = boxes[i]["id"]
		s._picks(i)
		if s.st != i or s.desk.is_empty() and id != "control":
			silent.append("%s cannot be picked out" % id)
			continue
		# ---- somebody's eyes
		var l: Dictionary = w.works_lens(lot, id)
		if l.is_empty() or l["at"] == Vector3.ZERO or (l["at"] as Vector3).distance_to(l["to"]) < 0.2:
			blind.append(id)
		else:
			did["looked at"] += 1
		# ---- and a hand on it
		var state: String = w.works_desk(lot, id).get("state", "")
		if state == "work":
			var no: String = w.works_halt(lot, id, true)
			if no == "":
				var is_: String = w.works_desk(lot, id)["state"]
				if is_ != "held":
					silent.append("%s was held and is %s" % [id, is_])
				no = w.works_halt(lot, id, false)
				if no != "":
					silent.append("%s cannot be let go: %s" % [id, no])
				did["held"] += 1
			elif not no.ends_with("."):
				silent.append("%s says %s" % [id, no])
			else:
				did["why not"] += 1
		else:
			var word := ""
			var went := false
			for q: Dictionary in s.desk.get("levers", []):
				if q["why"] == "":
					word = w.works_pull(lot, id, q["id"], 0.5)
					went = word == ""
					break
				word = q["why"]
			if went:
				did["set going"] += 1
			elif word != "" or id == "control":
				did["why not"] += 1
			else:
				silent.append("%s does nothing and says nothing (%s)" % [id, state])
		if n % 20 == 0:
			await game.get_tree().process_frame
	d._check("all %d stations can be reached from there: %s" % [n, ", ".join(did.keys().map(func(k): return "%d %s" % [did[k], k]))], silent.is_empty() and n > 120)
	for t in silent.slice(0, 12):
		d._because(t)
	d._check("and there are eyes to each of them%s" % ("" if blind.is_empty() else ", but for " + ", ".join(blind)), blind.is_empty())
	# ---- whatever goes all at once
	var bad := []
	for what: String in s._all_at_once():
		for on in [true, false]:
			var no: String = w.works_gang(lot, what, on)
			if no != "":
				bad.append("%s: %s" % [what, no])
			s.b = _board()
			if s._is_held(what) != on:
				bad.append("%s is %s" % [what, "not held" if on else "held still"])
	d._check("every row, road, wheel and ring, and the brake, is held and goes on (%d of them)" % s._all_at_once().size(), bad.is_empty())
	for t in bad.slice(0, 8):
		d._because(t)
	# ---- the mains
	bad = []
	for i in 8:
		for off in [true, false]:
			var no: String = w.works_current(lot, i, off)
			var on: bool = int(_board()["power"]) >> i & 1 == 1
			if i == 2:
				if no == "" or not on:
					bad.append("what falls has been switched off")
			elif no != "" or on == off:
				bad.append("%s: %s" % [s.plan["mains"][i], no])
	d._check("seven mains are thrown and put back, and there is none for what falls", bad.is_empty())
	for t in bad:
		d._because(t)
	# ---- the beat, the dark, and everything
	bad = []
	for v: float in [0.0, 1.0, 0.53]:
		var no: String = w.works_beat(lot, v)
		var b := _board()
		if no != "" or absf(float(b["wheel"]) - v) > 0.02:
			bad.append("%.2f: %s, %d" % [v, no, b["beat"]])
	d._check("the wheel of the beat goes to both ends and back: %d thousandths" % int(_board()["beat"]), bad.is_empty())
	for t in bad:
		d._because(t)
	d._check("it goes dark, and there is light", w.works_dark(lot, true) == "" and _board()["dark"] and w.works_dark(lot, false) == "" and not _board()["dark"])
	var stop: String = w.works_all(lot, true)
	if stop != "":
		stop = w.works_all(lot, true)
	var b := _board()
	d._check("everything stands, but for the current in the hooks: %s" % stop, stop == "" and b["brake"] and int(b["power"]) == (1 << 7 | 1 << 2))
	d._check("and goes on", w.works_all(lot, false) == "" and not _board()["brake"] and int(_board()["power"]) == 255)
	d._check("all of that has been typed (%d lines)" % int(_board()["typed"]), int(_board()["typed"]) > 40)
	d._check("and can be torn off", w.works_tear(lot) == "" and Array(w.slots("me")).any(func(q): return q is Dictionary and String(q.get("text", "")).contains("Master desk")))
	game.shut_all()


# ------------------------------------------------------------- everybody

func _control_people() -> void:
	if not await _come():
		return
	var s: Screen = await _page()
	var all := []
	for go in 100:
		all = w.works_everybody(lot)
		if not all.is_empty():
			break
		await d._wait(0.05)
	d._check("there are %d who are somebody in it, %d of them awake" % [all.size(), all.filter(func(q): return q["on"]).size()], all.size() > 20)
	# ---- sent elsewhere
	var sent := 0
	var why := {}
	for q: Dictionary in all:
		var p: Dictionary = w.works_point(lot, int(q["tok"]))
		if p.is_empty():
			continue
		for g: Dictionary in p["goals"]:
			if g["why"] != "":
				why[g["why"]] = int(why.get(g["why"], 0)) + 1
				continue
			if sent < 6 and w.works_board(lot, 0).get("typed", 1) != null:
				var a: Dictionary = w.works_send(lot, int(q["tok"]), g["id"])
				if a["word"] == "":
					sent += 1
					d._because("%s: %s" % [q["name"], a["said"]])
				break
	d._check("%d of them are sent elsewhere; the others hang where nobody gets a new destination: %s" % [sent, "; ".join(why.keys().slice(0, 4))], sent > 0)
	# ---- and somebody goes home
	var free := 0
	for q: Dictionary in all:
		var a: Dictionary = w.works_free(lot, int(q["tok"]))
		if a["word"] == "":
			free = int(w.works_point(lot, int(q["tok"])).get("id", 0))
			d._check("somebody is let go: %s" % a["said"], String(a["said"]).length() > 20)
			break
	if free > 0 and int(game.args.get("secs", "0")) > 0:
		w.live(true, 20.0)
		var there: bool = await d._until(func(): return not w.works_everybody(lot).is_empty() and not w.works_everybody(lot).any(func(q): return int(w.works_point(lot, int(q["tok"])).get("id", 0)) == free), float(game.args["secs"]))
		w.live(true, 1.0)
		d._check("and is out of the house", there)
	game.shut_all()


# ------------------------------------------------------------- the eye

func _control_eye() -> void:
	if not await _come():
		return
	var ways := {
		"the key for that": func(): await d._press("menu"); await d._press("menu"); await d._press("menu"),
		"the cross in its corner": func():
			while game.screen != null:
				game.screen.close()
				await d._wait(0.5),
		"everything at once": func(): game.shut_all(),
		"another page over it, and that shut": func():
			game.open("bag")
			await d._wait(0.4)
			game.shut_all(),
		"in the middle of a blink": func():
			game.screen._leaf_by(1)
			game.shut_all(),
		"its own desk over it": func():
			game.screen._its_desk()
			await d._wait(0.8)
			game.shut_all(),
	}
	for how: String in ways:
		var s: Screen = await _page()
		s._picks(s._place_of("drain.a"))
		s._through()
		var went: bool = await d._until(func(): return game.player.hovering and s.away, 3.0)
		var far: float = game.player.cam.global_position.distance_to(w.player_spot())
		await ways[how].call()
		var home: bool = await d._until(func(): return game.screen == null and _is_home(), 4.0)
		d._check("the eye goes out (%.0f m) and comes home by %s" % [far, how], went and home)
		game.shut_all()
	d._check("and there is no eye left lying about", game.layer.get_children().filter(func(c): return c.get_script() != null and String(c.get_script().resource_path).ends_with("works_eye.gd") and not c.is_queued_for_deletion()).is_empty())


# ------------------------------------------------------------- what it costs

func _control_cost() -> void:
	if not await _come():
		return
	var took := func(secs: float) -> float:
		var n := 0
		var t := Time.get_ticks_usec()
		while Time.get_ticks_usec() - t < secs * 1e6:
			await game.get_tree().process_frame
			n += 1
		return (Time.get_ticks_usec() - t) / 1000.0 / n
	game.shut_all()
	await d._wait(1.0)
	var without: float = await took.call(4.0)
	var s: Screen = await _page()
	s.tab = 0
	var with_: float = await took.call(4.0)
	d._check("a picture takes %.2f ms without the page and %.2f ms with it" % [without, with_], with_ < without + 6.0)
	# ---- what is asked for by itself: how long, and how often nobody had time for it
	var worst := 0
	var sum := 0
	var none := 0
	for i in 300:
		var t := Time.get_ticks_usec()
		var b: Dictionary = w.works_board(lot, 1 << 30)
		var dt := Time.get_ticks_usec() - t
		worst = maxi(worst, dt)
		sum += dt
		none += int(b.is_empty())
		if i % 5 == 0:
			await game.get_tree().process_frame
	d._check("the board is there in %.2f ms, at the worst %.2f ms, and %d times of 300 the world was busy and nobody waited" % [sum / 300000.0, worst / 1000.0, none], sum / 300000.0 < 3.0)
	game.shut_all()
