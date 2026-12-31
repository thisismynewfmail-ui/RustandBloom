extends RefCounted
## The part of the self-test (`drill.gd`) about minds that are a language model's, and about looking out of somebody else's eyes: with the keys, as it is done in
## the game. `drill=minds`: F6, somebody is chosen, True LLM Mode is switched on for them and for nobody else, off, and on again; their folder. `drill=eyes`: Background /
## idle, the glass (L), wherever they go; and they die; and back.
##   godot --headless --path godot -- play drill=minds,eyes seed=5 culture=0 mind=http://127.0.0.1:5080/v1
## With `mind=` somebody has to answer there (`tools/stand_in.py`, also `--mode weak` or `--mode toolless`); without it, nobody does, and everything but the thoughts has to be as it
## should all the same.

var d: Node  # `drill.gd`
var game: Node
var _who := 0


func _init(drill: Node) -> void:
	d = drill
	game = drill.game


func parts() -> Array[Callable]:
	# (the album only if it is asked for: it wants a window)
	return [_minds, _eyes] + ([_minds_album] if String(game.args.get("drill", "")).contains("minds_album") else [] as Array[Callable])


## Somebody grown, near by, who is up and about.
func _somebody(but := 0) -> int:
	var w: BloomWorld = game.world
	for i in 40:
		var id: int = w.who_near(i)
		if id < 2 or id == but:
			continue
		var p: Dictionary = w.person(id)
		# (whoever sleeps is asked nothing until they wake)
		if not p.is_empty() and p["alive"] and p["adult"] and not p["droid"] and not p["status"].begins_with("sleeping") and w.head_of(id) != Vector3.ZERO:
			return id
	return 0


func _page() -> String:
	return String(game.screen.name) if game.screen else ""


func _stands(k: String) -> bool:
	return game.screen != null and game.screen._hot.any(func(h): return h[1] == k)


## F6, and that one is chosen.
func _choose(id: int) -> bool:
	if _page() != "admin":
		await d._press("admin")
	if not d._check("%s opens the overseer's view" % Prefs.hint("admin"), await d._until(func(): return _page() == "admin", 4.0)):
		return false
	game.screen._choose(id)
	return await d._until(func(): return _stands("llm") and _stands("eyes"), 4.0)


func _minds() -> void:
	var w: BloomWorld = game.world
	await d._until(func(): return _somebody() > 0, 20.0)
	var id := _somebody()
	if not d._check("there is somebody about", id > 0):
		return
	_who = id
	var other := _somebody(id)
	var n: String = w.person(id)["name"]
	d._check("nobody has a model for a mind to begin with", w.true_minds().is_empty() and not w.true_llm_of(id)["on"])
	d._check("the page of whoever is chosen has a key for it, and one for looking out of them (%s)" % n, await _choose(id))
	d._push("llm")
	d._check("pressed, it is on for them", await d._until(func(): return w.true_llm_of(id).get("on", false), 4.0))
	d._check("and for nobody else", other == 0 or not w.true_llm_of(other).get("on", true))
	d._check("they remember where they come from (%d things)" % w.true_llm_of(id).get("memories", 0), w.true_llm_of(id).get("memories", 0) > 2)
	game.screen.leaf = 3
	await d._wait(0.3)
	if game.args.has("mind"):
		d._check("they are asked, and answer", await d._until(func(): return w.true_llm_of(id).get("thoughts", 0) > 0, 40.0))
		d._because(MindCard.state(w.true_llm_of(id), w.person(id)["status"]))
		d._check("and go on thinking", await d._until(func(): return w.true_llm_of(id).get("asked", 0) > 3, 90.0))
		var m: Dictionary = w.true_llm_of(id)
		d._because("%s; asked %d, stirred %.2f, rests %.1f s, about \"%s\"" % [w.person(id)["status"], m.get("asked", 0), m.get("stir", 0.0), m.get("rest", 0.0), m.get("why", "")])
	else:
		d._check("nobody answers, and the page says so (%s)" % MindCard.state(w.true_llm_of(id)), await d._until(func(): return not w.true_llm_of(id).get("up", true), 30.0))
	var wrong: String = await game.keep(true)
	d._check("the world is written down %s" % wrong, wrong == "")
	var f: String = w.true_llm_of(id).get("folder", "")
	await d._until(func(): return w.true_llm_of(id).get("folder", "") != "", 3.0)
	f = _folder(id)
	d._check("and they have a folder: %s" % f, f != "")
	for q: String in ["config.json", "mind.json", "memories.json"]:
		var j = JSON.parse_string(FileAccess.get_file_as_string("%s/%s/%s" % [Worlds.MINDS, f, q])) if f != "" else null
		d._check("with %s in it, that can be read" % q, j != null)
	d._push("llm")
	d._check("pressed again, they go on by themselves", await d._until(func(): return not w.true_llm_of(id).get("on", true), 4.0))
	d._check("and what they remember is kept", w.true_llm_of(id).get("kept", false) and w.true_llm_of(id).get("memories", 0) > 2)
	d._push("llm")
	d._check("and on again", await d._until(func(): return w.true_llm_of(id).get("on", false), 4.0))
	await d._press("admin")
	d._check("%s shuts it" % Prefs.hint("admin"), await d._until(func(): return _page() == "", 3.0))


