extends RefCounted
## The part of the self-test (`drill.gd`) that is about the page with everything there is, in the bag in creative mode:
## `drill=plenty`. It uses the hands and the eyes of whoever does the rest.

var d: Node  # `drill.gd`
var game: Node
var _bag := []  # as it was before


func _init(drill: Node) -> void:
	d = drill
	game = drill.game


func parts() -> Array[Callable]:
	return [_plenty]


func _plenty() -> void:
	var w: BloomWorld = game.world
	_bag = w.slots("me")
	await d._press("bag")
	await d._until(d._shows.bind("bag"), 2.0)
	d._check("there is no page with everything on it out of creative mode", game.screen.all == null and game.screen.page != game.screen.ALL)
	var none: Dictionary = w.plenty_take(w.plenty_laid({"sort": 0})["things"][0]["laid"], 0, -1)
	d._check("nor is any of it to be had (%s)" % none["word"], none["at"] == -1 and none["word"] != "")
	# switched on while the bag is open, it is there; as it is when one opens the bag
	game.creative(true)
	d._check("creative mode puts it into the bag that is open", await d._until(func(): return game.screen.all != null and game.screen.page == game.screen.ALL, 1.0))
	await d._press("bag")
	await d._press("bag")
	var s: Screen = game.screen
	if not d._check("and it is the first page whenever one opens it", await d._until(func(): return d._shows("bag") and s.all != null and s.page == s.ALL, 2.0)):
		return
	var all: Plenty = s.all
	# ---- every page
	var n := 0
	var bare := []
	for i in all.sorts.size():
		await d._click("sort%d" % i)
		n += all.things.size()
		if all.things.is_empty() or all.at != i:
			bare.append(all.sorts[i]["name"])
		if all.things.size() > Plenty.COLS * 6:
			d._because("%s has %d places on it: more than one sees at once" % [all.sorts[i]["name"], all.things.size()])
	d._check("%d sorts of things have %d places between them %s" % [all.sorts.size(), n, bare], bare.is_empty() and n > 500)
	d._check("there are pictures of what lies there", await d._until(func(): return all.things.all(func(t): return UI.pic(t, w, 40.0) != null), 20.0))
	# ---- and every drawer there is
	var drawers := 0
	var longest := [0.0, ""]
	bare = []
	for i in all.sorts.size():
		for t: Dictionary in w.plenty_laid({"sort": i})["things"].filter(func(q): return q.has("deep")):
			var from := Time.get_ticks_usec()
			var v: Dictionary = w.plenty_laid({"sort": t["sort"], "row": t["row"], "ask": t["ask"], "seed": 7})
			var took := (Time.get_ticks_usec() - from) * 0.001
			if took > longest[0]:
				longest = [took, t["called"]]
			drawers += 1
			if v["things"].size() < 2:
				bare.append(t["called"])
		await d.get_tree().process_frame
	d._check("behind %d folded corners there is something to choose from %s" % [drawers, bare], bare.is_empty() and drawers > 200)
	d._because("(what takes longest to lay out is \"%s\": %.1f ms)" % [longest[1], longest[0]])
	# ---- having it
	await _empty()
	await _turn("Timber")
	var plank := _find("hay bale")
	await d._click("all:%d" % plank)
	d._check("a press is a whole stack of it", _amount("hay bale") == 64)
	await _other("all:%d" % plank)
	d._check("the other button is one more", _amount("hay bale") == 65)
	await _drag("all:%d" % _find("bookshelf"), "me/20")
	d._check("dragged, it is where one lets go of it", _name(20) == "bookshelf" and s.held.is_empty())
	await _drag("all:%d" % _find("bamboo"), "sort3")
	d._check("let go over nothing, it was only a thought", _amount("bamboo") == 0 and s.held.is_empty() and all.at == _sort("Timber"))
	await _point("all:%d" % _find("bamboo"))
	await d._press("slot9")
	d._check("a number puts it there on the belt", _name(8) == "bamboo")
	await _drag("me/20", "back/plenty")
	d._check("what is dragged back is gone", _amount("bookshelf") == 0 and s.held.is_empty())
	# ---- and what there is more than one way of
	await _turn("Weapons")
	await d._click("all:%d" % _find("pistols"))
	d._check("behind the pistols there is one from every maker", all.row >= 0 and all.things.size() >= 8 and all.lists.size() == 3 and all.things.all(func(t): return t.has("tone") and not t.has("deep")))
	all.want(1, all.lists[0])
	await d._wait(0.2)
	var it: Dictionary = all.things[2]
	await d._click("all:2")
	d._check("and it is that very one that one has: %s" % it["name"], w.slots("me").any(func(q): return q is Dictionary and q.get("look", 0) == it["look"]))
	d._check("with something to feed it with", _amount("cartridge") > 0)
	var was := all.things.map(func(t): return t["laid"])
	await d._click("plenty deal")
	d._check("one can have others laid out", all.things.map(func(t): return t["laid"]) != was)
	await d._click("plenty up")
	d._check("and go back to the page", all.row < 0 and all.at == _sort("Weapons"))
	await _turn("Clothing")
	await d._click("all:%d" % _find("Hats"))
	var hat: int = all.things.find_custom(func(t): return t["name"].ends_with("straw hat"))
	await _drag("all:%d" % hat, "worn/Hat")
	d._check("a hat that is dragged onto one's head is on it", w.person(1)["wear"].any(func(q): return q["slot"] == "Hat" and q["item"]["name"].ends_with("straw hat")))
	await _turn("Androids")
	await d._click("all:%d" % _find("left arms"))
	d._check("arms are asked for by class, and then by model", all.lists.size() == 3 and all.lists[0]["any"] == "Any class")
	all.want(1, all.lists[0])
	d._check("(%d models of that class)" % (all.lists[1]["of"].size()), all.lists.size() == 4 and all.lists[1]["any"] == "Any model")
	await d._wait(0.2)
	await _other("all:0")
	d._check("and an arm can be had", w.slots("me").any(func(q): return q is Dictionary and q.get("part", false)))
	# ---- a chair as others make it, set down as it was laid out
	await _turn("Furniture")
	await d._click("all:%d" % _find("Chairs"))
	var by: Dictionary = all.lists[1]
	all.want(by["of"].size(), by)
	await d._wait(0.2)
	it = all.things[0]
	await d._click("all:0")
	var mine: Array = w.slots("me").filter(func(q): return q is Dictionary and q["name"] == it["name"])
	d._check("a chair of %s is one of theirs in the bag as well" % by["of"][-1][1], mine.size() == 1 and mine[0]["look"] == it["look"] and it["look"] != 0)
	# ---- a flower, which is bred and not made, and a tree
	await _turn("Plants")
	await d._click("all:%d" % _find("flower seed"))
	d._check("there are flowers in %d colours" % (all.lists[0]["of"].size() if all.lists.size() == 3 else 0), all.lists.size() == 3 and all.lists[0]["any"] == "Any colour" and all.things.size() >= all.lists[0]["of"].size())
	it = all.things[-1]
	await d._click("all:%d" % (all.things.size() - 1))
	d._check("a packet of seed is seed of that very flower: %s" % it["info"], w.slots("me").any(func(q): return q is Dictionary and q["name"] == "flower seed" and q["info"] == it["info"] and q["look"] != 0))
	await _turn("Plants")
	await d._click("all:%d" % _find("sapling"))
	d._check("and there is a sapling of every tree", all.things.size() == 7 and all.things.any(func(t): return t["info"] == "Cherry sapling"))
	# ---- by its name
	all.seek("cinderlock rifle")
	await d._wait(0.2)
	d._check("a rifle of a certain maker is found by saying so", all.things.size() > 0 and all.things[0]["called"].contains("rifles"))
	all.seek("cherry tree")
	d._check("and a tree by what somebody else might call it", all.things.size() > 0 and all.things[0]["info"] == "Cherry sapling")
	all.seek("no such thing at all")
	d._check("and what there is not is not", all.things.is_empty())
	all.seek("")
	d._check("everything it could be has a name and a place", all.things.size() > 0)
	# ---- a full bag; and out of creative mode it is all over
	for i in 40:
		w.plenty_take(all.things[0]["laid"], 0, -1)
	game.hud.notes.rows.clear()
	d._check("there is no room left in the bag", w.slots("me").all(func(q): return q is Dictionary))
	await _turn("Tools")
	await d._click("all:0")
	d._check("a full bag takes nothing more, and one is told", await d._until(func(): return game.hud.notes.rows.any(func(q): return "full" in q["text"]), 1.0))
	game.creative(false)
	d._check("and without creative mode the page is gone", await d._until(func(): return s.all == null and s.page != s.ALL, 1.0))
	await d._press("bag")
	await _empty()
	d._check("and the bag is as it was", w.slots("me").map(func(q): return [q["id"], q["n"]] if q is Dictionary else null) == _bag.map(func(q): return [q["id"], q["n"]] if q is Dictionary else null))
	await _chest()


