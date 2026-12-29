extends RefCounted
# what the trials of the film have in common (workshop only)
var d: Node
var game: Node
var w: BloomWorld
var x: RefCounted  # drill_double.gd
var id := 0
var from := Vector3.ZERO
var mid := Vector3.ZERO
var fov := 50.0
const OUT := "/tmp/claude-0/s/988394540130/scratchpad/double/film2/"

func _init(drill: Node, g: Node) -> void:
	d = drill
	game = g
	w = g.world

func script_of(path: String) -> GDScript:
	var s := GDScript.new()
	s.source_code = FileAccess.get_file_as_string(path)
	if s.reload() != OK:
		print("it does not read: ", path)
	if not game.has_meta("kept_scripts"):
		game.set_meta("kept_scripts", [])
	game.get_meta("kept_scripts").append(s)
	return s

func begins(k: String, kind_of: String, o := {}) -> bool:
	w = game.world
	x = script_of("/tmp/claude-0/s/988394540130/scratchpad/copy/copyist/godot/scripts/drill_double.gd").new(d)
	game.args["fast"] = "8"
	if not await x._to_the_works():
		return false
	w.tweak(1, "coins", 200000.0)
	id = await x._mine(k, {"class": kind_of, "worn": 0.0, "grade": 4})
	print("== ", x._how(id))
	if not await x._signs(id, k, {"ask": false}.merged(o, true)) or not await x._begins(id, k):
		return false
	game.shut_all()
	game.hud.visible = false
	w.live(false, 1.0)
	return true

## Where one stands: so far before the two of them, so far to the side, so much higher than their eyes; and how far one's eyes are open.
func stands(far := 1.7, side := 0.0, high := 0.08, up := 1.55, f := 50.0) -> void:
	var room: Dictionary = {}
	for e: Dictionary in w.exhibits():
		if String(e["name"]).get_slice("/", 0) == "copyist":
			room = e
	var way: Vector3 = room["size"].normalized()
	mid = room["at"] + way * 0.45 + Vector3(0, up, 0)
	from = mid + way * far + (-way).cross(Vector3.UP).normalized() * side + Vector3(0, high, 0)
	fov = f
	Prefs.v["fov"] = f

func eyes() -> void:
	var cam: Camera3D = game.player.cam
	w.player_at(from - Vector3.UP * clampf(cam.global_position.y - w.player_spot().y, 0.4, 2.2))
	game.player.look_at_point(mid)
	cam.fov = fov

func now() -> float:
	return float(x._of(id).get("t", -1.0))

func step() -> String:
	return x._of(id).get("words", "it is over")

## On to that second of it: quickly, and the last second of the way as it is seen. False: it is over before that.
func to(t: float) -> bool:
	game.get_viewport().disable_3d = true
	RenderingServer.render_loop_enabled = false
	var ok := false
	while true:
		var q: Dictionary = x._of(id)
		if q.is_empty() or q["over"]:
			break
		if float(q["t"]) >= t:
			ok = true
			break
		eyes()
		w.live_on(0.25 if float(q["t"]) < t - 1.2 else 0.05)
		x._listens(id)
		await game.get_tree().process_frame
	RenderingServer.render_loop_enabled = true
	return ok

func shot(name: String, n := 4) -> Image:
	var eye: Viewport = game.get_viewport()
	var t0 := Time.get_ticks_msec()
	eye.disable_3d = false
	for i in n:
		eyes()
		await game.get_tree().process_frame
	await RenderingServer.frame_post_draw
	var img := eye.get_texture().get_image()
	eye.disable_3d = true
	DirAccess.make_dir_recursive_absolute(OUT)
	img.save_png(OUT + name + ".png")
	print("== %s at %.1f s, %s, %s (%d ms)" % [name, now(), step(), w.works_second(x.lot), Time.get_ticks_msec() - t0])
	return img
