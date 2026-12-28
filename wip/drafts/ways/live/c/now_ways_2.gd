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
	await l.ready_there(a, b, 25.0)
	await l.goes_on(secs, a, b)
	await l.shot(a, b)
	l.save(name, 1)

## With one's eyes on somebody overhead, and all that stands on the page.
func hand(m: RefCounted, name: String) -> void:
	w.live(true, 1.0)
	await m._empty()
	for go in 30:
		var v: Array = m._there("body", "on").filter(func(q): return String(q["where"]).begins_with("loop") or String(q["where"]).begins_with("in.") or String(q["where"]).begins_with("out."))
		if v.is_empty():
			await d._wait(1.0); continue
		var q: Dictionary = v[go % mini(v.size(), 4)]
		await m._under(q, Vector3.ZERO)
		if not await m._on(q["tok"], q["id"], 2.0) or game.player.aimed["dist"] > 3.35: continue
		game.hud.visible = true
		w.live(false, 1.0)
		await d._wait(0.5)
		m._look(m._again(q["tok"])["at"])
		await l.shot_as_is()
		l.save(name, 1)
		game.hud.visible = false
		return

func strip(m: RefCounted, name: String, most: int) -> void:
	w.live(false, 1.0)
	var v: Array = m._there("body", "on").filter(func(q): return String(q["where"]) in ["down.7", "by.14", "down.14", "by.28", "down.28", "by.7", "loop14.1", "loop14.2", "loop7.2"])
	if v.is_empty():
		v = m._there("body", "on")
	var tok: int = v[0]["tok"]
	print("follows ", v[0])
	var from := Vector3.ZERO
	var way := Vector3(0, 0, 1)
	var gone := 9.0
	var n := 0
	var lines := {}
	l.size = Vector2i(360, 400)
	w.works_seams(0.05)
	for i in 5000:
		var q: Dictionary = m._again(tok)
		if q.is_empty():
			print("they are not there any more"); break
		var at: Vector3 = q["at"]
		if at != Vector3.ZERO:
			if from != Vector3.ZERO:
				var by := (at - from) * Vector3(1, 0, 1)
				if by.length() > 0.002: way = way.lerp(by.normalized(), 0.06).normalized()
				gone += (at - from).length()
			from = at
			var eye := at + way * 2.3 + way.cross(Vector3.UP) * 0.7 + Vector3(0, 0.05, 0)
			w.player_at(eye - Vector3.UP * clampf(game.player.cam.global_position.y - w.player_spot().y, 0.4, 2.2))
			game.player.look_at_point(at + Vector3(0, -0.35, 0))
		w.live_on(0.05)
		await game.get_tree().process_frame
		for line: String in w.works_seams(0.05):
			var key := " ".join(line.split(" ").slice(0, 1)) + line.get_slice(" at once,", 1).get_slice(" (", 0) + line.get_slice(" to ", 1).get_slice(" (", 0).get_slice(" ", 1)
			lines[key] = lines.get(key, 0) + 1
			if lines[key] == 1: print("  ", line)
		if gone > 3.5 or String(q["how"]) == "in" and i % 90 == 0:
			gone = 0.0
			await l.shot_as_is()
			print("%d: %s %s %.1f" % [n, q["how"], q["where"], q["far"]])
			n += 1
			if n % 8 == 0: l.save("%s_%d" % [name, n / 8], 4)
			if n >= most: break
	l.save(name + "_last", 4)
	l.size = Vector2i(800, 450)
	print(lines.size(), " sorts of seams")

func pressed(m: RefCounted) -> void:
	game.hud.visible = true
	w.live(true, 1.0)
	await m._mill_cubes()
	w.live(false, 1.0)
	if m.met.size() == 2:
		var a: Vector3 = w.head_of(m.met[0])
		var b: Vector3 = w.head_of(m.met[1])
		var eye: Vector3 = (a + b) * 0.5 + Vector3(0.3, 0.5, 1.9)
		game.hud.visible = false
		await l.ready_there(eye, (a + b) * 0.5, 30.0)
		await l.shot(eye, (a + b) * 0.5)
		l.save("p_stacked", 1)
	game.hud.visible = true
	w.live(true, 1.0)
	var id: int = await m._off_the_wall(m.met, false)
	if id > 0:
		await d._wait(1.0)
		w.live(false, 1.0)
		await l.shot_as_is()
		l.save("p_under_the_arm", 1)
		w.live(true, 1.0)
		game.meet(id)
		await d._wait(1.6)
		await l.shot_as_is()
		l.save("p_talks", 1)
		game.shut_all()
	print("bears ", game.player.bears(), " ", w.person(id).get("name", ""))

func go() -> void:
	game.args["culture"] = "2"
	var m = l.mill()
	d._late = 300.0
	await pressed(m)
	game.hud.visible = false
	w.live(false, 1.0)
	await pic("m12_yard", Vector3(7.5, 2.7, 17.5), Vector3(2.5, 1.2, 24.5))
	await pic("m13_store", Vector3(27, 2.6, 11.4), Vector3(26.5, 2.0, 5))
	await pic("m14_down14", Vector3(16.5, -11.2, 27.6), Vector3(16.5, -18.0, 19))
	await strip(m, "strip", 16)
