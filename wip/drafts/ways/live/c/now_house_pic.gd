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
var WHAT := [[Vector3(11,2.6,-16), Vector3(13,9,4)], [Vector3(19,-4.4,24.6), Vector3(7,-4,10)], [Vector3(7.5,-11.4,23), Vector3(18,-11,8)], [Vector3(19.5,-18.4,22), Vector3(7,-18,12)], [Vector3(7.5,-38.4,20), Vector3(18,-39,7)], [Vector3(10,-44.4,27), Vector3(16,-45,9)], ]
var NAME := "g_k2"
var COLS := 3
var HOUR := 14.0
var SETTLE := 1.0
# WHAT is a list of [from, to] in the house's own room; NAME, COLS, HOUR (or -1), SETTLE seconds of life before each
func go() -> void:
	l.OUT = "/tmp/claude-0/s/988394540130/scratchpad/mill/house2/pics/"
	l.size = Vector2i(800, 450)
	if HOUR >= 0.0:
		w.set_time(HOUR, 0.8)
	for q in WHAT:
		var t := Time.get_ticks_msec()
		await l.ready_there(q[0], q[1], 60.0)
		if SETTLE > 0.0:
			await l.goes_on(SETTLE, q[0], q[1])
		await l.shot(q[0], q[1])
		print("%s > %s after %.1f s" % [q[0], q[1], (Time.get_ticks_msec() - t) * 0.001])
	l.save(NAME, COLS)
