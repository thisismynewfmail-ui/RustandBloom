extends RefCounted
var d: Node
var game: Node
var w: BloomWorld
var f: RefCounted
func run(drill: Node, g: Node) -> void:
	d = drill
	game = g
	w = g.world
	if not game.has_meta("film_lib"):
		var s := GDScript.new()
		s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/double/film_lib.gd")
		s.reload()
		game.set_meta("film_script", s)
		game.set_meta("film_lib", s.new(d, g))
	f = game.get_meta("film_lib")
	await go()
func go() -> void:
	var l = f
	var s := GDScript.new()
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/double/film_lib.gd")
	if s.reload() != OK:
		print("no")
		return
	game.get_meta("kept_scripts").append(s)
	f = s.new(d, game)
	(f.x) = l.x
	f.id = l.id
	game.set_meta("film_lib", f)
	f.stands(1.8, 0.0, 0.0, 1.65, 52.0)
	await f.to(16.0)
	await f.shot("t3", 3)
	f.stands(1.45, 0.0, 0.0, 1.65, 62.0)
	await f.shot("t4", 3)