## A chest that is open comes first, and everything there is is one press away: out of there into the bag, and out of the bag into the chest.
func _chest() -> void:
	var w: BloomWorld = game.world
	await d._outside()
	game.creative(true)
	if not d._check("there is room for a chest", await d._set_down("chest")):
		return
	await d._press("use")
	if not d._check("%s opens it, and it is the chest one sees" % Prefs.hint("use"), await d._until(func(): return d._shows("bag") and game.screen.box != null and game.screen.page != game.screen.ALL, 2.0)):
		return
	var s: Screen = game.screen
	d._check("there is a key to everything there is", await d._click("plenty") and await d._until(func(): return s.page == s.ALL, 1.0))
	await _turn("Timber")
	await d._click("all:%d" % _find("bamboo"))
	d._check("what one takes from there is in the bag", _amount("bamboo") == 64)
	await d._click("page0")
	d._check("and a key back to the chest", await d._until(func(): return s.page != s.ALL and d._lit("plenty"), 1.0))
	await d._press("bag")
	w.erase()
	# ---- and at a till there is something to be made for once
	d._check("nobody asks for a trade at a till", _id("till") > 0 and w.recipes(_id("till")).size() > 100)
	await _empty()
	game.creative(false)
	d._check("out of creative mode nothing is made there", w.recipes(_id("till")).is_empty())


