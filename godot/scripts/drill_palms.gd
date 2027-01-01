extends RefCounted
## The part of the self-test (`drill.gd`) that is about whoever is between one's own hands, and about pieces of people:
## `drill=palms` (somebody who is only a head: taken up, talked to, put down, put away, kicked and thrown), `drill=limbs` (a part
## in the hand, on the ground, and on somebody who lacks it), `drill=pegs` (one that hangs on a rack) and `drill=heads_up` (a crowd of
## heads, and what they cost). It uses the hands and the eyes of whoever does the rest, and sets down itself whomever it needs.

var d: Node  # `drill.gd`
var game: Node


func _init(drill: Node) -> void:
	d = drill
	game = drill.game


func parts() -> Array[Callable]:
	return [_palms, _limbs, _pegs, _heads_up]


## One set down a step ahead, where there is nothing else: only a head, unless `lose` says otherwise.
func _one(o: Dictionary, off := 1.5) -> int:
	var w: BloomWorld = game.world
	if not o.has("lose"):
		o["lose"] = "torso"
	o["yaw"] = rad_to_deg(game.player.yaw) + 180.0
	var ahead: Vector3 = (game.player.look_dir() * Vector3(1, 0, 1)).normalized()
	var id: int = w.show_droid(o, w.settle(w.player_spot() + ahead * off + Vector3(0, 0.4, 0)))
	await d._until(func(): return w.head_of(id) != Vector3.ZERO, 15.0)
	await d._wait(0.4)
	return id


func _eyes_on(id: int) -> bool:
	for go in 10:
		game.player.look_at_point(game.world.face_of(id))
		if await d._until(func(): return int(game.player.aimed.get("id", 0)) == id, 0.4):
			return true
	d._because(d._view(id))
	return false


func _bears(id: int) -> bool:
	return game.player.bears() == id


## With nothing in the hand, and somewhere where there is room.
func _empty_handed() -> void:
	var w: BloomWorld = game.world
	await d._outside()
	await d._open_ground()
	var v: Array = w.slots("me").slice(0, 9)
	var free: int = v.find(null)
	if free < 0:
		free = 8
		w.move_item("me", 8, "me", 35, 999)
	await d._press("slot%d" % (free + 1))


