extends RefCounted
## The part of the self-test (`drill.gd`) that goes down into a scrap works with nothing but its hands: `drill=mill_line` (whoever goes by overhead: what one reads on them, talked to, let down),
## `drill=mill_cups` (a head out of a cup, and back into one), `drill=mill_limbs` (an arm off its peg and off a belt, and back), `drill=mill_feet` (carried by a belt, pushed by whoever hangs there,
## taken along by a frame with nobody in it), `drill=mill_cubes` (somebody who is half a metre each way: off the stack, under one's arm, talked to, set down, one on another),
## `drill=mill_sold` (had in the Store, sold over the scales, cut open again where androids are made), `drill=mill_seams` (nobody is in two
## places, and nobody goes anywhere but where the ways go). With `pad` the same is done with the buttons of a controller. `culture=2` is the municipal house, `culture=3` the black one.
##   bin/room timeout 900 godot --headless --path godot -- play drill=mill_line,mill_cups seed=5 culture=2 patience=400

var d: Node  # `drill.gd`
var game: Node
var _house := {}  # the lot it stands on
var _black := false
var met: Array[int] = []  # whom one has had under one's arm last, for whoever takes a picture of them


func _init(drill: Node) -> void:
	d = drill
	game = drill.game


func parts() -> Array[Callable]:
	return [_mill_line, _mill_cups, _mill_limbs, _mill_feet, _mill_cubes, _mill_sold, _mill_seams]


# ------------------------------------------------------------- getting there

## Down into it, on to one of its floors, with its machines set up and its people in them.
func _down(at: Vector3) -> bool:
	# (whatever window is open is shut: with one before one's eyes one aims at nothing)
	game.shut_all()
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
		if not d._check("one stands before it", await d._until(func(): w.player_at(_house["entry"] + Vector3(0, 0.6, 0)); return w.exhibits().size() > 1 and w.frame(0.0, game.player.cam.global_position) == 0, 400.0)):
			return false
		_black = w.exhibits().size() > 0 and int(game.args.get("culture", "2")) == 3
	if not _is_it():
		# (one has been somewhere else meanwhile, or in another one)
		w.player_at(_house["entry"] + Vector3(0, 0.6, 0))
		d._check("one is there", await d._until(func(): w.player_at(_house["entry"] + Vector3(0, 0.6, 0)); return _is_it() and w.frame(0.0, game.player.cam.global_position) == 0, 400.0))
	await _to(at)
	return true


## Is the works that is in sight the one that is meant? (`works_spot` goes by the one that is.)
func _is_it() -> bool:
	var v: Array = game.world.works_there()
	return not v.is_empty() and v[0]["town"] == _house["town"] and v[0]["house"] == _house["lot"]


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


## The key that is bound to it; or, with `pad`, the button that is for the same.
func _press(a: String, secs := 0.08) -> void:
	if game.args.has("pad"):
		await d._by_pad(a, secs)
	else:
		await d._press(a, secs)


## Nothing in one's hand.
func _empty() -> void:
	var w: BloomWorld = game.world
	var v: Array = w.slots("me")
	var free: int = v.slice(0, 9).find(null)
	if free < 0:
		free = 8
		w.move_item("me", 8, "me", v.rfind(null), 999)
	await d._press("slot%d" % (free + 1))
	d._check("one's hands are empty", await d._until(func(): return game.player._held().is_empty(), 2.0))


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
		if id > 0 and int(a.get("id", 0)) == id or id == 0 and a.get("kind", "") == "goods" and int(a.get("tok", tok)) == tok:
			return true
	return false


func _said(what: String) -> void:
	d._because(what)