## Nothing in the bag but what has been in it all along.
func _empty() -> void:
	d._make_room(_bag)
	game.world.creative(game.hud.me.get("creative", false))
	await d._wait(0.3)


## The number of a thing, by its name.
func _id(name: String) -> int:
	for t: Dictionary in game.world.plenty_laid({"find": name})["things"]:
		if t["name"] == name:
			return t["id"]
	return -1


func _sort(name: String) -> int:
	return game.screen.all.sorts.find_custom(func(q): return q["name"] == name)


func _turn(name: String) -> void:
	await d._click("sort%d" % _sort(name))


func _find(name: String) -> int:
	var all: Plenty = game.screen.all
	return all.things.find_custom(func(t): return t.get("called", t["name"]) == name)


func _amount(name: String) -> int:
	return game.world.slots("me").reduce(func(n, q): return n + (q["n"] if q is Dictionary and q["name"] == name else 0), 0)


func _name(i: int) -> String:
	var q = game.world.slots("me")[i]
	return q["name"] if q is Dictionary else ""


## The other button.
func _other(id: String) -> void:
	await _point(id)
	for down: bool in [true, false]:
		var e := InputEventMouseButton.new()
		e.button_index = MOUSE_BUTTON_RIGHT
		e.pressed = down
		e.position = game.screen.pointer
		game.screen._gui_input(e)
	await d._wait(0.15)
	game.screen.pointer = Vector2.INF


func _point(id: String) -> void:
	var s: Screen = game.screen
	for h: Array in s._hot:
		if h[1] == id:
			s.pointer = h[0].get_center()
	await d._wait(0.15)


## From one place to another with the button down.
func _drag(from: String, to: String) -> void:
	var s: Screen = game.screen
	await _point(from)
	for down: bool in [true, false]:
		var e := InputEventMouseButton.new()
		e.button_index = MOUSE_BUTTON_LEFT
		e.pressed = down
		e.position = s.pointer
		s._gui_input(e)
		if down:
			s.pointer += Vector2(14, 14)
			await d._wait(0.1)
			await _point(to)
	await d._wait(0.2)
	s.pointer = Vector2.INF
