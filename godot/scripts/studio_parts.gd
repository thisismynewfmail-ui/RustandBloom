extends RefCounted
## Pieces of androids, and androids of whom there is only a piece: by themselves, in their places, and in somebody's hands.
## tools/shot.sh /abs/out.png 1600x900 -- mode=parts class=all seat=head,torso,left_arm,left_leg grade=5
##
## A part is asked for by `class` (one or several of basic, fembot, nandroid, labor, misc, or `all`), `model` (its place in the
## book, one or several), `seat`, and `grade=5..0`; and by how it has fared: `rust dirt soot oil` 0..1, `holes`, `coat`, and `bare=1` for a
## body with nothing on it. `cols` and `gap` say how they stand, `zoom`, `up` and `view` how one looks at them; `night=1` puts the sun out.
##
## mode=parts    in the round, side by side (`true=1` as large as they are, and not each as large as it will go; `shut=0,0.5,1` one that
##               does not know yet that it has come off, with its hand so far closed)
## mode=icons    as they are in the bag, in three sizes, and along a card
## mode=lying    heads, every way up a head can lie (`lose=` something else than the torso for a whole one)
## mode=held     a head between somebody's hands (`by=person`, or `by=labor:0`), from each side; or with `seat=` a part in them
## mode=goods    what somebody has been made into (docs/systems/things-with-somebody-in-them.md), side by side: `kind=lantern,stick class= model= shape= set=0..2 step=`,
##               `light=mill` in the light of the works
## mode=shelf    furniture and whoever is in it: `kind=head_shelf,head_lamp,arm_rack`; with `hour=1` in the middle of the night
##
## And in the game itself (`tools/shot.sh out.png res://scenes/main.tscn -- shot=out.png play seed=5 culture=2 ...`), a few steps ahead of the player:
## `droids=nandroid:0:5,labor:3:2` whole ones, `heads=` the same of whom only the head is there (`how=stand,cheek,thrown`),
## `pieces=labor:0:left_arm:4` on the ground, `bear=misc:4` somebody between the player's own hands, `bear=labor:0:left_arm` a piece of
## somebody, `good=lantern:nandroid:0:4` (sort, class, model, grade) something that somebody has been made into in the player's hand, `given=` the same in the hand of
## somebody who stands there, `laid=` the same on the ground, `goods=attended_light,head_rack` furniture two steps ahead, `shelve=12` so many into whatever furniture is near that has a
## place for them, `look=1` at the first of them, `talk=1` to them, or to whoever is in what `good=` has put into one's hand.
##
## A world takes minutes to make on a machine without a graphics card, and a picture some seconds. So: `album=/abs/list.txt`, a line to a
## picture, its name and then the same words as above (and `hour= yaw= pitch= dx= dz= third= bare= for=`); each is saved beside `shot`. With
## `do=lit at=0.4,1.7,2.6 by=0` whatever runs on a head and is nearest does that, and is taken at each of those seconds (`_moments`). What
## was set down for one is gone before the next, unless that says `stay`.

const CLASSES := ["basic", "fembot", "nandroid", "labor", "misc"]
const SEATS := ["head", "torso", "left_arm", "right_arm", "left_leg", "right_leg"]
const STEP := 1.0 / 60.0


static func _some(args: Dictionary, key: String, or_else: String) -> PackedStringArray:
	return String(args.get(key, or_else)).split(",", false)


## Everything that has been asked for: each a dictionary as `BloomWorld.part_roll` and `NpcRig.build_droid` want one.
static func _wanted(args: Dictionary, seats: String) -> Array:
	var out := []
	var classes := Array(_some(args, "class", "nandroid"))
	if classes == ["all"]:
		classes = CLASSES
	for c in classes:
		for m in _some(args, "model", "0"):
			for g in _some(args, "grade", "5"):
				for s in _some(args, "seat", seats):
					var o := {"class": c, "model": m, "grade": g, "seat": s, "seed": args.get("seed", "1")}
					for k in ["rust", "dirt", "soot", "oil", "holes", "coat", "bare", "wear", "mix"]:
						if args.has(k):
							o[k] = args[k]
					out.append(o)
	return out


