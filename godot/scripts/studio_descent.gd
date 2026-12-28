extends RefCounted
## Down through a scrap works on foot, from the street to the pit, and what that costs and sounds like. No picture is made of it, so it needs no screen:
## godot --headless --path godot res://scenes/main.tscn --fixed-fps 20 -- shot=/tmp/none.png play seed=5 culture=2 hour=14 view=2 tour descent [cost=1] [ear=1] [stop=undoer.a:40 | stop=floor.undoer.a:40] [pace=3]
## `cost`: what the works has taken of every frame, floor by floor, and the longest of them with the name of whatever took it. `ear`: everything that has been heard: when, what, where, how loud at its source, how
## far off, was there a wall before it, and how many were heard at once. `stop=<station>:<second>`: somebody pulls the lever of that one then, and what it hums is to be gone soon after.
## `at=x,y,z for=30`: one stands there instead, for so long.

const Works := preload("res://scripts/studio_works.gd")
const STEP := 0.05
## The way down, in the house's own room: over the street, through the Intake, and round every gallery; then the breaking deck and the pit. (Where there is a wall one goes through it: it is the picture that is to be
## measured, and not one's legs.)
const DOWN := {
	"metro": [[17.5, 1.65, -6.0], [17.5, 2.65, 3.0], [13.0, 2.65, 9.5], [10.0, 2.65, 20.0], [3.0, 2.65, 9.0], [2.0, -4.35, 6.0], [9.5, -4.35, 11.0], [24.0, -4.35, 11.5], [24.0, -4.35, 27.5], [9.5, -4.35, 27.5], [9.5, -4.35, 14.0],
		[2.0, -11.35, 6.0], [9.5, -11.35, 11.0], [24.0, -11.35, 11.5], [24.0, -11.35, 27.5], [9.5, -11.35, 27.5], [9.5, -11.35, 14.0], [2.0, -18.35, 6.0], [9.5, -18.35, 11.0], [24.0, -18.35, 11.5], [24.0, -18.35, 27.5], [9.5, -18.35, 27.5], [9.5, -18.35, 14.0],
		[2.0, -25.35, 6.0], [9.5, -25.35, 11.0], [24.0, -25.35, 11.5], [24.0, -25.35, 27.5], [9.5, -25.35, 27.5], [9.5, -25.35, 14.0], [5.0, -37.35, 5.0], [9.0, -37.35, 14.0], [9.0, -37.35, 24.0], [20.0, -37.35, 9.0], [28.0, -37.35, 14.0],
		[27.0, -44.35, 32.0], [20.0, -44.35, 28.0], [10.0, -44.35, 26.0], [12.0, -44.35, 12.0], [22.0, -44.35, 12.0]],
	"kuro": [[8.5, 1.65, -6.0], [8.5, 2.65, 3.0], [12.0, 2.65, 9.5], [7.5, 2.65, 18.0], [3.0, 2.65, 9.0], [2.0, -4.35, 6.0], [7.8, -4.35, 9.0], [20.0, -4.35, 9.5], [20.0, -4.35, 24.5], [8.0, -4.35, 24.5], [8.0, -4.35, 13.0],
		[2.0, -11.35, 6.0], [7.8, -11.35, 9.0], [20.0, -11.35, 9.5], [20.0, -11.35, 24.5], [8.0, -11.35, 24.5], [8.0, -11.35, 13.0], [2.0, -18.35, 6.0], [7.8, -18.35, 9.0], [20.0, -18.35, 9.5], [20.0, -18.35, 24.5], [8.0, -18.35, 24.5], [8.0, -18.35, 13.0],
		[2.0, -25.35, 6.0], [7.8, -25.35, 9.0], [20.0, -25.35, 9.5], [20.0, -25.35, 24.5], [8.0, -25.35, 24.5], [8.0, -25.35, 13.0], [5.0, -38.35, 5.0], [7.0, -38.35, 14.0], [15.0, -38.35, 9.0], [21.0, -38.35, 14.0], [21.0, -44.35, 29.0], [15.0, -44.35, 25.0], [8.0, -44.35, 23.0], [10.0, -44.35, 11.0]],
}


