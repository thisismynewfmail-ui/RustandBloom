extends Node
## Somebody with no idea what they are doing, let loose on the game for a while: walks,
## jumps, hits things, opens every page and presses whatever is there. Finds the errors
## nobody would think to look for.
##   godot --headless --path godot -- play soak=300 seed=5 culture=2

const PAGES := [
	["bag", {}], ["bag", {"mirror": true}], ["bag", {"bench": 245, "name": "oven"}], ["map", {}], ["market", {}], ["settings", {}], ["pause", {}], ["admin", {}], ["sleep", {}],
	["help", {}], ["say", {}], ["sleep", {"cell": 3.0}],
	["pages", {"page": "people"}], ["pages", {"page": "standing"}], ["pages", {"page": "party"}], ["pages", {"page": "phone"}], ["pages", {"page": "board"}], ["pages", {"page": "book", "title": "A test", "text": "Words. ", "seed": 7, "kind": 0}],
	["pages", {"page": "book", "title": "Ada to Tom", "text": "Tom,\n\nWords, and more of them.\n\nAda", "paper": "Letter", "sign": "letter"}], ["pages", {"page": "book", "title": "By Nell, eight", "text": "this is us", "paper": "Drawing", "sign": "heart"}],
	["pages", {"page": "book", "title": "Tom Marsh", "text": "Tom Marsh\n560 to 611\n\nMind the step.", "paper": "Gravestone", "sign": "skull"}],
	# (these want somebody, or somewhere: `_meant`)
	["droid", {}], ["droid", {"tab": 1}], ["droid", {"tab": 2}], ["works", {}], ["works", {"page": 1}], ["works", {"page": 2}], ["showroom", {}], ["works_intake", {}], ["works_store", {}], ["works_store", {"board": "heads"}], ["works_tally", {}], ["works_desk", {"st": "hang"}],
]
const WALKS := ["forward", "forward", "forward", "back", "left", "right"]
## Buttons that would end the test, leave the machine, or change how it is played for good.
const NOT := ["leave", "quit", "title", "dir", "bye", "x", "full", "fullscreen", "vsync", "delete", "url", "folder"]

var game: Node
var left := 60.0
var r := RandomNumberGenerator.new()
var _next := 0.0
var _hold := ""
var tally := {}
var _before := {}
var _back := 0
var _out := 0.0
var _plan := []  # things to do one after another: what, and how long to wait after it
var _was := [0, 0]  # who was on the chain, and how many in the capsules


func _ready() -> void:
	r.seed = int(game.args.get("soak_seed", "1"))
	_out = left - 30.0
	process_mode = Node.PROCESS_MODE_ALWAYS
	Prefs.quiet = true


func note(k: String) -> void:
	tally[k] = tally.get(k, 0) + 1
	if game.args.has("tell"):
		print("%.1f %s" % [left, k])


