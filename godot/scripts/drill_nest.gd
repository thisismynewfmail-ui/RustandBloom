extends RefCounted
## The part of the self-test (`drill.gd`) that is about whatever has hold of somebody who was born, and about whoever does that for a living:
## `drill=plate` (the display stand: set down, somebody on it out of a capsule, its dials, down again, and into the bag) and `drill=nest` (one of theirs: on
## the map, and not to be travelled to; somebody fetched by name from the overseer's view, up in the light, and led across the yard to a cage; the desk of a
## machine; the dials of one of the stands in their gallery; and that the house gets to know when somebody is there).

var d: Node  # `drill.gd`
var game: Node


func _init(drill: Node) -> void:
	d = drill
	game = drill.game


func parts() -> Array[Callable]:
	return [_plate, _nest]


## Aim at a plate until it is what one is looking at.
func _eyes_on(prop: int, at: Vector3) -> bool:
	for go in 8:
		game.player.look_at_point(at)
		if await d._until(func(): return int(game.player.aimed.get("stand", 0)) == prop, 0.5):
			return true
	d._because(d._view(0))
	return false


func _plate() -> void:
	var w: BloomWorld = game.world
	await d._outside()
	await d._open_ground()
	var slot := func() -> int: return w.slots("me").find_custom(func(q): return q is Dictionary and q["name"] == "NPC display stand")
	var from: int = slot.call()
	if not d._check("everybody has a display stand in their bag at the start", from >= 0):
		return
	if from > 8:
		w.move_item("me", from, "me", 8, 1)
		from = 8
	await d._press("slot%d" % (from + 1))
	# ---- set down, a step ahead
	var prop := 0
	var at := Vector3.ZERO
	for go in 10:
		game.player.pitch = -0.62
		await d._wait(0.2)
		await d._press("alt")
		await d._until(func(): return int(game.player.aimed.get("stand", 0)) != 0, 0.8)
		prop = game.player.aimed.get("stand", 0)
		if prop != 0:
			at = (game.player.aimed["box"] as AABB).get_center()
			break
		game.player.yaw += 0.63
	if not d._check("the right button sets it down", prop != 0 and slot.call() < 0):
		return
	# ---- somebody in a capsule, and up there with them
	await d._press("creative")
	var id := 0
	for go in 4:
		id = await d._find()
		await d._press_at(id, "capsule")
		if await d._until(func(): return w.canister().size() == 1, 1.0):
			break
	if not d._check("somebody is in a capsule", w.canister().size() == 1):
		return
	id = w.canister()[0]["id"]
	# (from wherever there is no tree in between)
	var seen := false
	for k in 8:
		await d._stand(at + Vector3(sin(k * TAU / 8.0), 0.0, cos(k * TAU / 8.0)) * 2.6)
		seen = await _eyes_on(prop, at)
		if seen:
			break
	d._check("one looks at the plate", seen)
	await d._press("capsule")
	d._check("and the key for capsules puts them over it", await d._until(func(): return int(w.stand_page(prop).get("who", 0)) == id, 1.5) and w.canister().is_empty())
	d._check("they hang in the air there", await d._until(func(): return w.feet_of(id).y > at.y + 0.2 and Vector2(w.feet_of(id).x - at.x, w.feet_of(id).z - at.z).length() < 0.3, 4.0))
	# ---- its page
	d._check("the plate is still there to be looked at", await _eyes_on(prop, at))
	await d._press("alt")
	if not d._check("the right button on the plate opens its dials", await d._until(d._shows.bind("stand"), 2.0)):
		return
	var dial := func(n: String) -> float: return w.stand_page(prop)["dials"].filter(func(q): return q["id"] == n)[0]["v"]
	d._check("there are a dozen things to turn", w.stand_page(prop)["dials"].size() >= 12)
	w.stand_dial(prop, "high", 1.2)
	d._check("higher is higher", await d._until(func(): return w.feet_of(id).y > at.y + 1.0, 5.0))
	w.stand_dial(prop, "feet", 9.0)
	d._check("and no dial goes farther than it goes", is_equal_approx(dial.call("feet"), 1.0))
	w.stand_dial(prop, "spin", 60.0)
	var turned: float = w.yaw_of(id)
	d._check("it turns them", await d._until(func(): return absf(angle_difference(turned, w.yaw_of(id))) > 0.8, 5.0))
	d._check("and that is no pleasure (%s)" % w.stand_page(prop)["comfort"], w.stand_page(prop)["comfort"] != "Comfortable" and w.stand_page(prop)["worst"] != "")
	# ---- half a day in it, and they are as hungry as they were
	var want := func(n: String) -> float: return w.person(id)["needs"].filter(func(q): return q["name"] == n)[0]["v"]
	var was := [want.call("food"), want.call("water"), want.call("sleep")]
	w.live(true, 400.0)
	await d._wait(3.0)
	w.live(true, 1.0)
	var now := [want.call("food"), want.call("water"), want.call("sleep")]
	d._check("nobody gets hungry, thirsty or tired in it (%s, and then %s)" % [was, now], range(3).all(func(i): return absf(now[i] - was[i]) < 0.03))
	d._check("and they are still up there", int(w.stand_page(prop).get("who", 0)) == id)
	d._check("a key lets them down", await d._click("down") and await d._until(func(): return int(w.stand_page(prop).get("who", 0)) == 0, 2.0))
	d._check("on their own feet", await d._until(func(): return w.feet_of(id).y < at.y + 0.35, 3.0))
	game.shut_all()
	# ---- and into the bag again
	await d._press("creative")
	d._check("one looks at it once more", await _eyes_on(prop, at))
	await d._press("other")
	d._check("%s puts it back into the bag" % Prefs.hint("other"), await d._until(func(): return slot.call() >= 0, 2.0))