## What one has been told lately.
func _told() -> String:
	return " / ".join(game.hud.notes.rows.map(func(r): return r["text"]))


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
			_said("they say: %s" % str(game.screen.log.back() if not game.screen.log.is_empty() else ""))
			game.shut_all()
			await d._wait(0.3)
		if not await _on(q["tok"], id, 2.0) or p.aimed["dist"] > 3.35:
			continue
		var from: Vector3 = _again(q["tok"]).get("at", q["at"])
		await _press("alt")
		if not await d._until(func(): return _again(q["tok"]).get("id", 0) != id, 3.0):
			# (they go on while one speaks to them, and may be out of reach by then)
			_said("%s hangs there still: %s" % [w.person(id).get("name", ""), _told()])
			continue
		if d._check("%s undoes the cuffs, and the frame goes on without them" % Prefs.hint("alt"), true):
			await d._wait(2.0)
			var f: Vector3 = w.feet_of(id)
			var aside := Vector2(f.x - from.x, f.z - from.z).length()
			d._check("they stand on the gallery, %.1f m from where they hung" % aside, f != Vector3.ZERO and aside < 3.0 and f.y < from.y and f.y > from.y - 6.0)
			_said(_told())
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
	var came := Vector3.ZERO  # where the cup went by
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
		came = _again(q["tok"]).get("at", q["at"])
		await _press("alt")
		if await d._until(func(): return p.bears() == q["id"], 2.0):
			d._check("%s takes them out of it" % Prefs.hint("alt"), true)
			got = q["id"]
			break
		_said("they are not in one's hands: %s; one aims at %s, %.2f m; they are %s %.2f" % [_told(), p.aimed.get("name", "nothing"), p.aimed.get("dist", -1.0), _again(q["tok"]).get("where", "nowhere"), _again(q["tok"]).get("far", 0.0)])
	if not d._check("one has a head out of a cup between one's hands", got > 0):
		return
	d._check("and the cup is empty", _there("head").all(func(q): return q["id"] != got))
	await d._wait(1.0)
	# ---- and back
	var back := false
	for go in 60:
		p.look_at_point(came + Vector3(sin(go * 0.7) * 0.25, -0.12 * (go % 3), cos(go * 0.7) * 0.25))
		await d._wait(0.12)
		if p.aimed.get("hand", "") == "Put them in the cup":
			await _press("alt")
			back = await d._until(func(): return p.bears() == 0 and _there("head", "on").any(func(q): return q["id"] == got), 2.0)
			if back:
				break
	d._check("and puts them back into one that goes by empty", back)
	_said(_told())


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
	# (what hangs beside it may be in the way: a little lower, a little higher)
	var says := false
	for go in 12:
		_look(took["at"] + Vector3(0, -0.06 * (go % 6), 0))
		says = await d._until(func(): return p.aimed.get("hand", "") == "Hang it up", 0.4)
		if says:
			break
	d._check("the belt says that it could hang there again", says)
	await _press("alt")
	d._check("and there it hangs", await d._until(func(): return not p._held().get("part", false) and _there("limb", "kept", "pegs").any(func(q): return q["at"].distance_to(took["at"]) < 0.6), 3.0))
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
		if await _on(q["tok"], 0, 2.5) and p.aimed.get("dist", 9.0) < 3.2:
			var on: String = q["where"]
			_said("on %s: %s, %s" % [on, p.aimed["name"], p.aimed["sub"]])
			await _press("use")
			off = await d._until(func(): return _again(q["tok"]).is_empty(), 2.0)
			if off:
				d._check("%s takes it off \"%s\"" % [Prefs.hint("use"), on], true)
				break
			# (it goes on meanwhile, and the hand over the pegs may have it)
			_said("it is on \"%s\" still: %s" % [on, _told()])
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
		if not d._check("one holds on to it: %s" % game.hud.mode, await d._until(func(): return p.move.get("held", false), 2.0)):
			continue
		await d._wait(1.2)
		# (one that waits behind others goes on when they do)
		var a: Vector3 = w.player_spot()
		hung = await d._until(func(): return a.distance_to(w.player_spot()) > 0.3 or not p.move.get("held", false), 60.0) and p.move.get("held", false)
		if not hung:
			_said("it stood there for a minute: %s" % _told())
			await _press("jump")
			await d._wait(0.5)
			continue
		if d._check("and it takes one along: %.2f m" % a.distance_to(w.player_spot()), true):
			_said(_told())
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
		_said("%s; %s" % [game.hud.mode, _told()])
		var n := 0
		while p.move.get("held", false) and n < 20:
			await _press("jump")
			n += 1
		d._check("one tears oneself loose, after %d pulls" % n, n > 1 and n < 12)
	await _mill_pushes()