func _process(dt: float) -> void:
	if not game.playing:
		# the door was found: go back in by it
		if game.screen and game.screen.name == "title" and not game.making and not game.screen.making and not tally.is_empty():
			var w: Array = Worlds.all().filter(func(q): return q["folder"] == game.args["name"])
			print("left by the front door; going back in")
			note("came back")
			game.screen._open(w[0])
		return
	left -= dt
	if left <= 0.0:
		print("soaked: ", tally)
		set_process(false)
		game.leave()
		return
	_next -= dt
	if _next > 0.0:
		return
	var looked := _compare()
	_progress()
	# (whoever is on the road is nowhere just now: once they have arrived. And not before one has had another look at everything:
	# with a note from before a journey, the fare and whatever was eaten on the way would seem to have been lost)
	if looked and left < _out and not game.world.travelling().get("on", false):
		# once a minute, put it all away and come back
		_out = left - 60.0
		# (a button still held down would be the first thing done in the world one comes back to)
		if _hold != "":
			_key(_hold, false)
			_hold = ""
		game.shut_all()
		game.open("pause")
		_next = 8.0
		game.screen._leave()
		return
	_next = r.randf_range(0.05, 0.4)
	if _hold != "":
		_key(_hold, false)
		_hold = ""
	var w: BloomWorld = game.world
	if game.screen:
		_plan.clear()
		_press(game.screen)
		return
	if not _plan.is_empty():
		var q: Array = _plan.pop_front()
		_next = q[1]
		q[0].call()
		return
	var p: Player = game.player
	match r.randi_range(0, 20):
		0, 1, 2, 3:
			_hold = WALKS[r.randi_range(0, WALKS.size() - 1)]
			_key(_hold, true)
			_next = r.randf_range(0.4, 2.0)
			note("walked")
		4:
			p.yaw += r.randf_range(-2.0, 2.0)
			p.pitch = r.randf_range(-1.2, 0.8)
		5:
			_tap(["jump", "crouch", "sprint", "shape", "stow", "turn", "view", "drop", "vitals", "minimap"][r.randi_range(0, 9)])
		6, 7:
			_tap(["use", "other", "attack", "alt"][r.randi_range(0, 3)])
		8:
			_tap("slot%d" % r.randi_range(1, 9))
		9:
			var id: int = w.who_near(r.randi_range(0, 3))
			if id > 1:
				var at: Vector3 = w.beside(id, 1.4)
				w.player_at(at)
				game.open("meet" if r.randf() < 0.7 else "person", {"id": id})
				note("met somebody")
		10, 11:
			var o: Array = PAGES[r.randi_range(0, PAGES.size() - 1)]
			game.open(o[0], _meant(o[0], o[1].duplicate()))
			note("opened " + o[0])
		12:
			var items: Array = w.all_items()
			w.gain(items[r.randi_range(0, items.size() - 1)]["name"], r.randi_range(1, 5))
			note("was given something")
		13:
			# a change of scene
			if r.randf() < 0.25:
				var v: Array = w.places().filter(func(q): return not q["gone"])
				var to: Dictionary = v[r.randi_range(0, v.size() - 1)]
				w.player_at(w.settle(to["at"] + Vector3(r.randf_range(-40, 40), 90, r.randf_range(-40, 40))))
				note("travelled")
				_next = 4.0
			else:
				w.set_time(r.randf_range(0, 24), r.randf_range(0, 4))
		14, 15:
			# cold iron: on, away with them, hauled, jerked, dropped, picked up, and off again
			var id := _somebody()
			if id > 1:
				_plan = [[_up_to.bind(id), 0.3], [_tap.bind("slot8"), 0.2], [_up_to.bind(id), 0.2], [_tap.bind("alt"), 0.8], [_turn.bind(PI), 0.1], [_stride, 1.6], [_tap.bind("attack"), 0.05], [_turn.bind(PI), 0.1], [_tap.bind("attack"), 1.8], [_tap.bind("drop"), 0.8], [_tap.bind("drop"), 0.5]]
				if r.randf() < 0.7:
					_plan.append_array([[_up_to.bind(id), 0.3], [_tap.bind("alt"), 0.5]])
				note("went for somebody with a collar")
		16:
			# into a capsule with them, and out again somewhere else
			var id := _somebody()
			if id > 1:
				_plan = [[_flower.bind(true), 0.2], [_up_to.bind(id), 0.3], [_tap.bind("capsule"), 1.2], [_stride, 1.0], [_tap.bind("capsule"), 0.8]]
				if r.randf() < 0.4:
					_plan.insert(4, [game.shut_all, 6.0])
				if r.randf() < 0.6:
					_plan.append([_flower.bind(false), 0.1])
				note("went for somebody with a capsule")
		17:
			# a wall round somebody
			var id := _somebody()
			if id > 1 and r.randf() < 0.4:
				w.show_cell(id, ["oak planks", "cobblestone", "glass", "iron plate"][r.randi_range(0, 3)])
				note("walled somebody in")
		18:
			# whatever can be pressed at the edges of the page
			var v: Array = game.hud._spots
			if not v.is_empty():
				var q: Rect2 = v[r.randi_range(0, v.size() - 1)][0]
				note("console: %s" % game.hud.under(q.get_center()).rstrip("0123456789"))
				game.hud.press(q.get_center(), true)
				game.hud.press(q.get_center(), false)
		19:
			# by the map, to somewhere one has been
			var v: Array = w.map_places().filter(func(p): return p["ken"] == 3)
			if v.is_empty():
				return
			var to: Dictionary = v[r.randi_range(0, v.size() - 1)]
			if w.travel_quote(to["id"]).get("why", "x") == "":
				game.open("map")
				game.screen._choose(to, "place")
				game.screen._set_off(false)
				note("set out for somewhere")
				_next = 6.0
		20:
			# behind somebody else's eyes, with a mind of their own in there or without one; and now and then something becomes of them meanwhile
			var id: int = w.who_near(r.randi_range(0, 6))
			if id < 2:
				return
			if r.randf() < 0.6:
				note("switched a mind %s" % ("on" if w.true_llm(id, r.randf() < 0.8)["ok"] else "that is not to be had"))
			if game.look_out_of(id):
				note("looked out of somebody")
				_next = r.randf_range(1.0, 4.0)
				if r.randf() < 0.15:
					w.tweak(id, "kill", 1.0)
				elif r.randf() < 0.2:
					w.carry(id, w.settle(w.feet_of(id) + Vector3(r.randf_range(-300, 300), 90, r.randf_range(-300, 300))))
					w.let_go(id)


