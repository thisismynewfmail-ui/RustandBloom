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
func pic(name: String, a: Vector3, b: Vector3, secs := 0.4) -> void:
	await l.ready_there(a, b, 40.0)
	await l.goes_on(secs, a, b)
	await l.shot(a, b)
	l.save(name, 1)

func go() -> void:
	var m = l.mill()
	d._late = 300.0
	w.sky.tune("laps.own", 1.0)
	if not await m._down(Vector3(9.4, -13.0, 18.0)): return
	game.hud.visible = false
	var a := Vector3(9.6, -11.4, 17)
	var b := Vector3(16, -11, 19)
	await l.ready_there(a, b, 90.0)
	await l.goes_on(4.0, a, b)
	w.laps()
	await l.goes_on(4.0, a, b)
	l.costs(80)
	print(w.works_drawn(), " bodies ", w.cast_size())
	await pic("m1_across14", a, b)
	await pic("m2_down7", Vector3(16, -4.4, 11), Vector3(16, -9.5, 20))
	await pic("m3_up28", Vector3(24.6, -25.4, 20), Vector3(15, -20, 19))
	await pic("m4_ring21", Vector3(8.6, -18.4, 20), Vector3(14, -16.4, 18))
	await pic("m5_vault", Vector3(9.4, -18.4, 20.75), Vector3(5.25, -18.2, 20.75))
	await pic("m6_pegs", Vector3(20.5, -25.4, 9.4), Vector3(20.5, -25.5, 4))
	await pic("m7_crop", Vector3(9.8, -24.2, 17), Vector3(5.25, -26.8, 17))
	await pic("m8_stack", Vector3(18, -44.6, 10), Vector3(18, -44.6, 4.2))
	await pic("m9_wash", Vector3(14.5, -25.4, 10.5), Vector3(13.5, -24.6, 5))
	await pic("m10_belt14", Vector3(9.2, -11.6, 14), Vector3(4.5, -12.4, 17.5))
	await pic("m11_pit", Vector3(24.6, -38.0, 12), Vector3(15, -44, 21))
	await pic("m12_yard", Vector3(7.5, 2.7, 17.5), Vector3(2.5, 1.2, 24.5))
	await pic("m13_store", Vector3(27, 2.6, 11.4), Vector3(26.5, 2.0, 5))
	await pic("m14_down14", Vector3(16.5, -11.2, 27.6), Vector3(16.5, -18.0, 19))
	w.laps()
	await l.goes_on(3.0, Vector3(16, -4.4, 11), Vector3(16, -9.5, 20))
	l.costs(60, "from above: ")