## Whoever hangs there, and comes by where one stands, pushes one aside.
func _mill_pushes() -> void:
	var w: BloomWorld = game.world
	var floors := [0.0, -7.0, -14.0, -21.0, -28.0, -35.0, -41.0, -47.0] if _black else [0.0, -7.0, -14.0, -21.0, -28.0, -40.0, -47.0]
	for go in 40:
		for q: Dictionary in _there("body", "on").filter(func(q): return q["id"] > 0).slice(0, 12):
			var own: Vector3 = w.works_spot(q["at"], true)
			var y: float = floors.filter(func(f): return own.y > f + 0.9).max() + 1.0
			# (over one's head they push nobody)
			if own.y - y > 2.4:
				continue
			var at := w.works_spot(Vector3(own.x + 0.14, y + 0.05, own.z + 0.08), false)
			w.player_at(at)
			await d._wait(0.1)
			if absf(w.player_spot().y - at.y) > 0.5:
				continue
			var most := 0.0
			for i in 20:
				await d._wait(0.1)
				most = maxf(most, Vector2(w.player_spot().x - at.x, w.player_spot().z - at.z).length())
			if most > 0.12:
				d._check("whoever hangs there and comes by pushes one aside: %s, %.2f m" % [w.person(q["id"]).get("name", ""), most], true)
				return
		await d._wait(1.0)
	_said("nobody came by low enough to push one aside")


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
	var id := await _off_the_wall([], true)
	if not d._check("one has them out of the wall, under one's arm", id > 0):
		return
	d._check("and there is a hole in it", _there("cube", "kept", "stacker").all(func(q): return q["id"] != id))
	met = [id]
	await _bare_floor()
	await _press("alt")
	d._check("they can be set down, and are somebody still: %s" % w.person(id).get("status", ""), await d._until(func(): return p.bears() == 0, 2.0) and w.person(id).get("alive", false) and w.head_of(id) != Vector3.ZERO)
	# ---- one stands on another, as crates do
	var on := await _off_the_wall([id], false)
	if not d._check("and a second one: %s" % w.person(on).get("name", "nobody"), on > 0):
		return
	met.append(on)
	var top := false
	for go in 30:
		var at: Vector3 = w.head_of(id)
		var by := Vector3(1.15, 0.0, 0.0).rotated(Vector3.UP, go * 1.7)
		w.player_at(w.settle(at + by + Vector3(0, 0.5, 0)))
		await d._wait(0.2)
		_look(w.head_of(id))
		await d._wait(0.15)
		if int(p.aimed.get("id", 0)) != id or p.aimed.get("hand", "") == "":
			continue
		if go == 0 or not top:
			_said("on %s it says: %s" % [w.person(id).get("name", ""), p.aimed.get("hand", "")])
		await _press("alt")
		top = await d._until(func(): return p.bears() == 0, 2.0)
		if top:
			break
	await d._wait(1.2)
	var up: Vector3 = w.head_of(on) - w.head_of(id)
	if up.y > 0.9 or up.y < 0.25:
		_said("the one at %s, the other at %s, and oneself at %s" % [w.works_spot(w.feet_of(id), true), w.works_spot(w.feet_of(on), true), w.works_spot(w.player_spot(), true)])
	d._check("the one stands on the other: %.2f m higher, %.2f m to the side" % [up.y, Vector2(up.x, up.z).length()], top and up.y > 0.25 and up.y < 0.9 and Vector2(up.x, up.z).length() < 0.5)
	for who: int in [on, id]:
		# (into the middle of the block, from whichever side the other one is not in the way)
		for go in 6:
			w.player_at(w.settle(w.feet_of(who) + Vector3(1.8, 0.3, 0.0).rotated(Vector3.UP, go * 1.05)))
			await d._wait(0.2)
			if await d._until(func(): _look(w.feet_of(who) + Vector3(0, 0.26, 0)); return int(p.aimed.get("id", 0)) == who and p.aimed.get("dist", 9.0) < 3.2, 1.0):
				break
		await _press("use")
		if d._check("one can talk to each of them: %s" % w.person(who).get("name", ""), await d._until(d._shows.bind("meet"), 2.0) and game.screen.id == who):
			await d._wait(1.0)
			_said("they say: %s" % str(game.screen.log.back() if not game.screen.log.is_empty() else ""))
		game.shut_all()
		await d._wait(0.3)


