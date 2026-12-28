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
	w.live(false, 1.0)
	var a := Vector3(9.6, -18.4, 22)
	var b := Vector3(5.4, -18.4, 22)
	var was := {}
	var jobs := 0
	for i in 6000:
		l.stand(a, b)
		w.live_on(0.05)
		await game.get_tree().process_frame
		for q in w.works_there():
			if q["what"] != "head" or not ("vault" in q["where"]) or q["how"] == "kept": continue
			var at: Vector3 = w.works_spot(q["at"], true)
			var o: Dictionary = was.get(q["tok"], {"at": at, "how": "", "t": 0})
			if o["how"] != q["how"] or (at as Vector3).distance_to(o["at"]) > 0.5:
				print("%d head %d %s %s %.2f at %s (%.2f)" % [i, q["tok"], q["how"], q["where"], q["far"], at.snapped(Vector3.ONE * 0.01), at.distance_to(o["at"])])
				if o["how"] != q["how"] and q["how"] == "in": jobs += 1
			was[q["tok"]] = {"at": at, "how": q["how"]}
		if jobs > 5: break
