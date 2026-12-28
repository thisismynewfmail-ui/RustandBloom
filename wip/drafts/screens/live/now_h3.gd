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
	var from := "/tmp/claude-0/s/988394540130/scratchpad/copy/screens/godot/scripts/"
	for n in ["ui/works_iron", "ui/works_page", "ui/works_house", "ui/works_desk", "ui/works_intake", "ui/works_store", "ui/works_tally"]:
		var s: GDScript = load("res://scripts/%s.gd" % n)
		var t := FileAccess.get_file_as_string(from + n + ".gd")
		if t != s.source_code:
			s.source_code = t
			if s.reload() != OK:
				print("== ", n, " does not compile")

	var c := GDScript.new()
	c.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/mill/screens/src/drill_desks.gd")
	if c.reload() != OK:
		print("== the drill does not compile")
		return
	var m = c.new(d)
	for q in "mill_door,mill_keeper,mill_scales".split(","):
		d.bad = 0
		var t := Time.get_ticks_msec()
		await m.call("_" + q)
		game.shut_all()
		print("== %s: %d failed, %.0f s" % [q, d.bad, (Time.get_ticks_msec() - t) * 0.001])
