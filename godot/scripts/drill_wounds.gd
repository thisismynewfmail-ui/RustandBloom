extends RefCounted
## The part of the self-test (`drill.gd`) about whoever was born, close to: are their eyes on what they look at (`drill=glances`), do they stand where they look out of, is a touch felt where it lands, and what becomes of them when they are hurt. An
## eye that is shot is gone, and they are hurt there and nowhere else; an arm that is cut off falls down beside them and stays there; whoever has lost a leg goes on without it, on the ground.
## And `drill=hole`: whoever wants to get to one gets there through a hole that is one block high, on the ground or a block up, on all fours, and stands up behind it.
##   godot --headless --path godot -- play drill=glances,wounds,hole seed=5 culture=0
## In a window, `drill=wounds_album out=/tmp/album` takes a picture of each of those (`who=3` of the people of that number, `male`), and `drill=hole_album` of the way through (with
## `--fixed-fps 20`: then the world goes on by hand, a step with every picture, however long that takes to draw).

var d: Node  # `drill.gd`
var game: Node


func _init(drill: Node) -> void:
	d = drill
	game = drill.game


func parts() -> Array[Callable]:
	var asked := String(game.args.get("drill", ""))
	return [_glances, _wounds, _hole] + ([_wounds_album] if asked.contains("wounds_album") else [] as Array[Callable]) + ([_hole_album] if asked.contains("hole_album") else [] as Array[Callable])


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


## An axe, until it is off. (Not every blow takes a limb off: that is up to the dice, and to whoever swings it.)
func _off(id: int, part: String, n: int) -> bool:
	for go in 12:
		game.world.tweak(id, "hurt %s edge" % part, 260.0)
		if await d._until(func(): return game.world.vitals().get("strewn", 0) > n, 0.6):
			return true
	return false


## What F7 knows of them, whenever the simulation has a moment for it.
func _inner(id: int) -> Dictionary:
	var v := {}
	await d._until(func(): v.assign(game.world.inner(id)); return v.has("eye"), 5.0)
	return v


## Everybody within forty steps who was born, one after the other, whatever they are about: what the simulation says they look at is what the eyes in their face are turned to. (The head does most of the way
## there and the eyes the rest of it, so the face alone may be a good way off for whoever looks down at their work.)
func _glances() -> void:
	var w: BloomWorld = game.world
	var here: Vector3 = w.player_spot()
	# (whoever was made has a neck of their own, and lenses, and looks at things as it suits them)
	var near: Array = w.people().filter(func(q): return Vector3(q["at"]).distance_to(here) < 40.0 and not w.person(q["id"]).get("droid", false))
	near.sort_custom(func(a, b): return Vector3(a["at"]).distance_to(here) < Vector3(b["at"]).distance_to(here))
	var faces := []
	var eyes := []
	var gone := 0
	for q: Dictionary in near.slice(0, int(game.args.get("glances", "10"))):
		if w.look_out_of(q["id"]) != "":
			continue
		await d._wait(0.4)
		var f := []
		var e := []
		for i in 30:
			var v: Dictionary = w.host_eyes()
			if v.has("glance") and v.has("basis"):
				f.append(rad_to_deg((-Basis(v["basis"]).z).angle_to(v["look"])))
				e.append(rad_to_deg(Vector3(v["glance"]).angle_to(v["look"])))
			await d._wait(0.05)
		if f.size() < 10:
			continue
		f.sort()
		e.sort()
		gone += 1
		faces.append(f[f.size() / 2])
		eyes.append(e[e.size() / 2])
		if game.args.has("tell"):
			print("        %-26s face %3.0f, eyes %3.0f degrees off (at worst %3.0f and %3.0f): %s, %s" % [q["name"], f[f.size() / 2], e[e.size() / 2], f[-1], e[-1], q["status"], w.inner(q["id"]).get("stance", "")])
	w.back_to_oneself()
	faces.sort()
	eyes.sort()
	d._check("the eyes of %d people are on what they look at (%.0f degrees off, mostly, and their faces %.0f)" % [gone, eyes[gone / 2] if gone else 180.0, faces[gone / 2] if gone else 180.0], gone > 3 and eyes[gone / 2] < 6.0 and faces[gone / 2] < 35.0)
	d._check("and so are those of whoever is worst at it (%.0f degrees)" % (eyes[-1] if gone else 180.0), gone > 3 and eyes[-1] < 20.0)
	await d._ground()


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
	var lies: bool = await _off(id, "forearm_r", lay)
	d._check("an arm that is cut off is gone: %s" % _hurts(id), await d._until(func(): return _hurts(id).contains("missing right forearm"), 4.0))
	d._check("and lies about", lies)
	# a leg
	if not d._check("and so does a leg", await _off(id, "shin_l", lay + 1) and await d._until(func(): return _hurts(id).contains("missing left shin"), 4.0)):
		d._because("%s; %s, %.0f m off, %s; %s" % [w.person(id).get("status", ""), w.inner(id), w.player_spot().distance_to(w.feet_of(id)), "alive" if w.person(id).get("alive", false) else "dead", _hurts(id)])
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
	if "senses" in some:
		# (what F7 draws of what somebody sees and feels, held against where their face is: from in front, and from one side)
		var one := await _one(2.4)
		for k in 2:
			await d._press("debug")
		for i in 3:
			var from: Vector3 = [w.beside(one, 2.4), w.feet_of(one) + Vector3(2.6, 0, 0.6), w.feet_of(one) + Vector3(-1.4, 0, 2.6)][i]
			w.player_at(w.settle(from))
			for k in 30:
				p.look_at_point(w.head_of(one) - Vector3(0, 0.3, 0))
				await game.get_tree().process_frame
			await shot.call("senses_%d" % i)
		await d._press("debug")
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