func _palms() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	var hud: Hud = game.hud
	await _empty_handed()
	var id: int = await _one({"class": "nandroid", "model": "0"})
	if not d._check("somebody lies there who is only a head: %s" % w.person(id).get("name", "nobody"), id > 1 and await _eyes_on(id)):
		return
	d._check("the box round it is no larger than a head", p.aimed.has("corners") and AABB(p.aimed["corners"][0], Vector3.ZERO).expand(p.aimed["corners"][7]).size.length() < 1.1)
	d._check("the strip says what each button would do", p.aimed["lift"] and p.aimed["kick"] and await d._until(func(): return "pick it up" in hud._says[2] and "kick it" in hud._says[2] and "talk" in hud._says[2], 1.0))
	await d._press("alt")
	d._check("%s opens it: what it is made of, and what it carries" % Prefs.hint("alt"), await d._until(d._shows.bind("droid"), 2.0) and game.screen.id == id)
	d._check("and there is a key to pick it up with", await d._click("lift") and await d._until(_bears.bind(id), 2.0) and await d._until(func(): return not game.busy(), 1.0))
	var at: int = hud.me.get("slot", -1)
	d._check("its ticket is in the place on the belt that is chosen", await d._until(func(): return hud.me["belt"][hud.me["slot"]] is Dictionary and hud.me["belt"][hud.me["slot"]].get("soul", 0) == id, 1.0))
	at = hud.me["slot"]
	# it is where one sees it, before one and in reach, and looks at one
	var before := func() -> bool:
		var f: Vector3 = p.cam.to_local(w.face_of(id))
		return f.z < -0.3 and f.z > -1.3 and absf(f.x) < 0.25 and f.y > -0.8 and f.y < 0.3
	d._check("it is before one's eyes (%s)" % p.cam.to_local(w.face_of(id)).snapped(Vector3.ONE * 0.01), await d._until(before, 2.0))
	p.pitch = 0.0
	p.yaw += 1.2
	await d._press("forward", 0.7)
	d._check("and comes along wherever one goes and turns", before.call())
	# (one has somebody in one's hands so as to look at them, and to be looked at: over the belt, and under whatever one is walking towards)
	await d._wait(0.8)
	var eyes := func() -> Vector2: return p.cam.unproject_position(w.face_of(id)) / hud.get_viewport().get_visible_rect().size
	var low: float = 1.0 - 81.0 / hud.size.y
	d._check("one sees their face, over the belt and under the way ahead (%s of the page)" % eyes.call().snapped(Vector2.ONE * 0.01), await d._until(func(): return absf(eyes.call().x - 0.5) < 0.06 and eyes.call().y > 0.6 and eyes.call().y < low - 0.03, 2.0))
	d._check("nobody points at whoever they are holding", int(p.aimed.get("id", 0)) != id)
	# ---- talked to, from where it is
	p.pitch = 0.6
	await d._wait(0.3)
	d._check("the belt says that it can be talked to", hud._good_for().any(func(b): return String(b[1]).begins_with("talk to")))
	await d._press("use")
	d._check("%s talks to it" % Prefs.hint("use"), await d._until(d._shows.bind("meet"), 2.0) and game.screen.id == id)
	await d._wait(1.0)
	d._check("face to face, and the hands do not go down", p._low_hands < 0.05 and before.call())
	game.shut_all()
	await d._wait(0.4)
	# ---- away with it, and out again: there is one of it all the while, and it can be seen again
	var other := (at + 1) % 9
	await d._press("slot%d" % (other + 1))
	d._check("another place on the belt, and it is in the bag", await d._until(func(): return _bears(0) and w.head_of(id) == Vector3.ZERO, 2.0))
	await d._press("slot%d" % (at + 1))
	d._check("and its own, and there it is again", await d._until(func(): return _bears(id), 2.0) and await d._until(func(): return w.head_of(id) != Vector3.ZERO, 8.0))
	d._check("there is one ticket for it and no more", w.slots("me").filter(func(s): return s is Dictionary and s.get("soul", 0) == id).size() == 1)
	# ---- down
	await d._ground()
	d._check("the belt says where it would go", await d._until(func(): return p.aimed.get("hand", "") == "Put it down", 1.0))
	var spot: Vector3 = p.aimed["at"] if p.aimed.has("at") else w.player_spot()
	await d._press("alt")
	d._check("%s puts it down" % Prefs.hint("alt"), await d._until(func(): return _bears(0) and w.head_of(id) != Vector3.ZERO, 2.0))
	await d._wait(0.8)
	d._check("where one was looking (%.1f m from there)" % w.feet_of(id).distance_to(spot), w.feet_of(id).distance_to(w.player_spot()) < 3.6)
	d._check("and its ticket has gone with it", w.slots("me").all(func(s): return not s is Dictionary or s.get("soul", 0) != id))
	# ---- the boot, and not the fist
	if d._check("one can look at it there", await _eyes_on(id)):
		var was: Vector3 = w.feet_of(id)
		await d._press("attack")
		d._check("%s kicks it" % Prefs.hint("attack"), await d._until(func(): return w.feet_of(id).distance_to(was) > 0.5, 3.0))
		await d._wait(2.0)
	# ---- and thrown
	if w.show_lift(1, id) and d._check("it can be taken up again", await d._until(_bears.bind(id), 2.0)):
		p.pitch = 0.2
		var from: Vector3 = w.player_spot()
		await d._press("drop")
		d._check("%s throws it" % Prefs.hint("drop"), await d._until(func(): return _bears(0) and w.feet_of(id).distance_to(from) > 1.5, 4.0))
		await d._wait(1.5)
		d._check("and it is somebody still, and lies there", w.person(id).get("alive", false) and w.head_of(id) != Vector3.ZERO)
	w.tweak(id, "kill", 1.0)


func _limbs() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	await _empty_handed()
	var o := {"class": "labor", "model": "0", "seat": "left_arm", "grade": "3"}
	var it: Dictionary = BloomWorld.part_roll(o)
	if not d._check("a slot can say what it is: %s" % it.get("name", "nothing"), it.get("part", false) and it["grade"] == 3 and it["seat"] == "left_arm" and Array(it["goes"]) == ["left_arm", "right_arm"] and not it.has("tone")):
		return
	d._check("it has a picture, and a shape of its own", await d._until(func(): return BloomWorld.part_icon(it["look"], 64) != null and BloomWorld.part_mesh(it["look"]) != null, 20.0))
	w.show_gain(it["look"])
	d._check("it goes onto the belt, and into the hand", await d._take(it["name"]) and await d._until(func(): return p.hold.get("part", false), 2.0))
	await d._ground()
	await d._press("alt")
	var lies := func() -> Dictionary:
		var v = w.loose_things()
		return {} if v == null else v.reduce(func(a, q): return q if q.get("look", 0) == it["look"] else a, {})
	d._check("%s puts it down, and it lies there as what it is" % Prefs.hint("alt"), await d._until(func(): return lies.call().get("part", false) and not d._has(it["name"]), 3.0))
	d._check("drawn, and not a sign for it", await d._until(func(): return game.fx._loose.values().any(func(q): return q.get("look", 0) == it["look"] and q["node"] != null), 6.0))
	# ---- a body that lacks an arm
	var id: int = await _one({"class": "basic", "model": "0", "lose": "left_arm"}, 2.0)
	w.show_gain(it["look"])
	if d._check("there is somebody who has no left arm", await d._take(it["name"]) and w.person(id).get("alive", false)):
		for go in 8:
			p.look_at_point(w.head_of(id) - Vector3(0, 0.6, 0))
			if await d._until(func(): return int(p.aimed.get("id", 0)) == id and p.aimed.get("hand", "") != "", 0.5):
				break
		# (whose it is matters: one may not hang anything on somebody else's)
		d._check("the belt says what would become of it (%s)" % p.aimed.get("hand", ""), p.aimed.get("hand", "") in ["Fit it on", "Put it down"])
	w.tweak(id, "kill", 1.0)
	await d._take(it["name"])
	await d._press("drop")
	await d._wait(0.5)


