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
	game.args["culture"] = "3"
	game.args["pad"] = "1"
	var m = l.mill()
	print("-- line")
	await m._mill_line()
	print("-- cups")
	await m._mill_cups()
	print("-- limbs")
	await m._mill_limbs()
	print("-- feet")
	await m._mill_feet()
	print("-- cubes")
	await m._mill_cubes()
	game.args.erase("pad")
	print("-- seams")
	game.args["secs"] = "40"
	await m._mill_seams()