## One of those in the wall of cubes is had out of it, and is under one's arm: who that is. `talk`: one says something to them first.
func _off_the_wall(but: Array, talk: bool) -> int:
	var w: BloomWorld = game.world
	var p: Player = game.player
	var v := _there("cube", "kept", "stacker").filter(func(q): return q["id"] > 0 and not q["id"] in but)
	for q: Dictionary in v.slice(0, 14):
		var own: Vector3 = w.works_spot(q["at"], true)
		w.player_at(w.works_spot(Vector3(own.x, -46.0, own.z + 2.2), false))
		await d._wait(0.3)
		if not await _on(q["tok"], q["id"], 4.0) or p.aimed.get("dist", 9.0) >= 3.2:
			continue
		# (one that is awake, if there is any: the others have nothing to say)
		if not "awake" in p.aimed["sub"] and q != v.back():
			continue
		# (a labour robot is too much for anybody's arms: the same button only shows what it is made of)
		if not p.aimed.get("lift", false):
			continue
		d._check("one of them: %s, %s" % [p.aimed["name"], p.aimed["sub"]], "pressed" in p.aimed["sub"])
		if talk:
			await _press("use")
			if await d._until(d._shows.bind("meet"), 2.0):
				await d._wait(1.0)
				_said("they say: %s" % str(game.screen.log.back() if not game.screen.log.is_empty() else ""))
				game.shut_all()
				await d._wait(0.3)
			await _on(q["tok"], q["id"], 1.0)
		await _press("alt")
		if await d._until(func(): return p.bears() == q["id"], 3.0):
			return q["id"]
		_said(_told())
		game.shut_all()
		await d._wait(0.2)
	return 0


## Before the wall there is floor: one goes there, and looks at it.
func _bare_floor() -> void:
	var w: BloomWorld = game.world
	w.player_at(w.works_spot(Vector3(13.6, -46.0, 10.6) if _black else Vector3(18.0, -46.0, 10.6), false))
	await d._wait(0.4)
	await d._ground()


# ------------------------------------------------------------- somebody all the way