## In a window: what F6 has to say of them, the world out of their eyes, and the glass before it. `out=/somewhere`
##   xvfb-run -a -s "-screen 0 1600x900x24" godot --path godot --rendering-driver vulkan --audio-driver Dummy --resolution 1600x900 -- play drill=minds_album out=/tmp mind=...
func _minds_album() -> void:
	var w: BloomWorld = game.world
	var out: String = game.args.get("out", "user://photos")
	var shot := func(n: String) -> void:
		for i in 3:
			await RenderingServer.frame_post_draw
		game.get_viewport().get_texture().get_image().save_png("%s/%s.png" % [out, n])
		d._because(n)
	await d._until(func(): return _somebody() > 0, 60.0)
	var id := _somebody()
	if game.args.has("droid"):
		id = w.droid_make({"class": game.args["droid"], "model": 0, "grade": 4}, w.settle(w.player_spot() + game.player.look_dir() * 2.0))
		await d._until(func(): return w.head_of(id) != Vector3.ZERO, 60.0)
	await _choose(id)
	await d._wait(2.0)
	await shot.call("f6_off")
	if not game.args.has("wits"):
		d._push("llm")
		await d._until(func(): return w.true_llm_of(id).get("asked", 0) > int(game.args.get("asked", "6")), 240.0)
	game.screen.leaf = 3
	await d._wait(1.0)
	await shot.call("f6_on")
	d._push("eyes")
	await d._until(func(): return _page() == "eyes", 10.0)
	await d._wait(6.0)
	await shot.call("eyes")
	await d._press("mind")
	await d._until(func(): return game.screen._shows >= 1.0, 20.0)
	for i in int(game.args.get("times", "3")):
		await d._wait(8.0)
		await shot.call("glass%d" % i)
	d._push("tab1")
	await d._wait(1.0)
	await shot.call("glass_thoughts")
	if game.args.has("night"):
		await d._press("mind")
		w.set_time(1.5, 0.4)
		await d._until(func(): return game.screen._sight == "shut", 120.0)
		await d._wait(4.0)
		await shot.call("night")
	if game.args.has("to_the_end"):
		w.tweak(id, "kill", 1.0)
		await d._until(func(): return _stands("home"), 60.0)
		await d._wait(2.0)
		await shot.call("end")
	await d._press("admin")
	await d._until(func(): return _page() == "", 60.0)


## By what is in it, and not by what it is called.
func _folder(id: int) -> String:
	for n in DirAccess.get_directories_at(Worlds.MINDS):
		var j = JSON.parse_string(FileAccess.get_file_as_string("%s/%s/config.json" % [Worlds.MINDS, n]))
		if j is Dictionary and int(j.get("id", 0)) == id and j.get("world", "") == game.folder:
			return n
	return ""


## How far the picture is from behind their eyes.
func _off() -> float:
	var e: Dictionary = game.world.host_eyes()
	return game.player.cam.global_position.distance_to(e["eye"]) if not e.is_empty() else INF


