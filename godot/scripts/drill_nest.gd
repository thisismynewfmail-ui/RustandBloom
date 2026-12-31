extends RefCounted
## The part of the self-test (`drill.gd`) that is about whatever has hold of somebody who was born, and about whoever does that for a living:
## `drill=plate` (the display stand: set down, somebody on it out of a capsule, its dials, down again, and into the bag).

var d: Node  # `drill.gd`
var game: Node


func _init(drill: Node) -> void:
	d = drill
	game = drill.game


func parts() -> Array[Callable]:
	return [_plate]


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
	await d._stand(at + Vector3(0.0, 0.0, 2.6))
	d._check("one looks at the plate", await _eyes_on(prop, at))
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