static func fill(st: Node3D, args: Dictionary) -> void:
	match args["mode"]:
		"parts": _parts(st, args)
		"icons": _icons(st, args)
		"lying": _lying(st, args)
		"held": await _held(st, args)
		"goods": _goods(st, args)
		"shelf": await _shelf(st, args)


## A camera far enough off that so many columns so wide and so many rows so high fill the picture.
static func _stand_back(st: Node3D, args: Dictionary, wide: float, high: float, mid: float) -> void:
	var shape: Vector2 = st.get_viewport().get_visible_rect().size
	var fov := 18.0
	var far := maxf(high, wide * shape.y / shape.x) * 0.5 / tan(deg_to_rad(fov * 0.5)) * 1.04 / float(args.get("zoom", "1"))
	mid += float(args.get("up", "0"))
	st._camera(Vector3(0, mid + far * float(args.get("lift", "0.10")), -far), Vector3(0, mid, 0), fov)


## A part that has not stopped yet, as `fx.gd` has it. (It is drawn on a thread: here one waits for it.)
static func _restless(o: Dictionary) -> Mesh:
	var look: int = BloomWorld.part_roll(o).get("look", 0)
	var mesh: Mesh = null
	for k in 400:
		mesh = BloomWorld.part_restless(look)
		if mesh != null:
			break
		OS.delay_msec(25)
	return mesh


static func _parts(st: Node3D, args: Dictionary) -> void:
	var v := _wanted(args, ",".join(SEATS))
	var cols := int(args.get("cols", str(mini(_some(args, "seat", ",".join(SEATS)).size() * (1 if v.size() <= 12 else 2), v.size()))))
	var how_far := _some(args, "shut", "")
	if not how_far.is_empty():
		var each := []
		for o in v:
			for s in how_far:
				each.append(o.merged({"shut": float(s)}))
		v = each
		cols = how_far.size()
	var rows := ceili(v.size() / float(cols))
	var cell := float(args.get("gap", "0.95" if args.has("true") else "0.6"))
	for i in v.size():
		var mesh: Mesh = _restless(v[i]) if v[i].has("shut") else BloomWorld.part_model(v[i])
		if mesh == null:
			print("nobody makes ", v[i])
			continue
		var m := MeshInstance3D.new()
		m.mesh = mesh
		if v[i].has("shut"):
			m.set_blend_shape_value(0, v[i]["shut"])
		var box := mesh.get_aabb()
		var s := 1.0 if args.has("true") else cell * 0.86 / maxf(maxf(box.size.x, box.size.y), box.size.z)
		m.position = Vector3(((cols - 1) * 0.5 - i % cols) * cell, (rows - 1 - i / cols + 0.5) * cell, 0)
		m.rotation.y = deg_to_rad(float(args.get("view", "28")))
		m.scale = Vector3.ONE * s
		st.add_child(m)
		if v.size() <= 24:
			print("%s %s %s, grade %s: %s" % [v[i]["class"], v[i]["model"], v[i]["seat"], v[i]["grade"], box.size.snapped(Vector3.ONE * 0.01)])
	if args.has("night"):
		preload("res://scripts/studio_droids.gd")._night(st, args)
	_stand_back(st, args, cols * cell, rows * cell, rows * cell * 0.5)


## `sort:class:model:grade`, as `BloomWorld.good_roll` and `show_good` want it.
static func _good(s: String, args: Dictionary) -> Dictionary:
	var v := s.split(":")
	var o := {"kind": v[0], "class": v[1] if v.size() > 1 else "basic", "model": v[2] if v.size() > 2 else "0", "grade": v[3] if v.size() > 3 else "4"}
	for k in ["seed", "shape", "set", "step", "steel", "no"]:
		if args.has(k):
			o[k] = args[k]
	return o


