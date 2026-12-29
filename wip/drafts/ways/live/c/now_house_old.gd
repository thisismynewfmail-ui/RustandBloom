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
	for at in [[Vector3(19.5, -11.4, 24.0), Vector3(8, -11, 12)], [Vector3(13.5, 2.6, -14.0), Vector3(13.5, 8, 3)]]:
		await l.ready_there(at[0], at[1], 40.0)
		w.laps()
		var t := Time.get_ticks_usec()
		var n := 0
		while n < 160:
			l.stand(at[0], at[1])
			await game.get_tree().process_frame
			n += 1
		print("at ", at[0], ": ", (Time.get_ticks_usec() - t) * 0.001 / n, " ms a frame in all")
		l.costs(n, "  ")
