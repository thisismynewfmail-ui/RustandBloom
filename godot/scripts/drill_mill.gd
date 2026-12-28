extends RefCounted
## The part of the self-test (`drill.gd`) that goes down into a scrap works with nothing but its hands: `drill=mill_line` (whoever goes by overhead: what one reads on them, talked to, let down),
## `drill=mill_cups` (a head out of a cup, and back into one), `drill=mill_limbs` (an arm off its peg and off a belt, and back), `drill=mill_feet` (carried by a belt, pushed by whoever hangs there,
## taken along by a frame with nobody in it), `drill=mill_cubes` (somebody who is half a metre each way: off the stack, under one's arm, talked to, set down), `drill=mill_seams` (nobody is in two
## places, and nobody goes anywhere but where the ways go). With `pad` the same is done with the buttons of a controller. `culture=2` is the municipal house, `culture=3` the black one.
##   bin/room timeout 900 godot --headless --path godot -- play drill=mill_line,mill_cups seed=5 culture=2 patience=400

var d: Node  # `drill.gd`
var game: Node
var _house := {}  # the lot it stands on
var _black := false


func _init(drill: Node) -> void:
	d = drill
	game = drill.game


func parts() -> Array[Callable]:
	return [_mill_line, _mill_cups, _mill_limbs, _mill_feet, _mill_cubes, _mill_seams]


# ------------------------------------------------------------- getting there

## Down into it, on to one of its floors, with its machines set up and its people in them.
func _down(at: Vector3) -> bool:
	var w: BloomWorld = game.world
	if _house.is_empty():
		for n in ["recycling centre", "reclamation yard"]:
			if _house.is_empty():
				_house = w.lot_near(n, int(game.args.get("of", game.args.get("culture", "-1"))))
		if not d._check("there is a scrap works: %s" % _house.get("name", "none"), not _house.is_empty()):
			return false
		w.garden(false)
		w.god(true)
		w.player_at(_house["entry"] + Vector3(0, 0.6, 0))
		if not d._check("one stands before it", await d._until(func(): w.player_at(_house["entry"] + Vector3(0, 0.6, 0)); return w.exhibits().size() > 1 and w.frame(0.0, game.player.cam.global_position) == 0, 60.0)):
			return false
		_black = w.exhibits().size() > 0 and int(game.args.get("culture", "2")) == 3
	await _to(at)
	return true


## To a place in the house's own room (feet), and there until everything round it is there as well.
func _to(at: Vector3) -> void:
	var w: BloomWorld = game.world
	var p: Vector3 = w.works_spot(at, false)
	w.player_at(p + Vector3(0, 0.1, 0))
	await d._until(func(): return w.frame(0.0, game.player.cam.global_position) == 0 and w.cast_size().y == 0, 40.0)
	await d._wait(0.6)


## Everything there of some sort, nearest first: `works_there` in `works_hand.rs`.
func _there(what: String, how := "", where := "") -> Array:
	var w: BloomWorld = game.world
	var eye: Vector3 = game.player.cam.global_position
	var v: Array = Array(w.works_there()).filter(func(q): return q["what"] == what and (how == "" or q["how"] == how) and String(q["where"]).begins_with(where) and q["at"] != Vector3.ZERO)
	v.sort_custom(func(a, b): return eye.distance_squared_to(a["at"]) < eye.distance_squared_to(b["at"]))
	return v


func _again(tok: int) -> Dictionary:
	for q in game.world.works_there():
		if q["tok"] == tok:
			return q
	return {}


## Under it, or beside it, on whatever floor there is, and looking at it.
func _under(q: Dictionary, off := Vector3(0.9, 0.0, 0.0)) -> void:
	var w: BloomWorld = game.world
	var own: Vector3 = w.works_spot(q["at"], true)
	var floors := [0.0, -7.0, -14.0, -21.0, -28.0, -35.0, -41.0, -47.0] if _black else [0.0, -7.0, -14.0, -21.0, -28.0, -40.0, -47.0]
	var y: float = floors.filter(func(f): return own.y > f + 0.9).max() + 1.0
	# (a step back from the edge, wherever that is)
	var mid := Vector3(13.5, 0, 17.5) if _black else Vector3(16.5, 0, 19.5)
	var out := (own - mid) * Vector3(1, 0, 1)
	var at: Vector3 = Vector3(own.x, y, own.z) + (out.normalized() if off == Vector3.ZERO else off)
	w.player_at(w.works_spot(at, false) + Vector3(0, 0.05, 0))
	await game.get_tree().process_frame


