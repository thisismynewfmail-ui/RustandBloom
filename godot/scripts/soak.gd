extends Node
## Somebody with no idea what they are doing, let loose on the game for a while: walks,
## jumps, hits things, opens every page and presses whatever is there. Finds the errors
## nobody would think to look for.
##   godot --headless --path godot -- play soak=300 seed=5 culture=2

const PAGES := [
	["bag", {}], ["bag", {"mirror": true}], ["bag", {"bench": 245, "name": "oven"}], ["map", {}], ["market", {}], ["settings", {}], ["pause", {}], ["admin", {}], ["sleep", {}],
	["pages", {"page": "people"}], ["pages", {"page": "standing"}], ["pages", {"page": "party"}], ["pages", {"page": "phone"}], ["pages", {"page": "board"}], ["pages", {"page": "book", "title": "A test", "text": "Words. ", "seed": 7, "kind": 0}],
]
const WALKS := ["forward", "forward", "forward", "back", "left", "right"]
## Buttons that would end the test, leave the machine, or change how it is played for good.
const NOT := ["leave", "quit", "title", "dir", "bye", "x", "full", "fullscreen", "vsync", "delete", "url"]

var game: Node
var left := 60.0
var r := RandomNumberGenerator.new()
var _next := 0.0
var _hold := ""
var tally := {}
var _before := {}
var _back := 0
var _out := 0.0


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
	_compare()
	if left < _out:
		# once a minute, put it all away and come back
		_out = left - 60.0
		game.shut_all()
		game.open("pause")
		_next = 8.0
		game.screen._leave()
		return
	_next = r.randf_range(0.05, 0.4)
	if _hold != "":
		Input.action_release(_hold)
		_hold = ""
	var w: BloomWorld = game.world
	if game.screen:
		_press(game.screen)
		return
	var p: Player = game.player
	match r.randi_range(0, 13):
		0, 1, 2, 3:
			_hold = WALKS[r.randi_range(0, WALKS.size() - 1)]
			Input.action_press(_hold)
			_next = r.randf_range(0.4, 2.0)
			note("walked")
		4:
			p.yaw += r.randf_range(-2.0, 2.0)
			p.pitch = r.randf_range(-1.2, 0.8)
		5:
			_tap(["jump", "crouch", "sprint", "shape", "turn", "view", "drop"][r.randi_range(0, 6)])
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
			game.open(o[0], o[1].duplicate())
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


## What was put away is what came back.
func _compare() -> void:
	var me: Dictionary = game.world.me()
	if me.is_empty():
		return
	var now := {"name": me["name"], "coins": "%.2f" % me["coins"], "bag": game.world.slots(null).map(func(s): return [s["id"], s["n"]] if s else null), "souls": game.world.vitals().get("souls", 0)}
	if _back != tally.get("came back", 0):
		_back = tally["came back"]
		for k in now:
			print("  %s %s: %s%s" % ["same" if str(now[k]) == str(_before[k]) else "CHANGED", k, _before[k], "" if str(now[k]) == str(_before[k]) else " -> %s" % str(now[k])])
	_before = now


func _tap(a: String) -> void:
	var e := InputEventAction.new()
	e.action = a
	e.pressed = true
	Input.parse_input_event(e)
	Input.action_press(a)
	_hold = a
	note("pressed " + a)


## Press something at random on whatever is open.
func _press(s: Screen) -> void:
	if r.randf() < 0.10 or s.age > 14.0:
		game.shut_all()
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
