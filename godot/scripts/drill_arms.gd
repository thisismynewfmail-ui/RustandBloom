extends RefCounted
## The part of the self-test (`drill.gd`) that is about weapons: `drill=arms`, `drill=bench`, `drill=blaze`. It uses the hands
## and the eyes of whoever does the rest.

var d: Node  # `drill.gd`
var game: Node


func _init(drill: Node) -> void:
	d = drill
	game = drill.game


func parts() -> Array[Callable]:
	return [_bench, _arms, _blaze]


# ------------------------------------------------------------- in the hand

## A weapon: in the hand, let off, loaded, thrown down, looked at where it lies, left there, and picked up again.
func _arms() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	var hud: Hud = game.hud
	await d._outside()
	var at: int = d._slot("shock stick")
	if at < 0:
		at = w.slots("me").find_custom(func(s): return s is Dictionary and s.get("sign", "") == "bolt")
	await d._press("slot%d" % (at + 1))
	d._check("the shock stick is on the belt, and comes to hand", at in range(9) and await d._until(func(): return p.hold.get("arm", false) and p.hold.get("cross", "") == "prod", 3.0))
	d._check("whose work it is stands over the belt, and what the keys do with it", await d._until(func(): return hud.arms.plate.visible and hud.arms.keys(hud.arms.hand()).size() == 4, 1.0))
	d._check("it hums when the button is held down", await _held_down("attack", func(): return p.hold.get("charge", 0.0) > 0.5))
	await d._press("stow")
	d._check("%s puts it away" % Prefs.hint("stow"), await d._until(func(): return not p.hold.get("arm", false), 2.0))
	await d._press("stow")
	d._check("and takes it out again", await d._until(func(): return p.hold.get("cross", "") == "prod", 3.0))
	# a blow at a thing comes to what it would come to without a weapon, and one is told of it as well
	if await d._open_ground() and await d._take("vase of flowers"):
		await d._press("alt")
		d._check("what one has changed to is in the hand at once, whatever weapon is still on its way down", await d._until(func(): return not d._has("vase of flowers"), 1.5))
		await _out("sword")
		if d._check("there is room for a vase", await d._sight("vase of flowers")):
			await d._press("attack")
			d._check("it goes to pieces under a sword, and one is told so", await d._until(func(): return hud.notes.rows.any(func(q): return "to pieces" in q["text"]), 3.0))
		await d._take("sword")
		await d._press("drop")
	# a rifle in particular, and what goes into it
	var l: Dictionary = w.arm_lists()
	var it: Dictionary = w.arm_roll({"class": Array(l["class"]).find("rifle"), "maker": 0, "grade": 4, "load": 0}, 11)
	if not d._check("somebody makes rifles: %s" % it.get("name", "nobody"), it.has("tone")):
		return
	d._check("its card says what it does", ArmsCard.about(it, w).get("stats", []).size() > 6 and ArmsCard.card(null, Vector2.ZERO, it, w) > 300.0)
	d._check("and there is a picture of it", await d._until(func(): return w.arm_picture(it["look"], 344, 100) != null and w.arm_icon(it["look"], 50) != null, 5.0))
	w.arm_gain(it["look"])
	if not d._check("it goes onto the belt, and into the hand", await d._take(it["name"]) and await d._until(func(): return p.hold.get("gun", false) and int(p.hold.get("look", 0)) == it["look"], 3.0)):
		return
	var place: int = d._slot(it["name"])
	d._check("the console says what is in it, and has a card of it", await d._until(func(): return hud.arms.left(hud.arms.hand()) == it["room"] and d._stands("held"), 2.0))
	d._check("the right button brings it up to the eye", await _held_down("alt", func(): return p.hold.get("raised", false) and hud.scoped))
	var was: int = p.hold["load"]
	p.pitch = 0.5
	d._check("the left one lets it off (%d in it)" % was, await _held_down("attack", func(): return p.hold["load"] < was))
	await d._wait(1.6)
	await d._press("shape")
	d._check("%s loads it" % Prefs.hint("shape"), await d._until(func(): return p.hold["load"] == was, 9.0))
	# down with it
	if not d._check("there is a bit of ground to put it on", await d._open_ground()):
		return
	await d._press("drop")
	await d._wait(1.4)
	d._check("thrown away, it is out of the hand", not p.hold.get("arm", false) and not d._has(it["name"]))
	var seen := 0
	for i in 40:
		var v = w.loose_things()
		seen += int(v == null or v.any(func(t): return t.get("look", 0) == it["look"]))
		await game.get_tree().process_frame
	d._check("and lies there without going away (%d of 40 looks)" % seen, seen == 40)
	# (whoever comes by and could use one takes it along: so everything stands still while it is looked at)
	w.garden(true)
	d._check("one can look at it", await _behold(it) and p.aimed.get("item", {}).get("look", 0) == it["look"])
	d._check("and the card of it lies beside it", await d._until(func(): return hud.arms.leaf.visible, 2.0))
	await d._press("slot%d" % (at + 1))
	await _fits()
	await d._press("slot%d" % (place + 1))
	w.garden(false)
	await d._press("forward", 0.5)
	await d._wait(1.5)
	d._check("one walks over it, and nobody has it without bending down for it", not d._has(it["name"]))
	await d._press("back", 0.6)
	w.garden(true)
	var there := await _behold(it)
	var what := "%s, looking at %s" % ["it is in sight" if there else "it is not in sight", p.aimed]
	await d._press("use")
	if not d._check("until %s picks it up" % Prefs.hint("use"), await d._until(func(): return d._has(it["name"]), 1.5)):
		d._because("%s; it lies at %s, and one stands at %s" % [what, (await _lying(it)).map(func(t): return t["at"]), w.player_spot()])
	w.garden(false)
	# put in order, it is still that one, with what is in it
	var other: Dictionary = w.arm_roll({"class": Array(l["class"]).find("rifle"), "maker": 0, "grade": 2, "load": 0}, 12)
	w.arm_gain(other["look"])
	place = d._slot(it["name"])
	w.move_item("me", place, "me", 30, 1)
	w.tidy()
	var mine: Array = w.slots("me").filter(func(s): return s is Dictionary and s.get("look", 0) in [it["look"], other["look"]])
	d._check("two rifles in the bag that is put in order are two rifles still", mine.size() == 2 and mine.all(func(s): return s["n"] == 1 and s["load"] == s["room"]))
	# seen from behind, whoever puts an eye to a glass looks out of that eye all the same
	var long: Dictionary = w.arm_roll({"class": Array(l["class"]).find("long rifle"), "maker": Array(l["maker"]).find("Union Arms"), "grade": 5, "load": 0}, 3)
	w.arm_gain(long["look"])
	p.third = 1
	d._check("a long rifle comes to hand, seen from behind", await _out(long["name"]))
	d._check("and through the glass on it one looks out of one's own eyes", await _held_down("alt", func(): return p._raise > 0.9 and p._trig["glass"] > 1.0 and p.cam.global_position.distance_to(p.move["eye"]) < 0.4))
	p.third = 0
	# (and out of the way of whatever comes after)
	for s: Dictionary in [it, other, long]:
		await d._take(s["name"])
		await d._press("drop")
	await d._press("slot1")
	await d._wait(0.6)


