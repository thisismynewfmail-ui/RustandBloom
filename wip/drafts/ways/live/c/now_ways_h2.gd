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
	game.shut_all()
	game.args["culture"] = "3"
	game.args["pad"] = "1"
	var m = l.mill()
	print("-- cups, black")
	await m._mill_cups()
	print(">> own spot ", w.works_spot(w.player_spot(), true), " black ", m._black)
	print("-- limbs, black")
	await m._mill_limbs()
	print("-- cubes, black")
	await m._mill_cubes()
	print("-- feet, black")
	await m._mill_feet()
	print("-- line, black")
	await m._mill_line()
	print("-- the end of the black one")
