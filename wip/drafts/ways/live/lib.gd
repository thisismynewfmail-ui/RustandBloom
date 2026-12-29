extends RefCounted
## What every one of those things needs.
var d: Node
var game: Node
var w: BloomWorld
var pics := []
var OUT := "/tmp/claude-0/s/988394540130/scratchpad/mill/ways/pics/"

func _init(drill: Node, g: Node) -> void:
	d = drill
	game = g
	w = g.world

## The hands of the self-test, as they are written now. (Never by ResourceLoader.CACHE_MODE_IGNORE: that does not bring a new script, it reads the one there is anew in its place, and throws away its functions while
## they are running. The engine falls over that, at once or ten minutes later: mill/ways/engine/c.gd)
func mill() -> RefCounted:
	var s := GDScript.new()
	s.source_code = FileAccess.get_file_as_string("res://scripts/drill_mill.gd")
	s.reload()
	return s.new(d)

func room(p: Vector3) -> Vector3:
	return w.works_spot(p, false)

## Eyes there (in the house's own room), looking at that.
func stand(from: Vector3, to: Vector3) -> void:
	var cam: Camera3D = game.player.cam
	w.player_at(room(from) - Vector3.UP * clampf(cam.global_position.y - w.player_spot().y, 0.4, 2.2))
	game.player.look_at_point(room(to))

## So many seconds by hand, with somebody looking on.
func goes_on(secs: float, from: Vector3, to: Vector3) -> void:
	w.live(false, 1.0)
	var t := 0.0
	while t < secs:
		stand(from, to)
		w.live_on(0.05)
		await game.get_tree().process_frame
		t += 0.05

func ready_there(from: Vector3, to: Vector3, most := 60.0) -> void:
	var t := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t < most * 1000 and (Time.get_ticks_msec() - t < 400 or w.frame(0.0, game.player.cam.global_position) > 0 or w.cast_size().y > 0):
		stand(from, to)
		await game.get_tree().process_frame

var size := Vector2i(800, 450)

func shot(from: Vector3, to: Vector3) -> void:
	var eye: Viewport = game.get_viewport()
	game.get_window().size = size
	eye.disable_3d = false
	for k in 5:
		stand(from, to)
		await game.get_tree().process_frame
	await RenderingServer.frame_post_draw
	pics.append(eye.get_texture().get_image())
	eye.disable_3d = true
	game.get_window().size = Vector2i(480, 270)

func shot_as_is() -> void:
	var eye: Viewport = game.get_viewport()
	game.get_window().size = size
	eye.disable_3d = false
	for k in 3:
		await game.get_tree().process_frame
	await RenderingServer.frame_post_draw
	pics.append(eye.get_texture().get_image())
	eye.disable_3d = true
	game.get_window().size = Vector2i(480, 270)

func save(name: String, cols: int) -> void:
	if pics.is_empty():
		return
	var s: Vector2i = pics[0].get_size()
	var rows := ceili(pics.size() / float(cols))
	var img := Image.create(s.x * cols, s.y * rows, false, pics[0].get_format())
	for i in pics.size():
		img.blit_rect(pics[i], Rect2i(Vector2i.ZERO, s), Vector2i(i % cols * s.x, i / cols * s.y))
	img.save_png(OUT + name + ".png")
	pics = []
	print("== picture ", OUT + name + ".png")

func costs(frames: int, name := "") -> void:
	for q in w.laps():
		if q[1] / maxf(frames, 1) > 0.02 or String(q[0]).begins_with("works"):
			print("%s%s: %.3f ms a frame, the longest %.2f" % [name, q[0], q[1] / maxf(frames, 1), q[2]])