static func _goods(st: Node3D, args: Dictionary) -> void:
	var v := []
	var classes := Array(_some(args, "class", "basic,fembot,nandroid,labor,misc"))
	for kind in _some(args, "kind", "lantern"):
		for c in classes:
			for m in _some(args, "model", "0"):
				v.append(_good("%s:%s:%s:%s" % [kind, c, m, args.get("grade", "4")], args))
	var cols := int(args.get("cols", str(ceili(sqrt(v.size() * 1.6)))))
	var rows := ceili(v.size() / float(cols))
	var cell := float(args.get("gap", "0.6"))
	for i in v.size():
		var q: Dictionary = BloomWorld.good_model(BloomWorld.good_roll(v[i]))
		if q.is_empty():
			print("nobody makes ", v[i])
			continue
		var m := MeshInstance3D.new()
		m.mesh = q["mesh"]
		var size: Vector3 = q["hi"] - q["lo"]
		m.position = Vector3(((cols - 1) * 0.5 - i % cols) * cell, (rows - 1 - i / cols + 0.5) * cell, 0)
		m.rotation = Vector3(deg_to_rad(float(args.get("tilt", "0"))), deg_to_rad(float(args.get("view", "28"))), 0)
		m.scale = Vector3.ONE * (1.0 if args.has("true") else cell * 0.84 / maxf(maxf(size.x, size.y), size.z))
		st.add_child(m)
	if args.has("night"):
		preload("res://scripts/studio_droids.gd")._night(st, args)
	if args.get("light", "") == "mill":
		# (a hall of the works: no sky, one hard lamp over the bench, and a fire a long way off)
		preload("res://scripts/studio_droids.gd")._night(st, {"night": "dark"})
		for l: Array in [[Vector3(-1.2, 3.4, -2.2), Color(1.0, 0.90, 0.74), 2.6, 8.0], [Vector3(5.0, 0.6, 3.0), Color(1.0, 0.42, 0.14), 3.0, 9.0]]:
			var o := OmniLight3D.new()
			o.position = l[0]
			o.light_color = l[1]
			o.light_energy = l[2]
			o.omni_range = l[3]
			o.shadow_enabled = true
			st.add_child(o)
	_stand_back(st, args, cols * cell, rows * cell, rows * cell * 0.5)


static func _icons(st: Node3D, args: Dictionary) -> void:
	var v := _wanted(args, ",".join(SEATS))
	var l := CanvasLayer.new()
	st.add_child(l)
	var back := ColorRect.new()
	back.color = Color("0c1f1b")
	back.set_anchors_preset(Control.PRESET_FULL_RECT)
	l.add_child(back)
	var at := Vector2(16, 16)
	var wide := float(args.get("wide", "1600"))
	for o: Dictionary in v:
		var x := 0.0
		for size: Vector2i in [Vector2i(112, 112), Vector2i(64, 64), Vector2i(40, 40), Vector2i(232, 84)]:
			var t := TextureRect.new()
			t.texture = BloomWorld.part_drawn(o, size.x, size.y)
			t.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
			t.position = at + Vector2(x, 0)
			var plate := ColorRect.new()
			plate.color = Color("123c33")
			plate.position = t.position
			plate.size = size
			l.add_child(plate)
			l.add_child(t)
			x += size.x + 8.0
		at.x += x + 16.0
		if at.x + x > wide:
			at = Vector2(16, at.y + 124.0)


## A head whose middle is over such a place on the ground, lying as `way` has it: 0 on its neck, then on either cheek, on its face, on the
## back of it, on its crown, askew.
static func _way(way: int, at: Vector3, turned: float) -> Transform3D:
	var tips := [Vector3.ZERO, Vector3(0, 0, 88), Vector3(0, 0, -90), Vector3(-90, 0, 0), Vector3(84, 0, 0), Vector3(180, 0, 0), Vector3(-14, 0, 62)]
	var e: Vector3 = tips[way % tips.size()]
	var b := Basis(Vector3.UP, deg_to_rad(turned)) * Basis.from_euler(Vector3(deg_to_rad(e.x), 0, deg_to_rad(e.z)))
	# (as far up as it is broad that way)
	var up: float = [0.20, 0.17, 0.17, 0.18, 0.18, 0.20, 0.24][way % tips.size()]
	return Transform3D(b, at + Vector3(0, up, 0) - b * Vector3(0, 0.20, 0))


