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
	for k in 3:
		var m = l.mill()
		print("-- cubes ", k)
		await m._mill_cubes()
	var m2 = l.mill()
	print("-- feet")
	await m2._mill_feet()
	print("-- line")
	await m2._mill_line()
