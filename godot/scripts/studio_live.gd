extends RefCounted
## A scrap works that stays open while one works at it: whoever tunes the light, or looks for what is wrong with a machine, does not wait for the house to be built for every picture.
## `mode=works live=/abs/folder ..` (the house by itself) or `play .. tour live=/abs/folder` (in a town). Whatever is written into `/abs/folder/cmd` is done line by line, and the file is gone; what comes of it is
## printed, and `/abs/folder/done` is there when all of it has been done:
##   at undoer.a far=5 yaw=20      where one stands from now on, in the words of `studio_works.gd` (`at ten only=2,5`, `at 19,2.6,3>13,2,6`)
##   tune dusk.lamp:4,dusk.cone:1.4
##   go 2.5                        so many seconds go by
##   pic lamp_4 cols=2             a picture from every place, on one sheet: /abs/folder/lamp_4.png
##   hour 22                       (only the house by itself)
##   open try=cuber:cube ahead=60  the house anew, with other words (only the house by itself)
##   sight 16                       nothing farther off than that is drawn: a picture of one machine takes a third of the time
##   free 13,2,6>0,1,0 40           how far it is from there, that way, to something solid (in the house's own room)
##   shader hearth.gdshaderinc     the text of that one is read again, and whatever uses it is put together anew
##   list                          every station there is, where it stands and which way it looks
##   cost                          what a frame has taken since one asked last
##   quit

const Works := preload("res://scripts/studio_works.gd")
const STEP := 0.05


## `look(from, to)`, `step()` (a twentieth of a second goes by), `shown(on)` (is anything drawn at all?), `anew(words)` or nothing: how these are done where one is.
static func serve(at: Node, w: BloomWorld, a: Dictionary, look: Callable, step: Callable, anew: Callable) -> void:
	var dir: String = a["live"]
	DirAccess.make_dir_recursive_absolute(dir)
	var words := a.duplicate()
	var places := Works.places_of(w, words)
	var frames := 0
	_says(dir, "ready")
	while true:
		await at.get_tree().create_timer(0.1, true, false, true).timeout
		if not FileAccess.file_exists(dir + "/cmd"):
			continue
		var lines := FileAccess.get_file_as_string(dir + "/cmd").split("\n", false)
		DirAccess.remove_absolute(dir + "/cmd")
		for line in lines:
			var t0 := Time.get_ticks_msec()
			var q := line.strip_edges().split(" ", false)
			if q.is_empty() or q[0].begins_with("#"):
				continue
			var own := {}
			for k in q.slice(1):
				if k.contains("="):
					own[k.get_slice("=", 0)] = k.substr(k.find("=") + 1)
			match q[0]:
				"quit":
					_says(dir, "done")
					return
				"at":
					for k in ["far", "yaw", "pitch", "side", "high", "deep", "to", "only", "walk"]:
						words.erase(k)
					words["at"] = q[1]
					words.merge(own, true)
					places = Works.places_of(w, words)
				"tune":
					Works.tuned(w, q[1])
				"hour":
					w.set_time(float(q[1]), 0.8)
				"go":
					var n := int(float(q[1]) / STEP)
					for i in n:
						look.call(places[0][0] + places[0][2] * (float(i) / maxf(n - 1, 1)), places[0][1])
						await step.call()
						frames += 1
				"open":
					words.merge(own, true)
					if anew.is_valid():
						await anew.call(words)
					places = Works.places_of(w, words)
				"list":
					Works.places_of(w, words.merged({"list": "1"}, true))
				"sight":
					at.get_viewport().get_camera_3d().far = float(q[1])
				"free":
					var room := Works.room_of(w)
					for v in q[1].split("|"):
						var p := v.split(">")
						var way := (room.basis * Works._v(p[1])).normalized()
						print("%s: %.2f" % [v, w.clear_to(room * Works._v(p[0]), way, float(q[2]) if q.size() > 2 else 40.0)])
				"shader":
					for n in q.slice(1):
						var r: Resource = load("res://shaders/" + n)
						r.code = FileAccess.get_file_as_string("res://shaders/" + n)
				"cost":
					print("%d frames; %s; bodies %s" % [frames, w.heads_ready(), w.cast_size()])
					for v in w.laps():
						if v[1] / maxf(frames, 1) > 0.02 or v[2] > 4.0:
							print("%s: %.3f ms a frame, the longest %.2f" % [v[0], v[1] / maxf(frames, 1), v[2]])
					print("%d draw calls, %d k triangles; eye %s" % [RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME), RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME) / 1000, w.sky.eye()])
					frames = 0
				"pic":
					var pics := []
					for p in places:
						look.call(p[0], p[1])
						var t1 := Time.get_ticks_msec()
						for k in 8:
							w.frame(0.0, at.get_viewport().get_camera_3d().global_position)
						while w.cast_size().y > 0 and Time.get_ticks_msec() - t1 < 30000:
							w.frame(0.0, at.get_viewport().get_camera_3d().global_position)
							await at.get_tree().process_frame
						_drawn(at, true)
						for k in 3:
							look.call(p[0], p[1])
							await at.get_tree().process_frame
						await RenderingServer.frame_post_draw
						pics.append(at.get_viewport().get_texture().get_image())
						_drawn(at, false)
					Works.sheet_of(pics, places.size(), int(own.get("cols", str(mini(3, pics.size()))))).save_png("%s/%s.png" % [dir, q[1]])
				_:
					print("nobody knows what \"%s\" is" % q[0])
			print("== %s: %.1f s" % [line, (Time.get_ticks_msec() - t0) / 1000.0])
		_says(dir, "done")


static func _drawn(at: Node, on: bool) -> void:
	RenderingServer.render_loop_enabled = on
	at.get_viewport().disable_3d = false


static func _says(dir: String, word: String) -> void:
	FileAccess.open("%s/%s" % [dir, word], FileAccess.WRITE).store_string("1")