## A long room of stone up in the air, with a wall across the middle of it, two blocks thick, and one opening in that, one block high and `up` blocks over the floor. Where one stands in it, on this side.
func _room(up: int) -> Vector3i:
	var w: BloomWorld = game.world
	var at := Vector3i(w.player_spot().floor()) + Vector3i(0, 26, 0)
	w.fill(at + Vector3i(-4, -1, -9), at + Vector3i(4, 5, 9), "stone")
	w.fill(at + Vector3i(-3, 0, -8), at + Vector3i(3, 5, 8), "air")
	w.fill(at + Vector3i(-3, 0, 0), at + Vector3i(3, 5, 1), "stone")
	w.fill(at + Vector3i(0, up, 0), at + Vector3i(0, up, 1), "air")
	return at


## Somebody on the far side, who is to come to where one is.
func _behind(at: Vector3i, o := {}) -> int:
	var w: BloomWorld = game.world
	w.player_at(Vector3(at) + Vector3(0.5, 0.1, -5.5))
	await d._wait(1.0)
	var way := {"culture": int(game.args.get("who", "0")), "male": game.args.has("male"), "age": 27.0}
	way.merge(o, true)
	var id: int = w.conjure(way, Vector3(at) + Vector3(0.5, 0.0, 6.5))
	await d._until(func(): return w.head_of(id) != Vector3.ZERO, 40.0)
	await d._wait(0.5)
	return id


func _hole() -> void:
	var w: BloomWorld = game.world
	await d._outside()
	for up in [0, 1]:
		var at := _room(up)
		var id := await _behind(at, {"male": up == 1})
		var tall: float = w.head_of(id).y - w.feet_of(id).y
		w.order(id, "follow")
		var low := 0
		var worst := 9.0
		var t := Time.get_ticks_msec()
		while Time.get_ticks_msec() - t < 30000 and w.feet_of(id).z > at.z - 1.5:
			var z: float = w.feet_of(id).z - at.z
			if z > 0.3 and z < 1.7:
				low += int(w.inner(id).get("stance", "") == "Crawl")
				# (the crown of their head, and what is over it)
				worst = minf(worst, at.y + up + 1.0 - w.head_of(id).y)
			await d._wait(0.05)
		var there: Vector3 = w.feet_of(id) - Vector3(at)
		d._check("somebody of %.2f m comes through a hole one block high%s (%s)" % [tall, ", a block up in the wall" if up else "", there.snapped(Vector3.ONE * 0.1)], there.z < -1.0)
		d._check("on all fours, and with their head under the top of it (%.2f m to spare)" % worst, low > 3 and worst > -0.05)
		d._check("and stands up behind it", await d._until(func(): return w.inner(id).get("stance", "") == "Stand", 4.0))
		w.tweak(id, "kill", 1.0)
	await d._outside()


func _hole_album() -> void:
	var w: BloomWorld = game.world
	var out: String = game.args.get("out", "user://photos")
	await d._outside()
	w.set_time(11.0, 0.35)
	w.pin_weather({"cloud": 0.1, "temp": 18.0})
	game.hud.visible = false
	for up in [0, 1]:
		var at := _room(up)
		# (cut open on one side, for whoever looks on)
		w.fill(at + Vector3i(4, 0, -8), at + Vector3i(4, 5, 8), "air")
		w.fill(at + Vector3i(-3, 5, -8), at + Vector3i(4, 5, 8), "air")
		w.fill(at + Vector3i(1, 0, 0), at + Vector3i(3, 5, 1), "air")
		w.fill(at + Vector3i(1, 0, -8), at + Vector3i(4, 0, 8), "air")
		w.fill(at + Vector3i(1, -1, -8), at + Vector3i(4, -1, 8), "air")
		var id := await _behind(at, {})
		var eye := Camera3D.new()
		game.add_child(eye)
		eye.fov = 50.0
		eye.global_position = Vector3(at) + Vector3(4.6, 1.5, 1.6)
		eye.look_at(Vector3(at) + Vector3(0.5, 0.7 + 0.5 * up, 1.4))
		eye.current = true
		w.live(false, 1.0)
		for i in 10:
			await game.get_tree().process_frame
		w.order(id, "follow")
		var n := 0
		for i in 400:
			w.live_on(0.05)
			await game.get_tree().process_frame
			var z: float = w.feet_of(id).z - at.z
			if z < -1.8:
				break
			if z < 3.6 and i % 3 == 0:
				await RenderingServer.frame_post_draw
				game.get_viewport().get_texture().get_image().save_png("%s/hole%d_%02d.png" % [out, up, n])
				n += 1
		w.live(true, 1.0)
		eye.queue_free()
		game.player.cam.current = true
		w.tweak(id, "kill", 1.0)
	game.hud.visible = true