## Take a weapon in hand, and wait until it is there.
func _out(called: String) -> bool:
	var p: Player = game.player
	return await d._take(called) and await d._until(func(): return p.hold.get("arm", false) and int(p.hold.get("look", 0)) == p._held().get("look", -1) and not p.hold.get("busy", false), 4.0)


## Where it lies, if it does.
func _lying(it: Dictionary) -> Array:
	var v = null
	while v == null:
		# (the simulation may be in the middle of a thought)
		await game.get_tree().process_frame
		v = game.world.loose_things()
	return v.filter(func(t): return t.get("look", 0) == it["look"])


## Turn to where it lies, and go up to it if it has slid too far away to see what it is.
func _behold(it: Dictionary) -> bool:
	var w: BloomWorld = game.world
	var p: Player = game.player
	for go in 5:
		var v := await _lying(it)
		if v.is_empty():
			# (somebody has been quicker. Here is another just like it)
			w.arm_lay(it["look"], w.settle(w.player_spot() + p.look_dir() * Vector3(1.8, 0, 1.8) + Vector3(0, 0.4, 0)))
			await d._wait(0.5)
			continue
		p.look_at_point(v[0]["at"])
		if await d._sight(it["name"]):
			return true
		await d._press("forward", 0.35)
	return false


## On windows of several shapes: what stands on the page because of weapons lies over nothing else that stands there, and
## none of it is cut off. (With a screen, the window is left as it is.)
func _fits() -> void:
	var hud: Hud = game.hud
	var was: Vector2i = game.get_window().size
	for s: Vector2i in [Vector2i(1280, 720), Vector2i(1600, 900), Vector2i(2560, 1080)] if DisplayServer.get_name() == "headless" else [was]:
		game.get_window().size = s
		var there := func() -> bool:
			# (its name does not stand there for long)
			hud.arms._named = ArmsHud.NAMED * 0.5
			hud.arms._taught = ArmsHud.TAUGHT
			return hud.arms.solid().size() == 3 and hud._seen_t == 1.0
		var ok: bool = await d._until(there, 4.0)
		await d._wait(0.3)
		var mine: Array = hud.arms.solid()
		var over := []
		for r: Rect2 in mine:
			over += hud._solid().filter(func(q: Rect2): return not q in mine and q.has_area() and q.intersects(r))
			if not Rect2(Vector2.ZERO, hud.size).encloses(r):
				over.append(r)
		if not d._check("a name, its keys and a card have room on a page of %d by %d" % [s.x, s.y], ok and over.is_empty()):
			d._because("%s, over %s, of %s" % [mine, over, hud.size])
	game.get_window().size = was
	await d._wait(0.3)