## Whoever has been pressed is had in the Store like a chair, is taken back and sold like one, and is carried to where androids are made; and there somebody cuts along one side.
func _mill_sold() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	if not await _down(Vector3(26.5, 2.0, 9.0) if not _black else Vector3(24.0, 2.0, 9.0)):
		return
	await _empty()
	w.tweak(1, "coins", 900.0)
	var lot := Vector2i(_house["town"], _house["lot"])
	var cubes: Array = Array(w.works_store(lot)["things"]).filter(func(t): return t["board"] == "cubes" and t["id"] > 0)
	_said("in the Store: %s" % str(Array(w.works_store(lot)["boards"]).map(func(b): return "%s %d" % [b["name"], b["n"]])))
	var id := 0
	if cubes.is_empty():
		# (nobody has come up yet: then one brings somebody oneself)
		await _to(Vector3(13.6, -46.0, 8.5) if _black else Vector3(18.0, -46.0, 8.5))
		id = await _off_the_wall([], false)
		await _to(Vector3(24.0, 2.0, 9.0) if _black else Vector3(26.5, 2.0, 9.0))
		_said("nobody stood on the floor of the shop; one has brought %s" % w.person(id).get("name", "nobody"))
	else:
		var t: Dictionary = cubes[0]
		id = t["id"]
		_said("%s: %s, %.2f; %s" % [t["name"], t["words"], t["asks"], " ".join(t["story"])])
		d._check("whoever is for sale stands on the floor of the shop", w.feet_of(id) != Vector3.ZERO)
		var r: Dictionary = w.works_buy(lot, t["key"])
		d._check("they can be had for what is on the ticket: %s" % r.get("said", ""), r.get("word", "x") == "" and await d._until(func(): return p.bears() == id, 3.0))
	if not d._check("somebody is under one's arm", id > 0 and p.bears() == id):
		return
	met = [id]
	var name: String = w.person(id).get("name", "")
	# ---- over the scales
	await _to(Vector3(7.0, 2.0, 7.0) if _black else Vector3(8.0, 2.0, 8.0))
	var with: Array = Array(w.works_intake(lot)["with"]).filter(func(h): return h["id"] == id)
	if d._check("at the Intake they see whom one has there: %s" % ("%s, %s, %.2f" % [with[0]["name"], with[0]["state"], with[0]["pays"]] if not with.is_empty() else "nobody"), not with.is_empty()):
		var r: Dictionary = w.works_give(lot, {"who": id, "how": "sell", "why": "none"})
		if d._check("and give something for them: %.2f; %s" % [r.get("coins", 0.0), r.get("said", r.get("word", ""))], r.get("word", "x") == "" and r["coins"] > 0.0 and await d._until(func(): return p.bears() == 0, 2.0)):
			# (there may be others in the hall before them: a few minutes at a time)
			var there := false
			for i in 40:
				there = Array(w.works_store(lot)["things"]).any(func(t): return t["id"] == id and t["board"] == "cubes")
				if there:
					break
				w.sleep(0.05)
				await d._wait(0.3)
			if d._check("they are weighed as what they are, and stand in the Store with a ticket on them", there):
				var t: Dictionary = Array(w.works_store(lot)["things"]).filter(func(t): return t["id"] == id)[0]
				d._check("nobody gets rich with that", t["asks"] > r["coins"])
				var lies: Vector3 = w.works_spot(w.feet_of(id), true)
				d._check("they stand on the floor of the shop, at %s" % lies, lies.y > 0.5 and lies.y < 2.0)
				var back: Dictionary = w.works_buy(lot, t["key"])
				d._check("one can have them back, for %.2f: %s" % [t["asks"], back.get("said", "")], back.get("word", "x") == "" and await d._until(func(): return p.bears() == id, 3.0))
	# ---- where androids are made
	if p.bears() != id:
		return
	var l: Dictionary = await _off_to(["android factory", "android works"])
	if not d._check("somebody makes androids: %s" % l.get("name", "nobody"), not l.is_empty()):
		return
	var there := Vector2i(l["town"], l["lot"])
	var bench: Dictionary = w.works_finds(there)
	var on_it: Array = Array(bench.get("parts", [])).filter(func(x): return int(x["id"]) == id)
	_said("on the bench: %s" % str(on_it.map(func(x): return "%s, of %s" % [x["part"].get("plain", ""), x["whose"]])))
	var r: Dictionary = w.works_mend(there, id, "torso", -1, 2)
	if not d._check("they will see to it: %s" % str(r), r.get("word", "") == ""):
		return
	for i in 16:
		if w.droid(id).get("pressed", "") == "":
			break
		w.sleep(6.0)
		await d._wait(0.6)
	var q: Dictionary = w.droid(id)
	d._check("cut open again there is a trunk, and arms: %d parts, and they are %s" % [q.get("parts", {}).size(), w.person(id).get("name", "")], q.get("pressed", "") == "" and q.get("parts", {}).size() > 1 and w.person(id).get("alive", false) and w.person(id).get("name", "") == name)
	_said(_told())


## A house of that kind, with somebody at the benches, and the player at its door at ten in the morning.
func _off_to(names: Array) -> Dictionary:
	var w: BloomWorld = game.world
	for n: String in names:
		var l: Dictionary = w.lot_near(n, -1)
		if l.is_empty():
			continue
		w.player_at(w.settle(l["entry"]))
		await d._until(w.player_ready, 30.0)
		var h: float = fposmod(10.0 - d._hour(), 24.0)
		if h > 0.5 and h < 22.0:
			w.sleep(h)
		await d._wait(0.8)
		return l
	return {}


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