static func run(game: Node, world: BloomWorld, l: Dictionary, a: Dictionary) -> void:
	var room: Transform3D = Works.room_of(world)
	var way := []
	for p in DOWN["kuro" if String(a.get("culture", "")) == "3" else "metro"]:
		way.append(Vector3(p[0], p[1], p[2]))
	if a.has("at"):
		way = [Works._v(a["at"]), Works._v(a["at"]) + Vector3(0.01, 0, 0)]
	var mid := Vector3(16.5, 0, 19.5) if String(a.get("culture", "")) != "3" else Vector3(13.5, 0, 17.5)
	var pace := float(a.get("pace", "3"))
	var mill: Node = game.ears.arms.mill
	var stop := String(a.get("stop", "")).split(":")
	# (whoever pulls a lever from afar has to be allowed to do anything)
	world.creative(a.has("stop"))
	var now := 0.0
	var worst := []
	var floors := {}
	var heard := {}
	var most := 0
	var hums := {}
	world.laps()
	for i in way.size() - 1:
		var long: float = float(a.get("for", "20")) if a.has("at") else way[i].distance_to(way[i + 1]) / pace
		var t := 0.0
		while t < long:
			var p: Vector3 = way[i].lerp(way[i + 1], t / long)
			var to: Vector3 = way[i + 1] if way[i].distance_to(way[i + 1]) > 0.5 else mid
			# (one looks where one goes, and now and then over the rail)
			to = to.lerp(Vector3(mid.x, p.y - 3.0, mid.z), 0.5 + 0.5 * sin(now * 0.7))
			_stand(game, room * p, room * (to if to.distance_to(p) > 0.3 else p + Vector3.FORWARD))
			world.live_on(STEP)
			if a.has("stop") and stop.size() == 2 and now < float(stop[1]) and now + STEP >= float(stop[1]):
				var lot := Vector2i(l["town"], l["lot"])
				# (`floor` before the name: the red one, and with it everything on that floor)
				var said: String = String(world.works_strike(lot, stop[0].trim_prefix("floor."), true)) if stop[0].begins_with("floor.") else String(world.works_halt(lot, stop[0], true))
				print("%6.2f  ---- somebody stops %s. %s" % [now, stop[0], said])
			await game.get_tree().process_frame
			now += STEP
			t += STEP
			# ---- what it cost
			var one := {}
			for q in world.laps():
				one[String(q[0])] = q[1]
			var ours: float = one.get("works: before people", 0.0) + one.get("works: after people", 0.0) + one.get("works: the sheet", 0.0) + one.get("mill: air", 0.0) + one.get("works: a machine comes from the millwright", 0.0)
			var f := int(round((p.y - 1.65) / 7.0)) * 7
			var s: Array = floors.get(f, [0, 0.0, 0.0, 0.0, {}])
			s[0] += 1
			s[1] += ours
			s[2] = maxf(s[2], ours)
			s[3] += one.get("- people", 0.0)
			for k: String in one:
				if k.begins_with("works") or k.begins_with("mill") or k == "- people" or k == "- heads and what they run":
					var v: Array = s[4].get(k, [0.0, 0.0])
					v[0] += one[k]
					v[1] = maxf(v[1], one[k])
					s[4][k] = v
			floors[f] = s
			worst.append([ours, now, p, one])
			if worst.size() > 400:
				worst.sort_custom(func(x, y): return x[0] > y[0])
				worst.resize(12)
			# ---- what is heard
			if a.has("ear"):
				most = maxi(most, _hears(mill, now, room, heard, hums))
	print("how light it is before the eye, and how far that is open: ", world.sky.eye())
	if a.has("cost"):
		print("floor   frames   works, ms a frame   the longest   people, ms a frame")
		for f in floors:
			var s: Array = floors[f]
			print("%5d %8d %14.2f %17.2f %15.2f" % [f, s[0], s[1] / s[0], s[2], s[3] / s[0]])
			for k in s[4]:
				print("              %-44s %7.3f   the longest %7.2f" % [k, s[4][k][0] / s[0], s[4][k][1]])
		worst.sort_custom(func(x, y): return x[0] > y[0])
		for w in worst.slice(0, 6):
			var v := []
			for k: String in w[3]:
				if w[3][k] > 1.0: v.append("%s %.1f" % [k, w[3][k]])
			print("%.1f ms at %.1f s, at %s: %s" % [w[0], w[1], w[2].snapped(Vector3.ONE * 0.1), ", ".join(v)])
	if a.has("ear"):
		print("never more than %d at once. How often what was heard, and how loud at its loudest where one stood:" % most)
		var names := heard.keys()
		names.sort_custom(func(x, y): return heard[x][1] > heard[y][1])
		for n in names: print("   %-34s %4d times   %.3f" % [n, heard[n][0], heard[n][1]])


## Everything that has begun since the last frame, and everything that has stopped. Says how many are being heard.
static func _hears(mill: Node, now: float, room: Transform3D, heard: Dictionary, hums: Dictionary) -> int:
	var n := 0
	var ear: Vector3 = mill._ear()
	for v in mill._once:
		if not v.goes: continue
		n += 1
		if mill._t - v.since < STEP * 1.2 and not v.leaving:
			_notes(heard, v, ear)
			print("%6.2f  once  %-30s %5.1f m  loud %.2f  here %.3f%s  at %s" % [now, v.name, ear.distance_to(v.node.global_position), v.high, v.loud, "  through a wall" if v.wall > 0.5 else "", (room.affine_inverse() * v.node.global_position).snapped(Vector3.ONE * 0.1)])
	var on := {}
	for v in mill._on:
		if not v.goes: continue
		n += 1
		on[v.key] = true
		if not hums.has(v.key):
			hums[v.key] = v.name
			v.loud = v.loud
			_notes(heard, v, ear)
			print("%6.2f  on    %-30s %5.1f m  loud %.2f%s  at %s" % [now, v.name, ear.distance_to(v.at), v.loud, "  through a wall" if v.wall > 0.5 else "", (room.affine_inverse() * v.at).snapped(Vector3.ONE * 0.1)])
	for k in hums.keys():
		if not on.has(k):
			print("%6.2f  off   %s" % [now, hums[k]])
			hums.erase(k)
	return n


static func _notes(heard: Dictionary, v, ear: Vector3) -> void:
	var q: Array = heard.get(v.name, [0, 0.0])
	var at: Vector3 = v.at if v.key != 0 else v.node.global_position
	q[0] += 1
	q[1] = maxf(q[1], (v.loud if v.key == 0 else v.loud * v.reach / maxf(ear.distance_to(at), v.reach)))
	heard[v.name] = q


## With one's eyes there, looking at that.
static func _stand(game: Node, from: Vector3, to: Vector3) -> void:
	var cam: Camera3D = game.player.cam
	game.world.player_at(from - Vector3.UP * clampf(cam.global_position.y - game.world.player_spot().y, 0.4, 2.2))
	game.player.look_at_point(to)