## Hold a button down until something comes of it, or does not.
func _held_down(a: String, f: Callable, secs := 2.5) -> bool:
	d._key(a, true)
	var ok: bool = await d._until(f, secs)
	d._key(a, false)
	await d._wait(0.3)
	return ok


# ------------------------------------------------------------- from above

## The overseer's tool for weapons, and what is told of them on the page about somebody.
func _bench() -> void:
	var w: BloomWorld = game.world
	var id: int = await d._find()
	game.open("admin", {"id": id})
	await d._until(func(): return game.screen != null and game.screen.age > 0.3, 2.0)
	var s: Screen = game.screen
	await d._click("toolarms")
	await d._wait(0.3)
	var b: ArmsBench = s.bench
	d._check("the weapons have a page of their own, with %d to choose from" % b.rack.size(), s.tool == "arms" and b.rack.size() > 10 and b.piece.has("tone"))
	for q: Array in [["class", "rifle"], ["maker", "Cinderlock Works"], ["grade", "fine"], ["load", "any"]]:
		await d._click("arm " + q[0])
		await d._click("drop:arm %s:%d" % [q[0], mini(Array(b.lists[q[0]]).find(q[1]), 9)])
		b.ask(Array(b.lists[q[0]]).find(q[1]), q[0])
	var about: String = ArmsCard.about(b.piece, w).get("about", "")
	d._check("one can choose sort, maker and grade: %s, %s" % [b.piece.get("name", "nothing"), about], about.begins_with("fine rifle") and "Cinderlock" in about)
	await d._click("another")
	d._check("another one is another one", b.piece.has("tone"))
	await d._mouse(_spot(s, "rack/2"))
	d._check("and one from the rack can be taken onto the bench", await d._until(func(): return b.piece["look"] == b.rack[2]["look"], 1.0))
	await d._click("hand")
	d._check("and put into somebody's hands", await d._until(func(): return int(w.person(id).get("arm", 0)) == b.piece["look"], 3.0))
	var n: int = w.slots("me").filter(func(x): return x is Dictionary).size()
	await d._click("gain")
	d._check("or into one's own bag", w.slots("me").filter(func(x): return x is Dictionary).size() > n and w.slots("me").any(func(x): return x is Dictionary and x.get("look", 0) == b.piece["look"]))
	await d._click("spread")
	await d._wait(0.5)
	var v = w.loose_things()
	d._check("or all of them laid out on the ground", v == null or v.filter(func(t): return t.has("look")).size() >= b.rack.size())
	# (one's body is where it was, and the eye is a good way off)
	s.focus = w.settle(w.player_spot() + Vector3(70, 0.5, 0))
	await d._wait(0.3)
	await d._click("spread")
	var far := func() -> bool:
		var q = w.loose_things()
		return q != null and q.filter(func(t): return t["at"].distance_to(s.focus) < 12.0).size() >= b.rack.size() / 2
	d._check("and seen there, however far that is from where one stands", await d._until(far, 3.0))
	var some: Array = b.called("verrier pistol")
	d._check("typed words find them as well (%s)" % ", ".join(some.map(func(x): return x["name"])), some.size() == 1 and "Verrier" in ArmsCard.about(some[0], w).get("about", ""))
	game.shut_all()
	await d._wait(0.3)
	game.open("person", {"id": id, "tab": 5, "above": true})
	await d._until(func(): return game.screen != null and game.screen.age > 0.3, 2.0)
	await d._click("with1")
	await d._wait(0.2)
	d._check("the page about them says what they could work, and what they carry", game.screen.leaf == 1 and game.screen._hot.any(func(h): return h[1] == "arm0"))
	game.shut_all()
	await d._wait(0.4)


