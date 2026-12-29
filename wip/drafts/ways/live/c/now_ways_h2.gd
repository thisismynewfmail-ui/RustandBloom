extends RefCounted
var d: Node
var game: Node
var w: BloomWorld
var l: RefCounted
func run(drill: Node, g: Node) -> void:
	d = drill
	game = g
	w = g.world
	var s := GDScript.new()
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/mill/ways/live/lib.gd")
	s.reload()
	l = s.new(d, g)
	await go()
func go() -> void:
	d._late = 300.0
	var p: Player = game.player
	var l0: Dictionary = w.lot_near("recycling centre", 2)
	var lot := Vector2i(l0["town"], l0["lot"])
	print("where ", w.player_spot(), " bears ", p.bears(), " coins ", game.hud.me.get("coins"))
	var things := Array(w.works_store(lot)["things"]).filter(func(t): return t["board"] == "cubes")
	for t: Dictionary in things: print(t["key"], " ", t["name"], " ", t["asks"], " ", t["id"], " in sight ", t["in_sight"], " ", w.feet_of(t["id"]))
	if things.is_empty(): return
	var t: Dictionary = things[0]
	w.live(true, 1.0)
	var r: Dictionary = w.works_buy(lot, t["key"])
	print("buys: ", r)
	for i in 10:
		await d._wait(0.3)
	print("bears ", p.bears(), " ", w.droid(t["id"]).get("owner"), " ", w.droid(t["id"]).get("berth", "?"), " at ", w.feet_of(t["id"]), " me ", w.player_spot())
	print(game.hud.notes.rows.map(func(q): return q["text"]))
