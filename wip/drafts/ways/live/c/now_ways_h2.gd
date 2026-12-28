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
	var m = l.mill()
	if not await m._down(Vector3(9.4, -13.0, 18.0)): return
	w.sky.tune("laps.own", 1.0)
	var a := Vector3(9.6, -11.4, 17)
	var b := Vector3(16, -11, 19)
	await l.ready_there(a, b, 60.0)
	await l.goes_on(8.0, a, b)
	w.laps()
	await l.goes_on(4.0, a, b)
	l.costs(80, "gallery -14: ")
	print(w.works_drawn(), " bodies ", w.cast_size())
	a = Vector3(20.5, -25.4, 9.4)
	b = Vector3(20.5, -25.5, 4)
	await l.ready_there(a, b, 60.0)
	await l.goes_on(6.0, a, b)
	w.laps()
	await l.goes_on(3.0, a, b)
	l.costs(60, "pegs -28: ")
	print(w.works_drawn(), " bodies ", w.cast_size())
	game.args["secs"] = "60"
	await m._mill_seams()
