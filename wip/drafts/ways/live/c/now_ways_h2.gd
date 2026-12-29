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
func rigs(at: Vector3) -> Array:
	var v := []
	for n in w.find_children("*", "NpcRig", true, false):
		if n.is_visible_in_tree() and n.global_position.distance_to(at) < 2.5: v.append("%s %.2f" % [w.works_spot(n.global_position, true).snapped(Vector3.ONE * 0.01), n.global_position.distance_to(at)])
	return v

func go() -> void:
	d._late = 300.0
	var m = l.mill()
	var p: Player = game.player
	if not await m._down(Vector3(23.0, -27.0, 19.0)): return
	var lot := Vector2i(m._house["town"], m._house["lot"])
	for q in [["graft", "pot"], ["graft", "works"], ["graft", "two"], ["graft", "out"], ["rebuild", "own"], ["rebuild", "odd"], ["rebuild", "limb"], ["rebuild", "offer"]]:
		await m._to(Vector3(24.6, -27.0, 23.0 if q[0] == "graft" else 15.5))
		p.look_at_point(w.works_spot(Vector3(29, -25.6, 23.0 if q[0] == "graft" else 15.5), false))
		var r: Dictionary = {}
		for go in 40:
			r = w.works_try_out(lot, q[0], q[1])
			if not String(r["word"]).begins_with("It is at something"): break
			await d._wait(4.0)
		var pull := ""
		for go in 30:
			pull = w.works_pull(lot, q[0], q[1], 1.0)
			if pull == "": break
			await d._wait(1.0)
		print(">> ", q, " ", r, " ", pull)
		var t := 0.0
		var n := 0
		var said := 0
		while t < 90.0:
			await d._wait(0.5)
			t += 0.5
			var there: Array = Array(w.works_there()).filter(func(e): return e["how"] == "in" and e["where"] == q[0])
			if there.is_empty():
				if n > 0: break
				if t > 30.0: break
				continue
			n += 1
			if n % 12 == 1 and said < 4:
				said += 1
				for e in there:
					print(">>    %.1f %s %s id %d %s at %s; rigs near: %s" % [t, e["far"], e["what"], e["id"], e["tok"], w.works_spot(e["at"], true).snapped(Vector3.ONE * 0.01) if e["at"] != Vector3.ZERO else "nowhere", rigs(e["at"]) if e["at"] != Vector3.ZERO else "-"])
		print(">>    over after ", t, " s, ", n)