## The middle of whatever is called that on a window.
static func _spot(s: Screen, k: String) -> Vector2:
	for h: Array in s._hot:
		if h[1] == k:
			return h[0].get_center()
	return Vector2(-1, -1)


# ------------------------------------------------------------- what they do to the air

## Everything that weapons do to the air, to walls and to people, all of it at once and in front of one: whatever is
## missing from it says so, and it may not cost much.
func _blaze() -> void:
	var w: BloomWorld = game.world
	var b = game.fx.blaze
	var air: BloomBlaze = b.air
	var at: Vector3 = game.player.cam.global_position + game.player.look_dir() * Vector3(3, 0, 3)
	var how: Dictionary = b.How
	var ground := int(air.under(w, at).x)
	for k in b.Mixes.ALL:
		b._toss(k, at, Vector3.UP, Color.SKY_BLUE, 1.0, 0, ground)
	await d._wait(0.15)
	var n: Dictionary = air.count()
	d._check("a hundred mixtures are thrown (%d grains, %d puffs, %d plates)" % [n["grains"], n["puffs"], n["plates"]], n["grains"] > 200 and n["puffs"] > 200)
	# (all of them on one block, for nobody knows what else there is round it; and away from whatever has been laid out
	# there by now)
	game.world.player_at(w.settle(w.player_spot() + Vector3(9.0, 0.5, 9.0)))
	await d._outside()
	var solid := false
	for go in 8:
		solid = await d._open_ground()
		var under: AABB = game.player.aimed.get("box", AABB())
		# (nothing leaves a mark on water, nor on the leaves of a tree)
		if solid and not BloomBlaze.made_of(int(air.under(w, under.position + under.size * Vector3(0.5, 1.0, 0.5)).x)) in ["water", "leaves"]:
			break
		solid = false
		game.player.yaw += 0.9
		if go % 3 == 2:
			await d._press("forward", 0.8)
	d._check("there is a block to leave marks on (%s)" % d._at(), solid)
	var box: AABB = game.player.aimed.get("box", AABB(at, Vector3.ONE))
	var top := box.position + box.size * Vector3(0.5, 1.0, 0.5)
	for h in how.values():
		b.take({"kind": "scar", "at": top + Vector3((h % 5) * 0.1 - 0.2, 0, (h / 5) * 0.1 - 0.2), "normal": Vector3.UP, "on": int(air.under(w, top).x), "how": h, "size": 0.7})
		b.take({"kind": "strike", "who": 0, "part": "chest", "dir": Vector3.FORWARD, "force": 0.5, "how": h, "at": at})
		b.take({"kind": "hurt", "part": "chest", "force": 0.3, "how": h})
	await d._wait(0.4)
	if not d._check("and leave their marks (%d pieces)" % air.count()["scars"], air.count()["scars"] > 10):
		d._because("on %s, at %s" % [game.player.aimed, top])
	b.take({"kind": "burst", "at": at, "how": how["BLAST"], "size": 3.0})
	b.air.leap(PackedVector3Array([at, at + Vector3(2, 0, 0), at + Vector3(2, 0, 2)]), 0, Color.SKY_BLUE, 1.0, 0.4)
	await d._wait(0.2)
	d._check("current goes from one to the next (%d bolts)" % air.count()["bolts"], air.count()["bolts"] > 0)
	await d._wait(1.5)
	d._check("and all of it is done in %.2f ms a frame" % air.count()["ms"], air.count()["ms"] < 4.0)
	# in the middle of a sentence
	var id := 0
	for go in 3:
		id = await d._find()
		await d._up_to(id)
		if d._sees(id):
			break
	game.hud.said({"who": id, "to": 0, "name": "", "text": "This is a long sentence, and nobody will ever hear the end of it.", "secs": 6.0, "at": w.head_of(id), "loud": 1.0})
	var words := func() -> String: return "".join(game.hud._bubbles.filter(func(l): return l["who"] == id and Hud._so_far(l) > 8).map(func(l): return l["text"]))
	var began: bool = await d._until(func(): return words.call() != "", 3.0)
	b.take({"kind": "strike", "who": id, "part": "chest", "dir": Vector3.FORWARD, "force": 0.3, "how": how["CLUB"], "at": w.head_of(id)})
	var so: String = words.call()
	d._check("whoever is struck in the middle of a sentence gets no further with it (%s)" % so, began and so.length() < 60 and so.ends_with("-"))
