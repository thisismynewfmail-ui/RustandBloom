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
	var m = l.mill()
	if not await m._down(Vector3(9.4, -13.0, 18.0)): return
	var a := Vector3(9.6, -11.4, 17)
	var b := Vector3(16, -11, 19)
	await l.ready_there(a, b, 90.0)
	await l.goes_on(3.0, a, b)
	var by := {}
	for q in w.works_there():
		var k := "%s %s %s" % [q["what"], q["how"], q["where"]]
		by[k] = by.get(k, 0) + 1
	print(by)
	var i := 0
	for p in [[a, b], [Vector3(16, -4.4, 11), Vector3(16, -9, 20)], [Vector3(24.6, -25.4, 20), Vector3(16, -22, 19)], [Vector3(8.6, -18.4, 20), Vector3(14, -17, 18)],
		[Vector3(8.2, -18.4, 20.75), Vector3(5.25, -18.4, 20.75)], [Vector3(20.5, -25.4, 11.4), Vector3(20.5, -25.5, 5)], [Vector3(9.8, -24.2, 17), Vector3(5.25, -26.8, 17)], [Vector3(18, -44.8, 10), Vector3(18, -44.5, 4.2)]]:
		await l.ready_there(p[0], p[1], 40.0)
		await l.goes_on(0.4, p[0], p[1])
		await l.shot(p[0], p[1])
		l.save("v1_%d" % i, 1)
		i += 1
