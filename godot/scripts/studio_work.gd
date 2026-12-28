extends RefCounted
## Somebody who was made, at work: between the shelves at three in the morning, along a gutter, behind a counter.
## tools/shot.sh /abs/out.png 1600x900 res://scenes/main.tscn -- shot=/abs/out.png play seed=5 culture=2 hour=3 lot=library back=-5 live bare=1 work=
##
## Whoever is looked for is near (`within=30` metres), and the line under their name has these words in it: `work=book`, `work=window`,
## `work=wiping_a_table`; with nothing after it, any android there is. One goes from one to the next until one of them is at that, `for=90` seconds at the
## most; then one stands `off=2.6` metres in front of them, `round=35` degrees to the side, and goes on looking for `watch=1.5` seconds. `frames=4` makes that many pictures, `every=0.8`
## seconds apart: out_0.png, out_1.png and so on. What everybody in sight is doing is printed whenever that changes, with the number each of them has
## in the books, so that one knows what there is to ask for.
##
## The world is held from the first moment (`_photograph` in game.gd) and let go on by hand, so much of it with every frame. So it is three o'clock when
## three o'clock was asked for, however long everything takes to draw, and nobody walks out of their picture. While nobody is found the frames run without
## a world in them (they do have to run: see docs/TESTING.md).


static func run(game: Node, args: Dictionary) -> void:
	var world: Node = game.world
	var words := String(args.get("work", "")).replace("_", " ")
	var within := float(args.get("within", "30"))
	world.garden(false)
	world.god(true)
	world.live(false, 1.0)
	var known := {}
	var found := 0
	var t := 0.0
	var eye := game.get_viewport()
	eye.disable_3d = true
	var from: Vector3 = world.player_spot()
	var went := 0
	while found == 0 and t < float(args.get("for", "90")):
		if fmod(t, 6.0) == 0.0:
			# (from one of them to the next, for as long as that takes: between those shelves nobody is seen from the door)
			var there: Array = world.people().filter(func(p: Dictionary) -> bool: return p["at"].distance_to(from) < within and not world.droid(p["id"]).is_empty())
			there.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a["id"] < b["id"])
			if not there.is_empty():
				_stand(game, there[went % there.size()]["id"], args)
				went += 1
		world.live_on(0.25)
		t += 0.25
		found = _look(world, words, within, known, t)
		await game.get_tree().process_frame
	if found == 0:
		eye.disable_3d = false
		print("nobody here is at that")
		return
	var n := int(args.get("frames", "1"))
	for i in n:
		eye.disable_3d = true
		var upto := t + (float(args.get("watch", "1.5")) if i == 0 else float(args.get("every", "0.8")))
		while t < upto:
			world.live_on(0.1)
			t += 0.1
			_stand(game, found, args)
			_look(world, words, within, known, t)
			await game.get_tree().process_frame
		# (and now nobody stirs; and whatever takes some frames to turn up has them)
		eye.disable_3d = false
		for k in 6:
			_stand(game, found, args)
			await game.get_tree().process_frame
		print("%6.1f s  %d, %s" % [t, found, known[found]["did"]])
		if n > 1:
			await RenderingServer.frame_post_draw
			game.get_viewport().get_texture().get_image().save_png(String(args["shot"]).replace(".png", "_%d.png" % i))


## Who of those in sight is at it. And a line for whoever has begun something else since.
static func _look(world: Node, words: String, within: float, known: Dictionary, at: float) -> int:
	var found := 0
	for f in world.faces(within):
		var id: int = f["id"]
		if not known.has(id):
			known[id] = {"made": not world.droid(id).is_empty(), "did": ""}
		if not known[id]["made"]:
			continue
		if known[id]["did"] != f["doing"]:
			known[id]["did"] = f["doing"]
			print("%6.1f s  %s %d: %s" % [at, f["name"], id, f["doing"]])
		if found == 0 and (words == "" or String(f["doing"]).contains(words)):
			found = id
	return found


## In front of them, a little to the side, with one's eyes on their hands and their face: on the same floor, as far off as was asked for, and with
## nothing in between. If there is no room on that side of them, then on another.
static func _stand(game: Node, id: int, args: Dictionary) -> void:
	var world: Node = game.world
	var head: Vector3 = world.face_of(id)
	if head == Vector3.ZERO:
		return
	var feet: Vector3 = world.feet_of(id)
	var off := float(args.get("off", "2.6"))
	var ahead: Vector3 = world.beside(id, off) - feet
	ahead.y = 0.0
	var best := Vector3.ZERO
	var least := INF
	for k: float in [1.0, -1.0, 2.4, -2.4, 4.0, -4.0]:
		var spot: Vector3 = world.settle(feet + ahead.normalized().rotated(Vector3.UP, deg_to_rad(float(args.get("round", "35")) * k)) * off)
		var eye := spot + Vector3(0, float(args.get("eyes", "1.6")), 0)
		var way := head - eye
		var much := absf(Vector2(spot.x - feet.x, spot.z - feet.z).length() - off) + 0.08 * absf(k)
		if absf(spot.y - feet.y) > 0.7:
			much += 4.0
		if world.clear_to(eye, way.normalized(), way.length()) < way.length() - 0.3:
			much += 8.0
		if much < least:
			least = much
			best = spot
	world.player_at(best)
	game.player.look_at_point(head - Vector3(0, minf(float(args.get("low", "0.35")), (head.y - feet.y) * 0.5), 0))