func _look(at: Vector3) -> void:
	game.player.look_at_point(at)


## The key that is bound to it; or, with `pad`, the button.
func _press(a: String, secs := 0.08) -> void:
	if not game.args.has("pad"):
		await d._press(a, secs)
		return
	for e: InputEvent in InputMap.action_get_events(a):
		if e is InputEventJoypadButton or e is InputEventJoypadMotion:
			var down: InputEvent = e.duplicate()
			var up: InputEvent = e.duplicate()
			if e is InputEventJoypadButton:
				down.pressed = true
				up.pressed = false
			else:
				down.axis_value = signf(e.axis_value)
				up.axis_value = 0.0
			Input.parse_input_event(down)
			await d._wait(secs)
			Input.parse_input_event(up)
			await d._wait(0.15)
			return
	d._check("there is a button for \"%s\"" % a, false)


func _empty() -> void:
	var w: BloomWorld = game.world
	var v: Array = w.slots("me").slice(0, 9)
	var free: int = v.find(null)
	if free < 0:
		free = 8
		w.move_item("me", 8, "me", 35, 999)
	await d._press("slot%d" % (free + 1))
	await d._until(func(): return game.player._held().is_empty(), 1.0)


## Until the crosshair rests on that; they go on meanwhile.
func _on(tok: int, id: int, secs := 3.0) -> bool:
	var t := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t < secs * 1000.0 * maxf(d._late / 150.0, 1.0):
		var q := _again(tok)
		if q.is_empty():
			return false
		_look(q["at"])
		await d._wait(0.12)
		var a: Dictionary = game.player.aimed
		if id > 0 and int(a.get("id", 0)) == id or id == 0 and a.get("kind", "") == "goods":
			return true
	return false


func _said(what: String) -> void:
	d._because(what)


# ------------------------------------------------------------- whoever goes by overhead

func _mill_line() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	if not await _down(Vector3(9.4, -13.0, 18.0)):
		return
	await _empty()
	var hung := _there("body")
	d._check("they hang there: %d in all, %d of them on the Line or its loops" % [hung.size(), hung.filter(func(q): return q["how"] == "on").size()], hung.size() > 6)
	var heads := _there("head", "on")
	_said("%d heads in cups; %d limbs, %d trunks, %d cubes, %d baskets, %d empty frames" % [heads.size(), _there("limb").size(), _there("trunk").size(), _there("cube").size(), _there("ware").size(), _there("frame").size()])
	# ---- one who comes by over the gallery
	var done := false
	for go in 40:
		var v := _there("body", "on").filter(func(q): return String(q["where"]).begins_with("loop") or String(q["where"]).begins_with("in.") or String(q["where"]).begins_with("out."))
		if v.is_empty():
			await d._wait(1.5)
			continue
		var q: Dictionary = v[go % mini(v.size(), 3)]
		await _under(q, Vector3.ZERO)
		if not await _on(q["tok"], q["id"], 2.0):
			continue
		var a: Dictionary = p.aimed
		d._check("one looks up at %s, and reads: %s" % [a["name"], a["sub"]], String(a["sub"]).begins_with("lot %d" % q["lot"]) and a.get("works", false))
		_said("%.1f m off; keys: %s" % [a["dist"], game.hud._says[2] if game.hud._says.size() > 2 else []])
		if a["dist"] > 3.35:
			continue
		d._check("the strip says what each button would do", await d._until(func(): return game.hud._says.size() > 2 and "talk" in game.hud._says[2] and "undo the cuffs" in game.hud._says[2], 1.0))
		var id: int = q["id"]
		await _press("use")
		if d._check("%s talks to them, over one's head" % Prefs.hint("use"), await d._until(d._shows.bind("meet"), 2.0) and game.screen.id == id):
			await d._wait(1.2)
			_said("they say: %s" % game.screen.words)
			game.shut_all()
			await d._wait(0.3)
		if not await _on(q["tok"], id, 2.0):
			continue
		await _press("alt")
		var down: bool = await d._until(func(): return _again(q["tok"]).get("id", 0) != id, 3.0)
		if d._check("%s undoes the cuffs, and the frame goes on without them" % Prefs.hint("alt"), down):
			await d._wait(2.0)
			var f: Vector3 = w.feet_of(id)
			d._check("they stand on the gallery, %.1f m away" % f.distance_to(w.player_spot()), f != Vector3.ZERO and f.distance_to(w.player_spot()) < 4.0)
			_said(game.hud.notes.rows.map(func(r): return r["text"]))
			done = true
			break
	d._check("somebody could be let down", done)


