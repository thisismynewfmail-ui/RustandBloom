p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/godot/scripts/drill_mill.gd'; s=open(p).read()
a=s.index("func _mill_cubes() -> void:"); b=s.index("# ------------------------------------------------------------- seams")
new='''func _mill_cubes() -> void:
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
	await _bare_floor()
	await _press("alt")
	d._check("they can be set down, and are somebody still: %s" % w.person(id).get("status", ""), await d._until(func(): return p.bears() == 0, 2.0) and w.person(id).get("alive", false) and w.head_of(id) != Vector3.ZERO)
	# ---- one stands on another, as crates do
	var on := await _off_the_wall([id], false)
	if not d._check("and a second one: %s" % w.person(on).get("name", "nobody"), on > 0):
		return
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
	d._check("the one stands on the other: %.2f m higher, %.2f m to the side" % [up.y, Vector2(up.x, up.z).length()], top and up.y > 0.25 and up.y < 0.9 and Vector2(up.x, up.z).length() < 0.5)
	for who: int in [on, id]:
		_look(w.head_of(who))
		await d._wait(0.3)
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
		if not await _on(q["tok"], q["id"], 1.5) or p.aimed.get("dist", 9.0) >= 3.2:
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
		await d._wait(0.6)
		if p.bears() == q["id"]:
			return q["id"]
		_said(_told())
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
	var name: String = w.person(id).get("name", "")
	# ---- over the scales
	await _to(Vector3(7.0, 2.0, 7.0) if _black else Vector3(8.0, 2.0, 8.0))
	var with: Array = Array(w.works_intake(lot)["with"]).filter(func(h): return h["id"] == id)
	if d._check("at the Intake they see whom one has there: %s" % ("%s, %s, %.2f" % [with[0]["name"], with[0]["state"], with[0]["pays"]] if not with.is_empty() else "nobody"), not with.is_empty()):
		var r: Dictionary = w.works_give(lot, {"who": id, "how": "sell", "why": "none"})
		if d._check("and give something for them: %.2f; %s" % [r.get("coins", 0.0), r.get("said", r.get("word", ""))], r.get("word", "x") == "" and r["coins"] > 0.0 and await d._until(func(): return p.bears() == 0, 2.0)):
			var there: bool = await d._until(func(): return Array(w.works_store(lot)["things"]).any(func(t): return t["id"] == id and t["board"] == "cubes"), 60.0)
			if d._check("they are weighed as what they are, and stand in the Store with a ticket on them", there):
				var t: Dictionary = Array(w.works_store(lot)["things"]).filter(func(t): return t["id"] == id)[0]
				var back: Dictionary = w.works_buy(lot, t["key"])
				d._check("one can have them back, for %.2f" % t["asks"], back.get("word", "x") == "" and await d._until(func(): return p.bears() == id, 3.0))
	# ---- where androids are made
	if p.bears() != id:
		return
	var l: Dictionary = await _off_to(["android factory", "android works"])
	if not d._check("somebody makes androids: %s" % l.get("name", "nobody"), not l.is_empty()):
		return
	var there := Vector2i(l["town"], l["lot"])
	var bench: Dictionary = w.works_finds(there)
	var on_it: Array = Array(bench.get("parts", bench.get("finds", []))).filter(func(x): return int(x.get("id", 0)) == id)
	_said("on the bench: %s" % str(on_it.map(func(x): return "%s, %s" % [x.get("name", ""), x.get("whose", "")])))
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


'''
s=s[:a]+new+s[b:]
s=s.replace("return [_mill_line, _mill_cups, _mill_limbs, _mill_feet, _mill_cubes, _mill_seams]","return [_mill_line, _mill_cups, _mill_limbs, _mill_feet, _mill_cubes, _mill_sold, _mill_seams]",1)
s=s.replace("`drill=mill_cubes` (somebody who is half a metre each way: off the stack, under one's arm, talked to, set down), `drill=mill_seams`","`drill=mill_cubes` (somebody who is half a metre each way: off the stack, under one's arm, talked to, set down, one on another),\n## `drill=mill_sold` (had in the Store, sold over the scales, cut open again where androids are made), `drill=mill_seams`",1)
open(p,'w').write(s)
