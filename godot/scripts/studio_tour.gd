extends RefCounted
## A scrap works in a real town, as it goes on, from places in its own room or before its machines. (On foot it is a long way down.)
## tools/shot.sh /abs/out.png 960x540 res://scenes/main.tscn -- shot=/abs/out.png play seed=5 culture=2 hour=14 tour at=undoer.a t=0,5,10 cols=3
## `at`, `to`, `yaw`, `far`, `walk`, `tune`, `list` and all of that as in `studio_works.gd`; `settle=20`: so many seconds it has gone on by then, with somebody looking on; `hud=1` with what one
## sees besides. `culture=2` is the municipal one, `culture=3` the black one; `of=` a town of that people wherever one began.
##
## Run it with `SHOT_FPS=20`: every frame is a twentieth of a second, however long it takes to draw, and the world goes on by hand, so much with every frame.

const Works := preload("res://scripts/studio_works.gd")
const STEP := 0.05


static func run(game: Node, a: Dictionary) -> void:
	var world: BloomWorld = game.world
	var l := {}
	for n in ["recycling centre", "reclamation yard"]:
		if l.is_empty():
			l = world.lot_near(n, int(a.get("of", a.get("culture", "-1"))))
	if l.is_empty():
		print("there is none")
		return
	print("\"%s\" in %s" % [l["name"], l["place"]])
	world.garden(false)
	world.god(true)
	world.live(false, 1.0)
	game.hud.visible = a.has("hud")
	var eye: Viewport = game.get_viewport()
	eye.disable_3d = true
	# ---- before its door, until it has been seen there; and until the ground under it is there
	var t0 := Time.get_ticks_msec()
	world.player_at(l["entry"] + Vector3(0, 0.6, 0))
	var n := 0
	while Time.get_ticks_msec() - t0 < int(a.get("wait", "240")) * 1000:
		world.player_at(l["entry"] + Vector3(0, 0.6, 0))
		if n % 4 == 0:
			world.live_on(STEP)
		await game.get_tree().process_frame
		n += 1
		if world.exhibits().size() > 1 and world.frame(0.0, game.player.cam.global_position) == 0:
			break
	if world.exhibits().size() < 2:
		print("nobody has seen anything of it")
		return
	var places := Works.places_of(world, a)
	print("one stands before it after %d ms" % (Time.get_ticks_msec() - t0))
	Works.tuned(world, String(a.get("tune", "")))
	# ---- so long it has gone on with somebody there
	var now := 0.0
	var long := float(a.get("settle", "20"))
	while now < long:
		_stand(game, places[0][0], places[0][1])
		world.live_on(STEP)
		await game.get_tree().process_frame
		now += STEP
	t0 = Time.get_ticks_msec()
	while Time.get_ticks_msec() - t0 < 90000 and (world.frame(0.0, game.player.cam.global_position) > 0 or world.cast_size().y > 0):
		_stand(game, places[0][0], places[0][1])
		await game.get_tree().process_frame
	print("%s, bodies %s" % [world.heads_ready(), world.cast_size()])
	# ---- and now
	var times := Array(String(a.get("t", "0")).split(",")).map(func(s): return float(s))
	var pics := []
	now = 0.0
	world.laps()
	n = 0
	for i in times.size():
		eye.disable_3d = true
		while now < times[i] - 0.001:
			_stand(game, places[0][0] + places[0][2] * (now / maxf(times[-1], 0.01)), places[0][1])
			world.live_on(STEP)
			await game.get_tree().process_frame
			now += STEP
			n += 1
		for j in places.size():
			eye.disable_3d = false
			for k in 6:
				_stand(game, places[j][0] + places[j][2] * (now / maxf(times[-1], 0.01)), places[j][1])
				await game.get_tree().process_frame
			await RenderingServer.frame_post_draw
			pics.append(eye.get_texture().get_image())
	if a.has("cost"):
		for q in world.laps():
			if q[1] / maxf(n, 1) > 0.02:
				print("%s: %.3f ms a frame, the longest %.2f" % [q[0], q[1] / maxf(n, 1), q[2]])
	Works.sheet_of(pics, places.size(), int(a.get("cols", str(mini(3, pics.size()))))).save_png(a["shot"])


## With one's eyes there, looking at that.
static func _stand(game: Node, from: Vector3, to: Vector3) -> void:
	var cam: Camera3D = game.player.cam
	game.world.player_at(from - Vector3.UP * clampf(cam.global_position.y - game.world.player_spot().y, 0.4, 2.2))
	game.player.look_at_point(to)