## The pages about androids are about somebody, or some house: the nearest there is; and if there is nobody of that sort about,
## one is set down, with a part of somebody else to play with.
func _meant(n: String, o: Dictionary) -> Dictionary:
	var w: BloomWorld = game.world
	if n in ["works", "showroom", "another"] or n.begins_with("works_"):
		for q: String in (["recycling centre", "reclamation yard"] if n.begins_with("works_") else ["android factory", "android works"]):
			var l: Dictionary = w.lot_near(q, -1)
			if not l.is_empty():
				o["lot"] = Vector2i(l["town"], l["lot"])
				break
	elif n == "droid":
		for k in 12:
			var id: int = w.who_near(k)
			if id > 1 and w.person(id).get("droid", false) and w.person(id)["alive"]:
				o["id"] = id
				break
		if not o.has("id"):
			var c: String = ["basic", "fembot", "nandroid", "labor", "misc"][r.randi_range(0, 4)]
			var lose: String = ["", "torso", "left_arm", "left_leg,right_leg", "right_arm"][r.randi_range(0, 4)]
			o["id"] = w.droid_make({"class": c, "lose": lose, "mine": r.randf() < 0.7, "worn": r.randi_range(0, 12)}, w.settle(w.player_spot() + game.player.look_dir() * Vector3(2, 0, 2)))
		w.part_gain(w.part_new({"class": "basic", "model": r.randi_range(0, 9), "seat": ["torso", "left_arm", "right_leg"][r.randi_range(0, 2)], "grade": r.randi_range(0, 5), "seed": r.randi()})["lump"])
	return o


## Did any of it come to anything?
func _progress() -> void:
	var on: int = game.world.chained()
	var kept: int = game.world.canister().size()
	if on != _was[0] and on > 0:
		note("HAS somebody on a chain")
	if kept > _was[1]:
		note("HAS somebody in a capsule")
	elif kept < _was[1]:
		note("HAS set somebody down")
	_was = [on, kept]


func _somebody() -> int:
	return game.world.who_near(r.randi_range(0, 4))


func _up_to(id: int) -> void:
	var w: BloomWorld = game.world
	if w.head_of(id) == Vector3.ZERO:
		return
	if w.head_of(id).distance_to(game.player.cam.global_position) > 2.2:
		w.player_at(w.beside(id, 1.4))
	game.player.look_at_point(w.head_of(id) - Vector3(0, 0.2, 0))


func _turn(by: float) -> void:
	game.player.yaw += by


func _stride() -> void:
	_hold = "forward"
	_key(_hold, true)


func _flower(on: bool) -> void:
	if game.world.is_creative() != on:
		_tap("creative")


## What was put away is what came back. False if nobody had time to answer just now.
func _compare() -> bool:
	var me: Dictionary = game.world.me()
	if me.is_empty():
		return false
	var now := {"name": me["name"], "coins": "%.2f" % me["coins"], "bag": game.world.slots(null).map(func(s): return [s["id"], s["n"], s.get("look", 0)] if s else null), "wearing": game.world.person(1).get("wear", []).filter(func(q): return q.has("item")).map(func(q): return q["item"]["id"]), "souls": game.world.vitals().get("souls", 0), "in capsules": game.world.canister().size(), "on the chain": game.world.chained(), "switches": game.world.decrees()}
	if _back != tally.get("came back", 0):
		_back = tally["came back"]
		for k in now:
			print("  %s %s: %s%s" % ["same" if str(now[k]) == str(_before[k]) else "CHANGED", k, _before[k], "" if str(now[k]) == str(_before[k]) else " -> %s" % str(now[k])])
	_before = now
	return true


## The key or button itself, down now and up again at the next thing done.
func _tap(a: String) -> void:
	_key(a, true)
	_hold = a
	note("pressed " + a)


func _key(a: String, down: bool) -> void:
	var e: InputEvent = InputMap.action_get_events(a)[0].duplicate()
	e.pressed = down
	if e is InputEventMouse:
		e.position = get_viewport().get_visible_rect().size * 0.5
	Input.parse_input_event(e)


## Press something at random on whatever is open.
func _press(s: Screen) -> void:
	if r.randf() < 0.10 or s.age > 14.0:
		game.shut_all()
		return
	if s.name.begins_with("meet") and r.randf() < 0.08:
		s.words = ["hello there", "where can I find water?", "I'm sorry", "who are you?", "come with me", "are you hungry?"][r.randi_range(0, 5)]
		s._type()
		note("said something")
		return
	if s.name.begins_with("say"):
		s.words = ["hello there", "come with me, we will find it", "watch out!", "is anybody there?"][r.randi_range(0, 3)]
		s._type()
		note("said something in passing")
		return
	if s.name.begins_with("eyes") and r.randf() < 0.35:
		var k: String = ["mind", "mind", "admin", "menu", "inspect"][r.randi_range(0, 4)]
		_tap(k)
		note("behind their eyes: %s" % k)
		return
	if s.name.begins_with("admin") and r.randf() < 0.12:
		var id := _somebody()
		if id > 0:
			s._choose(id)
			note("chose somebody")
		return
	var v: Array = s._hot.filter(func(h): return h[2].is_valid() and not NOT.any(func(n): return h[1].get_slice("/", 0) == n or h[1].get_slice("/", 1) == n))
	if v.is_empty():
		if s.age > 3.0:
			game.shut_all()
		return
	var h: Array = v[r.randi_range(0, v.size() - 1)]
	note("%s: %s" % [s.name.rstrip("0123456789"), h[1].rstrip("0123456789")])
	var fn: Callable = h[3] if h[3].is_valid() and r.randf() < 0.3 else h[2]
	fn.call()