# ------------------------------------------------------------- heads

func _mill_cups() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	if not await _down(Vector3(9.0, -20.0, 15.0)):
		return
	await _empty()
	var got := 0
	for go in 40:
		var v := _there("head", "on", "ring21")
		if v.is_empty():
			await d._wait(1.0)
			continue
		var q: Dictionary = v[go % mini(v.size(), 4)]
		await _under(q, Vector3.ZERO)
		if not await _on(q["tok"], q["id"], 2.0) or p.aimed["dist"] > 3.3:
			continue
		d._check("a head goes by in its cup: %s, %s" % [p.aimed["name"], p.aimed["sub"]], String(p.aimed["sub"]).begins_with("lot"))
		await _press("alt")
		if d._check("%s takes them out of it" % Prefs.hint("alt"), await d._until(func(): return p.bears() == q["id"], 2.0)):
			got = q["id"]
			break
	if not d._check("one has a head out of a cup between one's hands", got > 0):
		return
	d._check("and the cup is empty", _there("head").all(func(q): return q["id"] != got))
	await d._wait(1.0)
	# ---- and back
	var back := false
	for go in 60:
		p.look_at_point(w.works_spot(Vector3(8.3 if _black else 9.5, -16.7, 15.0 + sin(go * 0.7) * 3.0), false))
		await d._wait(0.12)
		if p.aimed.get("hand", "") == "Put them in the cup":
			await _press("alt")
			back = await d._until(func(): return p.bears() == 0 and _there("head", "on").any(func(q): return q["id"] == got), 2.0)
			if back:
				break
	d._check("and puts them back into one that goes by empty", back)
	_said(game.hud.notes.rows.map(func(r): return r["text"]))


# ------------------------------------------------------------- arms and legs

func _mill_limbs() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	if not await _down(Vector3(6.6, -27.0, 21.7) if _black else Vector3(20.5, -27.0, 9.0)):
		return
	await _empty()
	var v := _there("limb", "kept", "pegs")
	if not d._check("there are arms and legs on the pegs: %d" % v.size(), v.size() > 10):
		return
	var took := {}
	for q: Dictionary in v.slice(0, 12):
		var own: Vector3 = w.works_spot(q["at"], true)
		var bay := Vector3(4.0, -27, 21.7) if _black else Vector3(20.5, -27, 6.0)
		w.player_at(w.works_spot(Vector3(lerpf(own.x, bay.x, 0.7), -27.0, lerpf(own.z, bay.z, 0.7)), false))
		if await _on(q["tok"], 0, 1.5) and p.aimed.get("dist", 9.0) < 3.2:
			d._check("one of them: %s, %s" % [p.aimed["name"], p.aimed["sub"]], "lot" in p.aimed["sub"] and p.aimed.get("lift", false))
			await _press("alt")
			if await d._until(func(): return p._held().get("part", false), 2.0):
				took = q
				break
	if not d._check("%s takes it down, and it is in one's hand" % Prefs.hint("alt"), not took.is_empty()):
		return
	d._check("there is one less on the pegs", _again(took["tok"]).is_empty())
	# ---- back on its peg
	_look(took["at"])
	d._check("the belt says that it could hang there again", await d._until(func(): return p.aimed.get("hand", "") == "Hang it up", 2.0))
	await _press("alt")
	d._check("and there it hangs", await d._until(func(): return not p._held().get("part", false), 2.0) and _there("limb", "kept", "pegs").size() == v.size())
	# ---- off a belt, if anything lies on one
	await _to(Vector3(6.6, -13.0, 21.7) if _black else Vector3(9.0, -13.0, 20.0))
	await _empty()
	var off := false
	for go in 40:
		var b := _there("limb", "on")
		if b.is_empty():
			await d._wait(2.0)
			continue
		var q: Dictionary = b[go % mini(b.size(), 4)]
		var side := Vector3(1.2, 0, 0).rotated(Vector3.UP, go * 1.3)
		w.player_at(w.settle(q["at"] + side + Vector3(0, 0.6, 0)))
		if await _on(q["tok"], 0, 1.2) and p.aimed.get("dist", 9.0) < 3.2:
			var on: String = q["where"]
			_said("on %s: %s, %s" % [on, p.aimed["name"], p.aimed["sub"]])
			await _press("use")
			off = await d._until(func(): return _again(q["tok"]).is_empty(), 2.0)
			if d._check("%s takes it off \"%s\"" % [Prefs.hint("use"), on], off):
				break
	d._check("something could be taken off a belt or the washing line", off)