## What a nest has of somebody, in words; nothing, if it does not have them.
func _is(nest: int, who: int) -> String:
	for p: Dictionary in game.world.nest_has(nest):
		if p["id"] == who:
			return p["is"]
	return ""


func _nest() -> void:
	var w: BloomWorld = game.world
	await d._outside()
	var from: Vector3 = w.player_spot()
	if w.nests().is_empty():
		w.nest_comes(from, 0.3)
	if not d._check("there is a nest somewhere, or one comes when it is asked for", not w.nests().is_empty()):
		return
	var n: Dictionary = w.nests()[0]
	var id: int = n["id"]
	var full: float = float(n["held"]) / float(n["room"])
	d._check("it is between a fifth and two fifths full (%d of %d)" % [n["held"], n["room"]], full > 0.15 and full < 0.45)
	var on: Array = w.map_places().filter(func(p): return p["id"] == id)
	d._check("it is on the map from the first day", on.size() == 1 and on[0]["ken"] > 0)
	if on[0]["ken"] != 3:
		var why: String = w.travel(id, false)
		d._check("and nobody travels there who has not been there: %s" % why, why != "")
	# ---- somebody is fetched
	w.nest_lets_you_be(true)
	d._check("they take no notice of whoever only wants to look", not w.nest_minds_you())
	var gate: Vector3 = w.settle(w.nest_spot(id, Vector3(48, 1, -14)))
	await d._stand(gate)
	var her: int = w.conjure({"culture": 4, "male": false, "age": 34.0, "role": "baker"}, w.settle(gate + Vector3(3, 0, -7)))
	var him: int = w.conjure({"culture": 4, "male": true, "age": 34.0, "role": "baker"}, w.settle(gate + Vector3(-3, 0, -7)))
	d._check("they have no use for a man: %s" % w.nest_not(him), w.nest_not(him) != "")
	d._check("and she is one they would take", w.nest_not(her) == "")
	await d._press("admin")
	if d._check("the overseer's view opens", await d._until(d._shows.bind("admin"), 2.0)):
		game.screen._choose(her)
		d._check("and has a key that has her fetched", await d._click("fetch"))
		await d._press("admin")
	game.shut_all()
	w.live(true, 3.0)
	d._check("something comes for her, and she goes up in its light", await d._until(func(): return _is(id, her).contains("light") or _is(id, her).contains("craft"), 60.0))
	d._check("it brings her to the yard", await d._until(func(): return _is(id, her).contains("lead") or _is(id, her).contains("cage"), 60.0))
	d._check("and one of them leads her to a cage (%s)" % _is(id, her), await d._until(func(): return _is(id, her).contains("in a cage"), 120.0))
	w.live(true, 1.0)
	d._check("she has nothing with her any more", w.person(her)["bag"].filter(func(q): return q is Dictionary).is_empty())
	# ---- a desk
	game.open("nest_desk", {"nest": id, "at": "turn"})
	if d._check("the desk of a machine opens", await d._until(d._shows.bind("nest_desk"), 1.0)):
		var goes := func() -> bool: return w.nest_desk(id, "turn")["here"]["on"]
		var was: bool = goes.call()
		d._check("a key on it stops the machine", await d._click("run") and await d._until(func(): return goes.call() != was, 2.0))
		d._check("and sets it going again", await d._click("run") and await d._until(func(): return goes.call() == was, 2.0))
	game.shut_all()
	# ---- and whoever has no number there
	# (how sure it is of the player: there may be somebody else there whom it looks for)
	var minds := func() -> float: return w.nest_desk(id, "turn").get("you", 0.0)
	w.nest_lets_you_be(false)
	await d._stand(w.settle(w.nest_spot(id, Vector3(48, 1, 24))))
	d._check("the house gets to know that somebody is there", await d._until(func(): return minds.call() > 0.3, 60.0))
	w.nest_lets_you_be(true)
	d._check("and forgets it", await d._until(func(): return minds.call() < 0.05, 5.0))
	# ---- in creative mode there is nobody there for them, whatever else has been said
	w.nest_lets_you_be(false)
	await d._press("creative")
	d._check("in creative mode one is not there for them", await d._until(func(): return not w.nest_minds_you(), 2.0))
	await d._stand(w.settle(w.nest_spot(id, Vector3(48, 1, 24))))
	var most := 0.0
	for i in 40:
		await d._wait(0.25)
		most = maxf(most, minds.call())
	d._check("one can stand there for ten seconds and nothing stirs (%.2f)" % most, most < 0.05)
	await d._press("creative")
	d._check("and out of it one is there again", await d._until(func(): return w.nest_minds_you(), 2.0))
	w.nest_lets_you_be(true)
	# ---- their gallery: the same page as on one's own stand, and whoever hangs there feels it
	var over := {}
	var plate := Vector3.ZERO
	for k in 8:
		var seat := Vector3(10.5 + (k % 4) * 5.0, -25.0, 11.6 + (k / 4) * 6.4)
		plate = w.nest_spot(id, seat)
		var there: Array = w.nest_has(id).filter(func(p): return Vector2(p["at"].x - plate.x, p["at"].z - plate.z).length() < 1.0 and absf(p["at"].y - plate.y) < 3.0)
		if not there.is_empty():
			over = there[0]
			await d._stand(w.settle(w.nest_spot(id, seat + Vector3(0, 0, 2.2 if k < 4 else -2.2))))
			break
	if d._check("somebody hangs in their gallery", not over.is_empty()):
		game.player.look_at_point(plate + Vector3(0, 0.08, 0))
		d._check("one looks at the plate under %s" % over["name"], await d._until(func(): game.player.look_at_point(plate + Vector3(0, 0.08, 0)); return int(game.player.aimed.get("stand", 0)) != 0, 6.0))
		var prop: int = game.player.aimed.get("stand", 0)
		await d._press("alt")
		if d._check("and the right button opens the same page as on one's own", await d._until(d._shows.bind("stand"), 2.0)):
			d._check("with her name on it", int(w.stand_page(prop).get("who", 0)) == over["id"] and w.stand_page(prop)["theirs"])
			w.stand_dial(prop, "arms", 20.0)
			w.stand_dial(prop, "high", 0.3)
			d._check("its dials turn", w.stand_page(prop)["dials"].filter(func(q): return q["id"] == "arms")[0]["v"] == 20.0)
			var low: float = plate.y + 0.75
			d._check("and it does what they say", await d._until(func(): return w.feet_of(over["id"]).y < low, 6.0))
			d._check("a key lets her down", await d._click("down") and await d._until(func(): return int(w.stand_page(prop).get("who", 0)) == 0, 2.0))
		game.shut_all()
	await d._stand(from)
	w.nest_lets_you_be(false)