func _eyes() -> void:
	var w: BloomWorld = game.world
	await d._until(func(): return _somebody() > 0, 20.0)
	var id := _who if _who > 0 and w.head_of(_who) != Vector3.ZERO else _somebody()
	if not d._check("there is somebody to look out of", id > 0):
		return
	var from: Vector3 = w.player_spot()
	var yaw: float = game.player.yaw
	if not await _choose(id):
		return
	d._push("eyes")
	if not d._check("one looks out of them", await d._until(func(): return _page() == "eyes" and w.host() == id, 4.0)):
		return
	await d._wait(1.6)
	d._check("from behind their eyes (%.2f m off)" % _off(), _off() < 0.10)
	d._check("and does not see one's own body stand about", game.player.away and game.player._own.all(func(r): return not r.visible))
	var worst := 0.0
	d._key("forward", true)
	for i in 40:
		await game.get_tree().process_frame
		worst = maxf(worst, _off())
	d._key("forward", false)
	d._check("whatever is pressed, one stays there, whatever they do (%.2f m at worst)" % worst, worst < 0.10)
	# (what they know of the world comes from where they look, and F7 draws it there: the eyes in their face are turned the same way)
	var aside := []
	for i in 80:
		var e: Dictionary = w.host_eyes()
		if e.has("glance") and e.has("look"):
			aside.append(rad_to_deg(Vector3(e["glance"]).angle_to(e["look"])))
		await d._wait(0.05)
	aside.sort()
	d._check("their eyes are turned the way they look (%.0f degrees off, mostly)" % (aside[aside.size() / 2] if aside.size() else 180.0), aside.size() > 20 and aside[aside.size() / 2] < 10.0)
	await d._press("mind")
	d._check("%s opens the glass" % Prefs.hint("mind"), await d._until(func(): return game.screen.glass and _stands("g_who") and _stands("g_mind") and _stands("g_aims") and _stands("g_log") and _stands("g_bag"), 4.0))
	var s: Dictionary = game.screen.them
	d._check("it knows who they are (%s, %s)" % [s.get("name", "nobody"), s.get("what", "")], s.get("name", "") == w.person(id)["name"])
	d._check("and what goes on with them (%s)" % game.screen.now.get("status", ""), game.screen.now.get("needs", []).size() == 10 and game.screen.now.has("pulls"))
	# (it is fetched a few times a second while the picture waits: it has to be cheap, in a crowd as well)
	for k: String in ["host_eyes", "host_body", "host_now", "host_sheet"]:
		var spent := 0
		var n := 0
		for i in 40:
			var t := Time.get_ticks_usec()
			var got: Dictionary = w.call(k)
			if not got.is_empty():
				spent += Time.get_ticks_usec() - t
				n += 1
			await game.get_tree().process_frame
		d._check("%s takes %.2f ms" % [k, spent * 0.001 / maxf(n, 1.0)], n > 0 and spent * 0.001 / n < (0.3 if k in ["host_eyes", "host_body"] else 4.0))
	d._push("tab1")
	await d._wait(0.2)
	d._check("the log turns over", game.screen.tab == 1)
	d._push("tab0")
	await d._press("mind")
	d._check("and %s puts it away" % Prefs.hint("mind"), not game.screen.glass)
	await d._press("menu")
	d._check("%s is the menu, there as anywhere" % Prefs.hint("menu"), await d._until(func(): return _page() == "pause", 3.0))
	await d._press("menu")
	d._check("and one is behind their eyes again", await d._until(func(): return _page() == "eyes", 3.0) and w.host() == id)
	var wrong: String = await game.keep(true)
	d._check("the world can be written down meanwhile %s" % wrong, wrong == "")
	# ---- somebody takes them a long way off
	var there: Vector3 = w.feet_of(id) + Vector3(420, 0, 260)
	there.y = w.land_at(there) + 1.0
	w.carry(id, there)
	w.let_go(id)
	d._check("taken half a kilometre off, one goes with them", await d._until(func(): return w.player_spot().distance_to(there) < 120.0 and _off() < 1.0, 30.0))
	d._check("and the country is there, and they stand in it", await d._until(func(): return w.host_eyes().get("near", false) and game.wants < 40 and game.screen._lids < 0.3, 90.0))
	d._because("%s, %.1f m off, %d to be made" % [w.host_eyes().get("sight", ""), _off(), game.wants])
	# ---- and back
	await d._press("admin")
	d._check("%s, and one is oneself again" % Prefs.hint("admin"), await d._until(func(): return _page() == "" and w.host() == 0 and not game.player.away, 90.0))
	await d._wait(1.0)
	d._check("where one stood (%.1f m from there), looking the way one looked" % w.player_spot().distance_to(from), w.player_spot().distance_to(from) < 1.5 and absf(wrapf(game.player.yaw - yaw, -PI, PI)) < 0.2)
	var at: Vector3 = w.player_spot()
	await d._press("forward", 0.8)
	await d._press("back", 0.3)
	d._check("and one has legs again (%.1f m)" % w.player_spot().distance_to(at), game.player.move.get("speed", 0.0) >= 0.0 and w.player_spot().distance_to(at) > 0.1)
	# ---- somebody dies of it, and one is told
	await d._until(func(): return _somebody(id) > 0, 30.0)
	var last := _somebody(id)
	if last == 0 or not await _choose(last):
		return
	d._push("eyes")
	await d._until(func(): return _page() == "eyes" and w.host() == last, 4.0)
	await d._wait(1.2)
	w.tweak(last, "kill", 1.0)
	d._check("they die, and one is there", await d._until(func(): return game.screen._sight == "dead", 6.0))
	d._check("and is told of what, and stays until one goes", await d._until(func(): return _stands("home") and _stands("above"), 8.0) and w.host() == last)
	d._push("home")
	d._check("back, then", await d._until(func(): return _page() == "" and w.host() == 0, 30.0))
	d._check("and nobody looks out of the dead: %s" % w.look_out_of(last), w.look_out_of(last) != "" and w.host() == 0)
