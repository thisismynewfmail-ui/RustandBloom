extends RefCounted
## The part of the self-test (`drill.gd`) about whoever was born, close to: do they stand where they look out of, is a touch felt where it lands, and what becomes of them when they are hurt. An
## eye that is shot is gone, and they are hurt there and nowhere else; an arm that is cut off falls down beside them and stays there; whoever has lost a leg goes on without it, on the ground.
##   godot --headless --path godot -- play drill=wounds seed=5 culture=0
## In a window, `drill=wounds_album out=/tmp/album` takes a picture of each of those (`who=3` of the people of that number, `male`).

var d: Node  # `drill.gd`
var game: Node


func _init(drill: Node) -> void:
	d = drill
	game = drill.game


func parts() -> Array[Callable]:
	return [_wounds] + ([_wounds_album] if String(game.args.get("drill", "")).contains("wounds_album") else [] as Array[Callable])


## Somebody grown who was not there before, some steps ahead under the open sky; and they are drawn.
func _one(off := 2.6, more := {}) -> int:
	var w: BloomWorld = game.world
	await d._outside()
	var ahead: Vector3 = (game.player.look_dir() * Vector3(1, 0, 1)).normalized()
	for turn in 8:
		if w.clear_to(w.player_spot() + Vector3(0, 0.9, 0), ahead, off + 2.0) > off + 1.0:
			break
		ahead = ahead.rotated(Vector3.UP, PI / 4.0)
	var o := {"culture": int(game.args.get("who", "0")), "male": game.args.has("male"), "age": 27.0}
	o.merge(more, true)
	var id: int = w.conjure(o, w.settle(w.player_spot() + ahead * off))
	await d._until(func(): return w.head_of(id) != Vector3.ZERO, 40.0)
	await d._wait(1.0)
	return id


func _hurts(id: int) -> String:
	return ", ".join(Array(game.world.person(id).get("hurts", [])))


## What F7 knows of them, whenever the simulation has a moment for it.
func _inner(id: int) -> Dictionary:
	var v := {}
	await d._until(func(): v.assign(game.world.inner(id)); return v.has("eye"), 5.0)
	return v


func _wounds() -> void:
	var w: BloomWorld = game.world
	var id := await _one()
	if not d._check("there is somebody to be looked at", id > 1 and w.head_of(id) != Vector3.ZERO):
		return
	# the world thinks they look out of their eyes, and that is where their eyes are
	var off := 9.0
	for i in 12:
		var v := await _inner(id)
		off = minf(off, Vector3(v.get("eye", Vector3.ZERO)).distance_to(w.face_of(id)))
		await d._wait(0.1)
	d._check("what they see they see from where their face is (%.2f m from it)" % off, off < 0.32)
	# an eye
	w.tweak(id, "hurt eye_l shot", 16.0)
	d._check("an eye that has been shot is what is hurt: %s" % _hurts(id), await d._until(func(): return _hurts(id).contains("left eye"), 4.0))
	var eyes: Vector2 = (await _inner(id)).get("eyes", Vector2.ONE)
	d._check("and they see nothing with it, and as well as ever with the other (%.1f and %.1f)" % [eyes.x, eyes.y], minf(eyes.x, eyes.y) < 0.3 and maxf(eyes.x, eyes.y) > 0.7)
	var act: String = (await _inner(id)).get("react", "")
	d._check("they do something about it: %s, %s" % [act.to_lower(), w.person(id).get("status", "")], act != "None" and act != "")
	# an arm, below the elbow
	var lay: int = w.vitals().get("strewn", 0)
	w.tweak(id, "hurt forearm_r edge", 240.0)
	d._check("an arm that is cut off is gone: %s" % _hurts(id), await d._until(func(): return _hurts(id).contains("missing"), 4.0))
	d._check("and lies about", await d._until(func(): return w.vitals().get("strewn", 0) > lay, 4.0))
	# a leg
	w.tweak(id, "hurt shin_l edge", 260.0)
	d._check("and so does a leg", await d._until(func(): return w.vitals().get("strewn", 0) > lay + 1, 4.0))
	d._check("nobody stands on one leg for long", await d._until(func(): return w.inner(id).get("stance", "Stand") != "Stand", 8.0))
	# and whoever is dead stays where they are
	w.tweak(id, "kill", 1.0)
	d._check("dead, they lie there", await d._until(func(): return not w.person(id).get("alive", true) and w.inner(id).get("stance", "Down") in ["Down", "Lie"], 6.0))
	await d._wait(1.0)


func _wounds_album() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	var out: String = game.args.get("out", "user://photos")
	var shot := func(n: String) -> void:
		for i in 3:
			await RenderingServer.frame_post_draw
		game.get_viewport().get_texture().get_image().save_png("%s/%s.png" % [out, n])
		d._because(n)
	game.hud.visible = false
	w.set_time(11.0, 0.35)
	w.pin_weather({"cloud": 0.1, "temp": 18.0})
	w.garden(true)
	await d._press("stow")
	var far := float(game.args.get("off", "1.9"))
	# (whoever it is goes somewhere else as soon as they can, and one stays before them)
	var see := func(id: int, secs: float, low := 0.55, up := 0.0) -> void:
		var t := Time.get_ticks_msec()
		while Time.get_ticks_msec() - t < secs * 1000.0:
			var h: Vector3 = w.head_of(id)
			if h != Vector3.ZERO:
				var q: Vector3 = w.beside(id, far)
				if (q - w.player_spot()).length() > 0.7:
					w.player_at(q)
				p.look_at_point(h - Vector3(0, low, 0))
			await game.get_tree().process_frame
	var all := [["eye", "hurt eye_l shot", 16.0], ["shoulder", "hurt uparm_r shot", 45.0], ["shock", "hurt belly shock", 40.0], ["arm", "hurt forearm_r edge", 240.0], ["leg", "hurt shin_l edge", 260.0], ["burn", "hurt chest fire", 40.0], ["dead", "kill", 1.0]]
	var some := String(game.args.get("some", "")).split(",", false)
	for q: Array in all.filter(func(v): return some.is_empty() or v[0] in some):
		# somebody else for each of them
		w.garden(true)
		var id := await _one(2.2)
		await see.call(id, 1.2)
		await shot.call("%s_before" % q[0])
		w.garden(false)
		w.tweak(id, q[1], q[2])
		for i in 5:
			await see.call(id, [0.12, 0.25, 0.5, 1.2, 3.0][i])
			await shot.call("%s_%d" % [q[0], i])
		w.garden(true)
		w.tweak(id, "kill", 1.0)
	w.garden(false)
	game.hud.visible = true
