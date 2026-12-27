extends RefCounted
## Somebody who was made, at work: between the shelves at three in the morning, along a gutter, behind a counter.
## tools/shot.sh /abs/out.png 1600x900 res://scenes/main.tscn -- shot=/abs/out.png play seed=5 culture=2 hour=3 lot=library back=-5 live bare=1 work=
##
## Whoever is looked for is near (`within=30` metres) and in sight, and the line under their name has these words in it: `work=book`, `work=window`,
## `work=wiping_a_table`; with nothing after it, any android there is. They are waited for, `for=90` seconds at the most; then one stands `off=2.6`
## metres in front of them, `round=35` degrees to the side, and goes on looking for `watch=1.5` seconds. `frames=4` makes that many pictures, `every=0.8`
## seconds apart: out_0.png, out_1.png and so on. `speed=4` lets the hours go by faster until they are found. What everybody in sight is doing is
## printed whenever that changes, and what they say, so that one knows what there is to ask for.


static func run(game: Node, args: Dictionary) -> void:
	var world: Node = game.world
	var words := String(args.get("work", "")).replace("_", " ")
	var within := float(args.get("within", "30"))
	world.garden(false)
	world.god(true)
	world.live(true, float(args.get("speed", "1")))
	var known := {}
	var found := 0
	var t := Time.get_ticks_msec()
	while found == 0 and Time.get_ticks_msec() - t < float(args.get("for", "90")) * 1000.0:
		found = _look(world, words, within, known, (Time.get_ticks_msec() - t) * 0.001)
		await game.get_tree().process_frame
	world.live(true, 1.0)
	if found == 0:
		print("nobody here is at that")
		return
	var n := int(args.get("frames", "1"))
	for i in n:
		var t1 := Time.get_ticks_msec()
		var secs := float(args.get("watch", "1.5")) if i == 0 else float(args.get("every", "0.8"))
		while Time.get_ticks_msec() - t1 < secs * 1000.0:
			_stand(game, found, args)
			_look(world, words, within, known, (Time.get_ticks_msec() - t) * 0.001)
			await game.get_tree().process_frame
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
			print("%6.1f s  %s: %s" % [at, f["name"], f["doing"]])
		if found == 0 and (words == "" or String(f["doing"]).contains(words)):
			found = id
	return found


## In front of them, a little to the side, with one's eyes on their hands and their face.
static func _stand(game: Node, id: int, args: Dictionary) -> void:
	var world: Node = game.world
	var head: Vector3 = world.face_of(id)
	if head == Vector3.ZERO:
		return
	var off := float(args.get("off", "2.6"))
	var ahead: Vector3 = world.beside(id, off) - head
	ahead.y = 0.0
	var out := ahead.normalized().rotated(Vector3.UP, deg_to_rad(float(args.get("round", "35"))))
	var spot: Vector3 = world.settle(head + out * off - Vector3(0, float(args.get("eyes", "1.5")), 0))
	world.player_at(spot)
	game.player.look_at_point(head - Vector3(0, float(args.get("low", "0.35")), 0))