## What hangs on the racks of the two houses is really there: one points at an arm and not at a rack, is told what it is, and has it.
func _pegs() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	var back: Vector3 = w.player_spot()
	var up := []
	for n in ["recycling centre", "reclamation yard", "android factory", "android works"]:
		var l: Dictionary = w.lot_near(n, -1)
		if l.is_empty():
			continue
		# (in the middle of a scrap works is the shaft, and whoever stands there is at the bottom of it a moment later: then from the door)
		for at: Vector3 in [l["mid"], l["entry"]]:
			w.player_at(w.settle(at))
			await d._until(w.player_ready, 20.0)
			if await d._until(func(): return w.parts_hung() > 0, 8.0):
				up = w.parts_up()
				break
		if not up.is_empty():
			break
	if not d._check("there are parts on the racks of somebody's house: %d" % up.size(), up.size() > 0):
		return
	await _empty_handed()
	var belt: Array = w.slots("me").slice(0, 9)
	await d._press("slot%d" % (maxi(belt.find(null), 0) + 1))
	# from whichever side one can get at it
	var it := {}
	for q: Dictionary in up:
		for k in 8:
			var at: Vector3 = w.settle(q["at"] + Vector3(sin(k * TAU / 8.0), 0.0, cos(k * TAU / 8.0)) * 1.3)
			if absf(at.y + 1.0 - q["at"].y) > 1.4:
				continue
			w.player_at(at)
			await d._wait(0.12)
			p.look_at_point(q["at"])
			if await d._until(func(): return p.aimed.get("item", {}).get("look", 0) == q["look"], 0.25):
				it = q
				break
		if not it.is_empty():
			break
	if d._check("one can point at one of them, and it is that and not the rack: %s" % p.aimed.get("name", "nothing"), not it.is_empty() and p.aimed["name"] == it["name"] and p.aimed.has("corners")):
		var verbs := Array(p.aimed["verbs"])
		var theirs := verbs.has("Steal")
		var hangs := func() -> bool: return w.parts_up().any(func(q): return q["look"] == it["look"])
		d._check("whoever takes it is told what that is (%s)" % ", ".join(verbs), theirs != verbs.has("Pick up") and (p.aimed["hand"] == "") == theirs)
		if theirs:
			await d._press("alt")
			await d._wait(0.3)
			d._check("nobody robs a shop with a slip of the wrong finger", hangs.call() and not d._has(it["name"]))
			game.shut_all()
			await d._until(func(): return p.aimed.get("item", {}).get("look", 0) == it["look"], 1.0)
			game.outcome(w.act(verbs.find("Steal")))
		else:
			await d._press("alt")
		d._check("it is in one's hand", await d._until(func(): return _in_hand(it["look"]), 2.0))
		# (there may be something else on its peg by now: a house has more than it has room to show)
		d._check("and it hangs there no more", await d._until(func(): return not hangs.call(), 4.0))
		await d._press("drop")
	game.shut_all()
	w.player_at(back)
	await d._until(w.player_ready, 12.0)


## Is that very one in the place on the belt that is chosen?
func _in_hand(look: int) -> bool:
	var it = game.hud.me["belt"][game.hud.me["slot"]]
	return it is Dictionary and it.get("look", 0) == look


func _heads_up() -> void:
	var w: BloomWorld = game.world
	await _empty_handed()
	var v := []
	var ahead: Vector3 = (game.player.look_dir() * Vector3(1, 0, 1)).normalized()
	var side := ahead.cross(Vector3.UP)
	# (what a frame takes when nothing else on the machine is in its way: the best of a few rounds)
	var spent := func() -> float:
		var best := INF
		for k in 8:
			var t := Time.get_ticks_usec()
			for i in 12:
				w.frame(0.016, game.player.cam.global_position)
			best = minf(best, (Time.get_ticks_usec() - t) * 0.001 / 12.0)
		return best
	await d._wait(2.0)
	var bare: float = spent.call()
	for i in 60:
		var at := w.player_spot() + ahead * (2.0 + (i / 10) * 0.6) + side * (i % 10 - 4.5) * 0.5
		v.append(w.show_droid({"class": ["basic", "fembot", "nandroid", "labor", "misc"][i % 5], "model": str(i % 20), "lose": "torso", "seed": str(i + 1)}, w.settle(at + Vector3(0, 0.4, 0))))
	var there := func() -> int: return v.filter(func(id): return w.head_of(id) != Vector3.ZERO).size()
	var seen: bool = await d._until(func(): return there.call() == v.size(), 60.0)
	d._check("sixty heads in one place, and every one of them can be seen (%d)" % there.call(), seen)
	await d._wait(2.0)
	var full: float = spent.call()
	d._check("they cost little: %.2f ms a frame, and %.2f without them" % [full, bare], full - bare < 4.0)
	for id: int in v:
		w.tweak(id, "kill", 1.0)
