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
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/mill/screens/live/lib.gd")
	s.reload()
	l = s.new(d, g)
	await go()
func go() -> void:
	d._late = 150.0
	game.shut_all()
	for q in [["recycling centre", 2, 13, 21, 0, 8], ["reclamation yard", 3, 6, 19, 0, 8]]:
		var house: Dictionary = w.lot_near(q[0], q[1])
		w.player_at(house["entry"] + Vector3(0, 0.6, 0))
		await d._until(func(): return w.player_ready() and w.works_spot(Vector3.ZERO, false) != Vector3.ZERO, 60.0)
		for i in 5:
			await game.get_tree().process_frame
		print(q[0], " entry ", w.works_spot(house["entry"], true))
		for z in range(q[4], q[5]):
			var o := ""
			for x in range(q[2], q[3]):
				w.player_at(w.works_spot(Vector3(x + 0.5, 1.6, z + 0.5), false))
				for i in 14:
					await game.get_tree().process_frame
				var me: Vector3 = w.works_spot(w.player_spot(), true)
				o += "%7.1f%s" % [me.y, " " if Vector2(me.x - x - 0.5, me.z - z - 0.5).length() < 0.2 else "*"]
			print("z %d: x %d.. %s" % [z, q[2], o])
