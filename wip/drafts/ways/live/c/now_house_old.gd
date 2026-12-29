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
# every square of the street front, the hall, the lane and the shop: somebody is set down on it, and stands there, or falls
func own(at: Vector3) -> Vector3:
	return w.works_spot(at, true).snapped(Vector3.ONE * 0.1)

func go() -> void:
	for q in [["recycling centre", 2, 33, 13], ["reclamation yard", 3, 27, 13]]:
		var h: Dictionary = w.lot_near(q[0], q[1])
		w.garden(false)
		w.god(true)
		var there := func() -> bool: var o: Vector3 = own(w.player_spot()); return w.exhibits().size() > 1 and o.x > -5.0 and o.x < 40.0 and o.z > -8.0 and o.z < 45.0
		for k in 900:
			w.player_at(h["entry"] + Vector3(0, 0.6, 0))
			for i in 4:
				await game.get_tree().process_frame
			if k > 40 and there.call() and w.frame(0.0, game.player.cam.global_position) == 0:
				break
		print(q[0], " of ", h["place"], ": ", own(w.player_spot()))
		var fell := []
		var n := 0
		for z in q[3]:
			var line := ""
			for x in q[2]:
				w.player_at(w.works_spot(Vector3(x + 0.5, 1.4, z + 0.5), false))
				for i in 9:
					await game.get_tree().process_frame
				var me: Vector3 = w.works_spot(w.player_spot(), true)
				n += 1
				line += "." if absf(me.y - 1.0) < 0.6 else ("^" if me.y > 1.0 else "O")
				if me.y < 0.3:
					fell.append([x, z, snappedf(me.y, 0.1)])
			print("%02d %s" % [z, line])
		print(n, " squares, one falls at ", fell)
	await through("recycling centre", 2, [["by the left half of the door", Vector3(17.5, 1.1, -2.5), Vector3(17.5, 1, 6)], ["by the right half", Vector3(18.5, 1.1, -2.5), Vector3(18.5, 1, 6)], ["along the lane", Vector3(12.5, 1.1, -2.5), Vector3(12.5, 1, 14)], ["along the lane at its right", Vector3(13.6, 1.1, -2.5), Vector3(13.6, 1, 14)], ["along the lane at its left", Vector3(11.3, 1.1, -2.5), Vector3(11.3, 1, 14)]])
	await through("reclamation yard", 3, [["by the door", Vector3(8.5, 1.1, -2.5), Vector3(8.5, 1, 7)], ["by the other half", Vector3(9.5, 1.1, -2.5), Vector3(9.5, 1, 7)], ["along the lane", Vector3(13.5, 1.1, -2.5), Vector3(13.5, 1, 14)], ["along the lane at its right", Vector3(14.6, 1.1, -2.5), Vector3(14.6, 1, 14)], ["along the lane at its left", Vector3(12.3, 1.1, -2.5), Vector3(12.3, 1, 14)]])

func through(n: String, c: int, ways: Array) -> void:
	var h: Dictionary = w.lot_near(n, c)
	var there := func() -> bool: var o: Vector3 = own(w.player_spot()); return w.exhibits().size() > 1 and o.x > -5.0 and o.x < 40.0 and o.z > -8.0 and o.z < 45.0
	for k in 900:
		w.player_at(h["entry"] + Vector3(0, 0.6, 0))
		for i in 4:
			await game.get_tree().process_frame
		if k > 40 and there.call() and w.frame(0.0, game.player.cam.global_position) == 0:
			break
	for q in ways:
		w.player_at(w.works_spot(q[1], false))
		await d._wait(0.3)
		var low := 9.0
		for go in 2:
			for k in 90:
				game.player.look_at_point(w.works_spot(q[2] + Vector3(0, 1.6, 0), false))
				if k == 0:
					d._key("forward", true)
				if k % 20 == 10 and String(game.player.aimed.get("verbs", [""])[0] if game.player.aimed.get("verbs", []).size() else "").contains("Open"):
					await d._press("use")
				await game.get_tree().process_frame
				low = minf(low, w.works_spot(w.player_spot(), true).y)
			d._key("forward", false)
		print(n, ", ", q[0], ": one gets to ", own(w.player_spot()), ", never lower than ", snappedf(low, 0.01))