static func _lying(st: Node3D, args: Dictionary) -> void:
	var v := _wanted(args, "head")
	var ways := int(args.get("ways", "7"))
	var cell := float(args.get("gap", "0.62"))
	for i in v.size():
		for w in ways:
			var r: NpcRig = st._rig()
			v[i]["lose"] = args.get("lose", "torso")
			r.build_droid(v[i])
			r.lay(_way(w, Vector3(((ways - 1) * 0.5 - w) * cell, 0.0, i * cell * 1.4), float(args.get("view", "22"))))
			for k in int(float(args.get("t", "1.5")) * 60.0):
				r.puppet(STEP, {"gaze": Vector3(0, 0.7, -3.0), "act": args.get("do", "")})
	if args.has("night"):
		preload("res://scripts/studio_droids.gd")._night(st, args)
	var c := v.size()
	_stand_back(st, args, ways * cell, 0.7 + (c - 1) * 0.35, 0.18 + (c - 1) * 0.2)


static func _held(st: Node3D, args: Dictionary) -> void:
	var v := _wanted(args, "")
	if v.is_empty():
		v = _wanted(args, "head")
	var views := _some(args, "view", "0,40,90,180")
	var part: bool = args.has("seat")
	var by := _some(args, "by", "person")
	var n := v.size() * views.size()
	var wide := float(args.get("gap", "0.95"))
	for i in n:
		var o: Dictionary = v[i / views.size()]
		var h: NpcRig = st._rig()
		var who := by[(i / views.size()) % by.size()]
		if who == "person":
			h.build_random(int(args.get("seed", "3")) + i / views.size(), args.has("male"), args.get("tag", "metro"), 0.6, 30.0)
		else:
			var kv := who.split(":")
			h.build_droid({"class": kv[0], "model": kv[1] if kv.size() > 1 else "0", "wear": "nanuniform,lobecap" if kv[0] == "nandroid" else ""})
		h.position = Vector3(((n - 1) * 0.5 - i) * wide, 0, 0)
		h.rotation.y = deg_to_rad(float(views[i % views.size()]))
		var deed := {"act": args.get("do", "Behold" if not part or BloomWorld.part_both(o) else ""), "hold": 1}
		for k in 70:
			h.puppet(STEP, deed)
		if part:
			var t := Time.get_ticks_msec()
			while not h.bear(o) and Time.get_ticks_msec() - t < 20000:
				await st.get_tree().process_frame
			continue
		var r: NpcRig = st._rig()
		o["lose"] = args.get("lose", "torso")
		r.build_droid(o)
		var eye := h.position + Vector3(0, 1.5, 0)
		for k in 60:
			h.puppet(STEP, deed)
			r.lay(h.cradle(r))
			r.puppet(STEP, {"gaze": eye, "mood": {args.get("mood", "calm"): 0.8}})
	if args.has("night"):
		preload("res://scripts/studio_droids.gd")._night(st, args)
	_stand_back(st, args, n * wide, 1.0 if args.has("close") else 1.9, 1.25 if args.has("close") else 0.92)