# ------------------------------------------------------------- one's own feet

func _mill_feet() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	if not await _down(Vector3(9.4, -13.0, 18.0)):
		return
	await _empty()
	# ---- a belt
	var belts: Array = w.works_belts()
	d._check("there are belts one could stand on: %d pieces" % belts.size(), belts.size() > 40)
	var went := 0.0
	for b: Dictionary in belts:
		if b["speed"] < 0.1 or absf(b["way"].y) > 0.1:
			continue
		w.player_at(b["at"] + Vector3(0, 0.15, 0))
		await d._wait(0.5)
		var from: Vector3 = w.player_spot()
		await d._wait(1.5)
		var by: Vector3 = w.player_spot() - from
		if by.length() > 0.2 and by.normalized().dot(b["way"]) > 0.7:
			went = by.length()
			_said("on %s: %.2f m in a second and a half, the belt goes %.2f m a second" % [b["id"], went, b["speed"]])
			break
	d._check("whoever stands on one is carried", went > 0.2)
	# ---- a frame with nobody in it
	var hung := false
	for go in 40:
		var v := _there("frame", "on").filter(func(q): return String(q["where"]).begins_with("loop"))
		if v.is_empty():
			await d._wait(1.5)
			continue
		var q: Dictionary = v[go % mini(v.size(), 3)]
		await _under(q, Vector3.ZERO)
		if not await _on(q["tok"], 0, 1.5):
			continue
		d._check("a frame with nobody in it: %s, %s; %s" % [p.aimed["name"], p.aimed["sub"], p.aimed["verbs"]], "Hold on to it" in p.aimed["verbs"] or p.aimed["dist"] > 3.4)
		if p.aimed["verbs"].is_empty():
			continue
		await _press("use")
		await d._wait(2.0)
		var a: Vector3 = w.player_spot()
		await d._wait(2.0)
		var b: Vector3 = w.player_spot()
		hung = p.move.get("held", false) and a.distance_to(b) > 0.2
		if d._check("one holds on to it, and it takes one along: %.2f m in two seconds, %s" % [a.distance_to(b), game.hud.mode], hung):
			_said(game.hud.notes.rows.map(func(r): return r["text"]))
			await _press("jump")
			d._check("%s, and one is let go of" % Prefs.hint("jump"), await d._until(func(): return not p.move.get("held", false), 2.0))
			break
	d._check("a frame could be ridden", hung)
	# ---- and one that takes one along whether one likes it or not
	var caught := false
	for go in 40:
		var v := _there("frame", "on").filter(func(q): return String(q["where"]).begins_with("loop"))
		if v.is_empty():
			await d._wait(1.5)
			continue
		await d._wait(2.6)
		var q := _again(v[go % mini(v.size(), 3)]["tok"])
		if q.is_empty():
			continue
		await _under(q, Vector3(0.16, 0, 0))
		d._key("jump", true)
		caught = await d._until(func(): return p.move.get("held", false), 0.8)
		d._key("jump", false)
		if caught:
			break
	if d._check("whoever jumps under one is taken along by it", caught):
		_said("%s; %s" % [game.hud.mode, game.hud.notes.rows.map(func(r): return r["text"])])
		var n := 0
		while p.move.get("held", false) and n < 20:
			await _press("jump")
			n += 1
		d._check("one tears oneself loose, after %d pulls" % n, n > 1 and n < 12)


