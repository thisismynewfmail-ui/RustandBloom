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
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/mill/screens/live/lib.gd")
	s.reload()
	l = s.new(d, g)
	await go()
func go() -> void:
	d._late = 300.0
	var from := "/tmp/claude-0/s/988394540130/scratchpad/copy/screens/godot/scripts/"
	for n in ["ui/works_iron", "ui/works_page", "ui/works_house", "ui/works_desk", "ui/works_intake", "ui/works_store", "ui/works_tally"]:
		var s: GDScript = load("res://scripts/%s.gd" % n)
		var t := FileAccess.get_file_as_string(from + n + ".gd")
		if t != s.source_code:
			s.source_code = t
			if s.reload() != OK:
				print("== ", n, " does not compile")
	game.args["culture"] = "3"
	game.args["secs"] = "300"
	game.args["at"] = ""

	var c := GDScript.new()
	# (whatever is at it yet from the last time stops at the next desk)
	var of := int(game.get_meta("of", 0)) + 1
	game.set_meta("of", of)
	var code := FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/mill/screens/src/drill_desks.gd")
	for f in ["func _before(st: String) -> bool:\n", "func _lever(s: Screen, st: String, o: String, n: int) -> bool:\n", "func _on(secs: float, until := Callable()) -> float:\n"]:
		if not f in code:
			print("== there is no ", f)
		code = code.replace(f, f + "\tif int(game.get_meta(\"of\")) != %d:\n\t\tawait d._wait(99999.0)\n" % of)
	c.source_code = code
	if c.reload() != OK:
		print("== the drill does not compile")
		return
	var m = c.new(d)
	# (kept, whatever comes: whoever still waits in it is not to lose it while they end)
	game.set_meta("kept%d" % of, [c, m])
	for q in "mill_follow".split(","):
		d.bad = 0
		var t := Time.get_ticks_msec()
		await m.call("_" + q)
		game.shut_all()
		print("== %s: %d failed, %.0f s" % [q, d.bad, (Time.get_ticks_msec() - t) * 0.001])