## Furniture stands in a world of its own, high up, where there is nothing else.
static func _shelf(st: Node3D, args: Dictionary) -> void:
	for n in st.get_children():
		n.queue_free()
	var w := BloomWorld.new()
	st.add_child(w)
	w.time_scale = 0.0
	w.open({"seed": 5, "view": 2})
	w.set_time(float(args.get("hour", "10")), 0.8)
	w.pin_weather({"cloud": 0.1, "temp": 14.0})
	w.terrain.visible = false
	var at := Vector3(8000, 400, 8000)
	var kinds := _some(args, "kind", "head_shelf,head_lamp,head_till,head_kiosk,arm_rack,leg_rack,trunk_rail")
	var v := _wanted(args, "head")
	var x := 0.0
	var top := 0.0
	var all := []
	for i in kinds.size():
		var m := MeshInstance3D.new()
		m.mesh = w.terrain.model(kinds[i], int(args.get("culture", "2")), int(args.get("tier", "2")), i * 7 + 3, 1.0)
		if m.mesh == null:
			print("there is no ", kinds[i])
			continue
		var box := m.mesh.get_aabb()
		x += box.size.x * 0.5 + 0.3
		m.position = at + Vector3(-x, 0, 0)
		x += box.size.x * 0.5
		top = maxf(top, box.end.y)
		all.append(m)
		st.add_child(m)
		var j := 0
		for p: Transform3D in BloomWorld.head_places(kinds[i]):
			var o: Dictionary = v[(i + j) % v.size()].duplicate()
			o["model"] = str((int(o["model"]) + j) % 20)
			o["lose"] = "torso"
			o["seed"] = str(i * 31 + j)
			var r := NpcRig.new()
			st.add_child(r)
			r.build_droid(o)
			r.lay(m.transform * p)
			for k in 40:
				r.puppet(STEP, {"gaze": at + Vector3(-1.0, 1.4, -5.0)})
			j += 1
		var seat: String = BloomWorld.peg_seat(kinds[i])
		if seat != "":
			for q in BloomWorld.peg_places(kinds[i], 0.0).size():
				var o: Dictionary = v[(i + q) % v.size()].duplicate()
				o["model"] = str((int(o["model"]) + q) % 20)
				o["seat"] = seat
				var mesh: Mesh = BloomWorld.part_model(o)
				if mesh:
					var b := MeshInstance3D.new()
					b.mesh = mesh
					b.transform = m.transform * BloomWorld.peg_places(kinds[i], mesh.get_aabb().end.y)[q]
					st.add_child(b)
	for m: MeshInstance3D in all:
		m.position.x += x * 0.5
	for r in st.get_children():
		if r is NpcRig or (r is MeshInstance3D and not all.has(r)):
			r.position.x += x * 0.5
	var shape: Vector2 = st.get_viewport().get_visible_rect().size
	var fov := 20.0
	var far := maxf(top + 0.3, (x + 0.6) * shape.y / shape.x) * 0.5 / tan(deg_to_rad(fov * 0.5)) / float(args.get("zoom", "1"))
	var c := Camera3D.new()
	st.add_child(c)
	c.fov = fov
	c.look_at_from_position(at + Vector3(0, top * 0.5 + far * 0.10, -far), at + Vector3(float(args.get("side", "0")), top * 0.5 + float(args.get("up", "0")), 0))
	c.current = true
	for i in 3:
		w.frame(0.3, c.position)
		await st.get_tree().process_frame


# ------------------------------------------------------------------ in the game itself

## `class:model:grade`, or `class:model:seat:grade`: as `show_droid` and `part_roll` want it.
static func _order(s: String, args: Dictionary) -> Dictionary:
	var v := s.split(":")
	var o := {"class": v[0], "model": v[1] if v.size() > 1 and v[1] != "" else "0"}
	for k in v.slice(2):
		o["grade" if k.is_valid_int() else "seat"] = k
	for k in ["rust", "dirt", "soot", "oil", "holes", "coat", "lose", "mix", "off", "seed", "years"]:
		if args.has(k):
			o[k] = args[k]
	return o


## Whatever of all this a picture of the game is to have in it (`game.gd`, `_photograph`).
static func play(game: Node, args: Dictionary) -> void:
	if args.has("album"):
		await _album(game, args)
	elif ["droids", "heads", "pieces", "bear", "shelve", "good", "given", "laid"].any(func(k): return args.has(k)):
		await _set_out(game, args)