# ------------------------------------------------------------- half a metre each way

func _mill_cubes() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	if not await _down(Vector3(13.6, -46.0, 8.5) if _black else Vector3(18.0, -46.0, 8.5)):
		return
	await _empty()
	var v := _there("cube", "kept", "stacker").filter(func(q): return q["id"] > 0)
	if not d._check("there is a wall of them, and somebody in %d" % v.size(), v.size() > 8):
		return
	var id := 0
	for q: Dictionary in v.slice(0, 14):
		var own: Vector3 = w.works_spot(q["at"], true)
		w.player_at(w.works_spot(Vector3(own.x, -46.0, own.z + 2.2), false))
		if await _on(q["tok"], q["id"], 1.5) and p.aimed.get("dist", 9.0) < 3.2:
			d._check("one of them: %s, %s" % [p.aimed["name"], p.aimed["sub"]], "pressed" in p.aimed["sub"])
			await _press("use")
			if await d._until(d._shows.bind("meet"), 2.0):
				await d._wait(1.0)
				_said("they say: %s" % game.screen.words)
				game.shut_all()
				await d._wait(0.3)
			await _on(q["tok"], q["id"], 1.0)
			await _press("alt")
			await d._wait(0.6)
			if p.bears() == q["id"]:
				id = q["id"]
				break
			_said(game.hud.notes.rows.map(func(r): return r["text"]))
	if not d._check("one has them out of the wall, under one's arm", id > 0):
		return
	d._check("and there is a hole in it", _there("cube", "kept", "stacker").all(func(q): return q["id"] != id))
	await d._ground()
	await _press("alt")
	d._check("they can be set down, and are somebody still: %s" % w.person(id).get("status", ""), await d._until(func(): return p.bears() == 0, 2.0) and w.person(id).get("alive", false) and w.head_of(id) != Vector3.ZERO)


# ------------------------------------------------------------- seams

## For as long as `secs=` says (or a minute): nobody is in two places in one picture, and nobody goes further between two than they can have gone.
func _mill_seams() -> void:
	var w: BloomWorld = game.world
	if not await _down(Vector3(9.4, -13.0, 18.0)):
		return
	var secs := float(game.args.get("secs", "60"))
	var spots := [Vector3(9.4, -13.0, 18.0), Vector3(15.0, -6.0, 11.6), Vector3(9.0, -20.0, 20.0), Vector3(20.0, -27.0, 11.6)]
	if _black:
		spots = [Vector3(7.8, -13.0, 17.0), Vector3(14.0, -6.0, 9.4), Vector3(7.8, -20.0, 17.0), Vector3(14.0, -27.0, 9.4)]
	var all := {}
	var n := 0
	w.live(false, 1.0)
	for at: Vector3 in spots:
		await _to(at)
		for i in 60:
			w.live_on(0.05)
			await game.get_tree().process_frame
		w.works_seams(0.05)
		var t := 0.0
		while t < secs / spots.size():
			w.live_on(0.05)
			await game.get_tree().process_frame
			t += 0.05
			n += 1
			for line: String in w.works_seams(0.05):
				# (by what it is and from where to where, so that the same seam is told once)
				var key := " ".join(line.split(" ").slice(0, 1)) + line.get_slice(" at once,", 1).get_slice(" (", 0) + line.get_slice(" to ", 1).get_slice(" (", 0).get_slice(" ", 1)
				all[key] = all.get(key, 0) + 1
				if all[key] == 1:
					_said(line)
	w.live(true, 1.0)
	d._check("in %d pictures nobody was in two places, and nobody jumped (%d sorts of seams)" % [n, all.size()], all.is_empty())