## Sets it all down, and waits until it is there to be seen. Whom it has set down.
static func _set_out(game: Node, args: Dictionary) -> PackedInt64Array:
	var all := PackedInt64Array()
	var w: BloomWorld = game.world
	var ahead: Vector3 = (game.player.look_dir() * Vector3(1, 0, 1)).normalized()
	var side := ahead.cross(Vector3.UP)
	var off := float(args.get("off", "2.0"))
	var gap := float(args.get("gap", "0.9"))
	var row := func(i: int, n: int, far: float) -> Vector3: return w.settle(w.player_spot() + ahead * far + side * (i - (n - 1) * 0.5) * gap + Vector3(0, 0.5, 0))
	var first := Vector3.ZERO
	w.god(true)
	if args.has("album") and args.has("goods"):
		w.show_goods(PackedStringArray(Array(String(args["goods"]).replace("_", " ").split(","))), w.settle(w.player_spot() + ahead * off), game.player.yaw + PI, float(args.get("apart", "1.2")))
		await game._linger(0.5)
	var whole := _some(args, "droids", "")
	for i in whole.size():
		var o := _order(whole[i], args)
		o["yaw"] = rad_to_deg(game.player.yaw) + 180.0 + float(args.get("turned", "0"))
		var at: Vector3 = row.call(i, whole.size(), off + 0.8)
		all.append(w.show_droid(o, at))
		print("there stands ", w.person(all[-1]).get("name", "nobody"), " at ", at)
	var heads := _some(args, "heads", "")
	var ways := _some(args, "how", "stand")
	for i in heads.size():
		var o := _order(heads[i], args)
		o["lose"] = args.get("lose", "torso")
		o["yaw"] = rad_to_deg(game.player.yaw) + 180.0
		var at: Vector3 = row.call(i, heads.size(), off)
		var id: int = w.show_droid(o, at)
		all.append(id)
		var how := ways[i % ways.size()]
		if how == "thrown" and id > 0:
			w.show_hurl(1, id, ahead * 2.2 + Vector3(0, 1.6, 0) + side * (i % 3 - 1) * 0.6)
		elif how == "in":
			print("in something: ", w.show_in(id, 9.0))
		print("there lies ", w.person(id).get("name", "nobody"), " at ", at)
	var bits := _some(args, "pieces", "")
	for i in bits.size():
		var it: Dictionary = BloomWorld.part_roll(_order(bits[i], args))
		if it.is_empty():
			print("nobody makes ", bits[i])
			continue
		var at: Vector3 = row.call(i, bits.size(), off + (0.0 if heads.is_empty() else 0.7))
		first = at + Vector3(0, 0.08, 0) if first == Vector3.ZERO else first
		w.show_part(it["look"], at)
		print("there lies ", it["name"])
	for i in int(args.get("shelve", "0")):
		var o := {"class": CLASSES[i % 5], "model": str(i % 20), "lose": "torso", "seed": str(i + 1)}
		var id: int = w.show_droid(o, w.settle(w.player_spot()))
		all.append(id)
		if not w.show_in(id, float(args.get("far", "24"))):
			print("there is no more room after ", i)
			break
	for s in _some(args, "good", ""):
		print("in the hand: no. ", w.show_good(_good(s, args), 1), ", ", s)
	var given := _some(args, "given", "")
	for i in given.size():
		var there: Vector3 = row.call(i, given.size(), off + 0.6)
		var facing: float = game.player.yaw + PI + deg_to_rad(float(args.get("turned", "0")))
		var who: int = w.show_droid({"class": "fembot", "model": "2", "yaw": rad_to_deg(facing)}, there) if args.has("made") else w.show_grown(i, there, facing)
		if args.has("made"):
			all.append(who)
		print("no. ", w.show_good(_good(given[i], args), who), ", ", given[i], ", has now ", w.person(who).get("name", "nobody"))
	var laid := _some(args, "laid", "")
	for i in laid.size():
		print("no. ", w.show_good_at(_good(laid[i], args), row.call(i, laid.size(), off)), ", ", laid[i], ", lies there")
	if args.has("bear"):
		var o := _order(args["bear"], args)
		if o.has("seat"):
			var it: Dictionary = BloomWorld.part_roll(o)
			if not it.is_empty():
				w.show_gain(it["look"])
				w.belt(w.slots(null).find_custom(func(q): return q is Dictionary and q.get("look", 0) == it["look"]))
				print("in the hand: ", it["name"])
		else:
			o["lose"] = args.get("lose", "torso")
			var id: int = w.show_droid(o, w.settle(w.player_spot()))
			all.append(id)
			print("in both hands: ", w.person(id).get("name", "nobody"), " ", w.show_lift(1, id))
	var t := Time.get_ticks_msec()
	while Array(all).any(func(id): return id > 0 and w.head_of(id) == Vector3.ZERO) and Time.get_ticks_msec() - t < 60000:
		await game.get_tree().process_frame
	await game._linger(float(args.get("for", "4")))
	if args.has("look"):
		# (at whoever that is where they have got to by now, or at what lies there)
		var n := int(args["look"]) - 1
		for k in 12:
			game.player.look_at_point((w.face_of(all[n]) if n < all.size() else first) - Vector3(0, float(args.get("low", "0")), 0))
			await game.get_tree().process_frame
	if args.has("talk") and not all.is_empty():
		game.open("meet", {"id": all[-1], "talk": true})
		await game._linger(2.0)
	elif args.has("talk") and args.has("good"):
		# (whoever is in the thing in one's own hand)
		var who := int(game.player._held().get("who", 0))
		if who > 0:
			game.meet(who)
			await game._linger(2.0)
	return all


## Whatever runs on a head and is nearest does something, and is photographed at several moments of it: `do=sale at=0.4,1.6,2.8 by=1`
## (0 nobody has asked for it, 1 the player, -1 whoever is nearest to them).
static func _moments(game: Node, args: Dictionary, o: Dictionary, word: String, whom: PackedInt64Array) -> void:
	var w: BloomWorld = game.world
	var t0 := Time.get_ticks_msec()
	while not w.heads_ready()["ready"] and Time.get_ticks_msec() - t0 < 90000:
		await game.get_tree().process_frame
	var by := int(o.get("by", "0"))
	if by < 0:
		# (somebody grown who is about, and is not in one of these themselves)
		for k in 40:
			var id: int = w.who_near(k)
			var p: Dictionary = w.person(id)
			if id > 1 and not whom.has(id) and p.get("adult", false) and p.get("alive", false):
				by = id
				break
		print("asked by ", w.person(by).get("name", "nobody"))
	var long: float = w.head_tries(o["do"], maxi(by, 0))
	print("%s: %s, for %.1f s; %s" % [word, o["do"], long, w.heads_ready()])
	var n := 0
	for at in String(o.get("at", "0.3,1.0,2.0,3.0,4.0")).split(",", false):
		t0 = Time.get_ticks_msec()
		while w.heads_ready()["t"] < float(at) and Time.get_ticks_msec() - t0 < 1000.0 * long + 8000.0:
			await game.get_tree().process_frame
			if w.heads_ready()["t"] < 0.0 and Time.get_ticks_msec() - t0 > 3000:
				break
		await RenderingServer.frame_post_draw
		var to := String(args["shot"]).get_base_dir().path_join("%s_%d.png" % [word, n])
		var t: float = w.heads_ready()["t"]
		game.get_viewport().get_texture().get_image().save_png(to)
		print("%6.1f s  %s: %.2f s into it" % [Time.get_ticks_msec() * 0.001, to, t])
		n += 1


static func _album(game: Node, args: Dictionary) -> void:
	var p: Player = game.player
	var home: Vector3 = game.world.player_spot()
	var was := PackedInt64Array()
	for line in FileAccess.get_file_as_string(args["album"]).split("\n", false):
		var words := line.strip_edges().split(" ", false)
		if words.is_empty() or words[0].begins_with("#"):
			continue
		var o := args.duplicate()
		for w in words.slice(1):
			var kv := w.split("=", true, 1)
			o[kv[0]] = kv[1] if kv.size() > 1 else "1"
		game.shut_all()
		game._blind(true)
		if not o.has("stay"):
			game.world.show_over(was)
			was.clear()
			game.world.belt(8)
		if o.has("hour"):
			game.world.set_time(float(o["hour"]), 0.8)
		p.third = int(o.get("third", "0"))
		p.yaw = deg_to_rad(float(o.get("yaw", "0")))
		p.pitch = deg_to_rad(float(o.get("pitch", "-4")))
		if not o.has("stay"):
			game.world.player_at(game.world.settle(home + Vector3(float(o.get("dx", "0")), 0.5, float(o.get("dz", "0")))))
		await game._linger(0.6)
		was.append_array(await _set_out(game, o))
		if o.has("screen"):
			game.open(o["screen"], {"id": was[0] if not was.is_empty() else 0, "tab": int(o.get("tab", "0"))})
			await game._linger(1.6)
		game.hud.visible = not o.has("bare")
		game._blind(false)
		for i in 4:
			await RenderingServer.frame_post_draw
		if o.has("do"):
			await _moments(game, args, o, words[0], was)
			continue
		var to := String(args["shot"]).get_base_dir().path_join(words[0] + ".png")
		game.get_viewport().get_texture().get_image().save_png(to)
		print("%6.1f s  %s: aimed at %s, %s; hands: %s; strip: %s" % [Time.get_ticks_msec() * 0.001, to, p.aimed.get("kind", "nothing"), p.aimed.get("name", ""), p.bears(), game.hud._says])
	game.get_tree().quit()
	while true:
		await game.get_tree().process_frame
