extends DroidPage
## A showroom. Whoever stands on the plinths is somebody, and knows that there is a ticket on them; what else there is has yet to
## be made. On the left the list, in the middle the one that has been chosen, turning; and on the right what the brochure says of
## it, what it can do, what colour one would have it in, and what it costs.

## The pages of the list: what is on it, by the library's word for the class; the first is whoever stands there now.
const TABS := [["Here", "plinth"], ["Humanoids", "droid"], ["Fembots", "droid"], ["Nandroids", "droid"], ["Labour", "toolbox"], ["Service", "cog"]]
const CLASSES := ["", "basic", "fembot", "nandroid", "labor", "misc"]
const GLASS := Vector2(392, 560)

var lot := Vector2i.ZERO
var d := {}
var tab := 0
var pick := {}  # which offer
var made := {}  # and of one who stands there, all there is to know (`world.droid`)
var coat := 0
var sprays := []
var said := ""
var bad := false
var stand: Stand  # where what has not been made yet is shown
var _t := 0.0


## A plinth in a room of its own, with one of them turning on it: a new one, straight out of the book.
class Stand:
	extends SubViewport

	var rig := NpcRig.new()
	var cam := Camera3D.new()
	var is_ := ""  # which one stands on it
	var tall := 1.65
	var top := 1.65  # with whatever is on the crown of it
	var turn := 0.0  # so far has it been turned by hand
	var _t := 0.0
	var _act := ""
	var _next := 2.0

	func _init(px: Vector2i) -> void:
		size = px
		own_world_3d = true
		transparent_bg = true
		msaa_3d = Viewport.MSAA_4X
		render_target_update_mode = SubViewport.UPDATE_ALWAYS
		var env := Environment.new()
		env.background_mode = Environment.BG_CLEAR_COLOR
		env.tonemap_mode = Environment.TONE_MAPPER_LINEAR
		cam.environment = env
		cam.fov = 30.0
		add_child(cam)
		add_child(rig)
		for l: Array in [[Vector3(-2.6, 4.0, -4.0), 1.15, Color(1.0, 0.96, 0.90)], [Vector3(3.4, 1.4, -2.0), 0.35, Color(0.7, 0.86, 1.0)]]:
			var lamp := DirectionalLight3D.new()
			lamp.look_at_from_position(l[0], Vector3.ZERO)
			lamp.light_energy = l[1]
			lamp.light_color = l[2]
			add_child(lamp)
		var foot := MeshInstance3D.new()
		var c := CylinderMesh.new()
		c.top_radius = 0.62
		c.bottom_radius = 0.70
		c.height = 0.10
		c.radial_segments = 8
		var m := StandardMaterial3D.new()
		m.albedo_color = Color(0.20, 0.22, 0.25)
		c.material = m
		foot.mesh = c
		foot.position.y = -0.05
		add_child(foot)

	## Put another on it. (It is made while one waits: a moment.)
	func show_one(o: Dictionary) -> void:
		var k := str(o)
		if k == is_:
			return
		is_ = k
		var what: Dictionary = rig.build_droid(o)
		tall = float(what.get("tall", 1.65))
		top = maxf(tall, float(what.get("top", tall)))
		_t = 0.0
		_act = "wave" if o["class"] != "misc" else ""
		_next = 1.8

	func turn_on(dt: float) -> void:
		if is_ == "":
			return
		_t += dt
		_next -= dt
		# (to and fro, and never with its back to whoever is thinking of buying it)
		var to := turn + 0.85 * sin(_t * 0.42)
		if _next <= 0.0:
			_act = "" if _act != "" else ["SelfTest", "WristRound", "Curtsy" if is_.contains("nandroid") else "Scan", "wave"][randi() % 4]
			_next = randf_range(1.6, 2.6) if _act != "" else randf_range(3.0, 6.0)
		var far := maxf(2.08 * top + 0.5, 1.7)
		cam.position = Vector3(0, top * 0.60, -far)
		cam.look_at(Vector3(0, top * 0.48, 0))
		# (it looks at whoever looks at it, as far as its neck goes)
		rig.puppet(dt, {"act": _act, "gaze": Vector3(0, tall * 0.9, -far).rotated(Vector3.UP, -to), "mood": {"joy": 0.3, "calm": 0.4}})
		rig.rotation.y = to


func begin(o: Dictionary) -> void:
	keeps = "desk"
	lot = o.get("lot", Vector2i.ZERO)
	sprays = world.sprays()
	_glass_for(GLASS)
	stand = Stand.new(Vector2i(GLASS * 1.5))
	add_child(stand)
	_look()
	tab = clampi(int(o.get("tab", 0 if _those(0).size() > 0 else 3)), 0, TABS.size() - 1)
	var v := _those(tab)
	var id := int(o.get("id", 0))
	for q: Dictionary in v:
		if pick.is_empty() or id > 0 and int(q.get("id", 0)) == id:
			_choose(q)


func _look() -> void:
	d = world.showroom(lot)
	if pick.has("id") and not d.get("offers", []).any(func(q): return int(q.get("id", 0)) == int(pick["id"])):
		pick = {}


func _those(i: int) -> Array:
	return d.get("offers", []).filter(func(q): return q.has("id") if i == 0 else not q.has("id") and q["class_of"] == CLASSES[i])


func _process(dt: float) -> void:
	super(dt)
	_t -= dt
	if _t <= 0.0:
		_t = 1.0
		_look()
	stand.render_target_update_mode = SubViewport.UPDATE_DISABLED if pick.is_empty() or pick.has("id") else SubViewport.UPDATE_ALWAYS
	if not pick.is_empty() and not pick.has("id"):
		stand.turn_on(dt)


func _choose(q: Dictionary) -> void:
	pick = q
	said = ""
	coat = 0
	made = world.droid(q["id"]) if q.has("id") else {}
	if q.has("id"):
		_sit(int(q["id"]), made.get("tall", 1.65))
		turn = 0.0
	else:
		_sit(0, 1.65)
		_dress_stand()


func _dress_stand() -> void:
	stand.show_one({"class": pick["class_of"], "model": str(pick["model"]), "grade": "5", "seed": "1", "coat": str(coat), "wear": "nanuniform:%s,lobecap:f2f0ec" % pick.get("dress", "4a68c0") if pick["class_of"] == "nandroid" else ""})


# ------------------------------------------------------------- the page

func paint() -> void:
	dim(0.35)
	var r := middle(1420, 738)
	var q := sheet(r, UI.fit(UI.cut(d.get("name", "Showroom")), 15, "title", 380.0), "plinth")
	r.position = q.position - Vector2(23, 24)
	tabs("t", Rect2(q.position + Vector2(0, 5), Vector2(q.size.x - 374.0, 34)), TABS, tab, func(i):
		tab = i
		var v := _those(i)
		if not v.is_empty():
			_choose(v[0])
		else:
			pick = {}
			_sit(0, 1.65))
	button("room", Rect2(q.end.x - 364, q.position.y + 3, 184, 36), "The machines", func(): _swap("works", lot), {"emblem": "toolbox", "size": 15, "off": not d.get("makes", false)})
	_purse(Rect2(q.end.x - 170, q.position.y + 3, 170, 36), d.get("coins", 0.0))
	var z := Rect2(q.position + Vector2(0, 50), q.size - Vector2(0, 50))
	_offers(Rect2(z.position, Vector2(392, z.size.y)), r)
	var f := UI.snap(Rect2(z.position + Vector2(406, 0), Vector2(GLASS.x, minf(GLASS.y, z.size.y))))
	_turning(f)
	_brochure(Rect2(f.end.x + 14, z.position.y, z.end.x - f.end.x - 14, z.size.y))
	var made_ := _being_made()
	if not made_.is_empty():
		_begun(Rect2(f.position.x, f.end.y + 6.0, f.size.x, z.end.y - f.end.y - 6.0), made_)
	elif f.end.y + 34.0 < z.end.y:
		var here := _those(0).size()
		para(Vector2(f.position.x + 2, f.end.y + 6), (("One of them stands here with a ticket on." if here == 1 else "%d of them stand here with a ticket on." % here) if here > 0 else "Nobody stands on the plinths just now.") + " Whoever is ordered is put together in the next room.", f.size.x - 6.0, 14, UI.DIM, 3)


## Whoever is being put together for one, back there. From the first hour on they are somebody.
func _being_made() -> Array:
	return d.get("tickets", []).filter(func(t): return t["new"])


func _begun(r: Rect2, v: Array) -> void:
	for i in mini(v.size(), int(r.size.y / 40.0)):
		var t: Dictionary = v[i]
		var k := "made%d" % i
		var b := UI.snap(Rect2(r.position.x, r.position.y + i * 40.0, r.size.x, 36.0))
		draw_rect(b, Color("005c46") if warm(k) > 0.3 else LINE)
		UI.hair(self, Rect2(b.position.x, b.end.y - 4.0, b.size.x * float(t["done"]), 4.0), UI.AMBER)
		UI.sign_at(self, Vector2(b.position.x + 18, b.get_center().y - 1), "hourglass", 17.0)
		UI.text(self, Vector2(b.position.x + 36, b.get_center().y + 4), "%s is being made for you" % String(t["label"]).get_slice(":", 0), 14, NAME, "label", 0, b.size.x - 160.0)
		UI.text(self, Vector2(b.end.x - 10, b.get_center().y + 4), "%s to go" % _hours(t["left"]) if t["begun"] else "waits for a bench", 14, UI.AMBER, "text", 2, 130.0)
		hot(k, b, _look_on.bind(int(t["whom"])), "Look on while they do it")


## Through to the benches, and to whoever that is.
func _look_on(id: int) -> void:
	var g := game
	close()
	g.open("works", {"lot": lot, "on": id})


func _offers(r: Rect2, whole: Rect2) -> void:
	var v := _those(tab)
	if v.is_empty():
		nothing(r, "part_head", "Nobody stands here with a ticket on. Whatever is in the book can be made." if tab == 0 else "Nobody makes them any more.")
		return
	rows("o", r, v.size(), 56.0, func(i: int, b: Rect2):
		var q: Dictionary = v[i]
		var k := "o%d" % i
		var on: bool = not pick.is_empty() and (int(q.get("id", -1)) == int(pick["id"]) if pick.has("id") else not q.has("id") and q["class_of"] == pick["class_of"] and q["model"] == pick["model"])
		var c := _line(b, true, warm(k) > 0.3 or on)
		if on:
			draw_rect(Rect2(c.position, Vector2(3, c.size.y)), UI.GLOW)
		UI.sign_at(self, Vector2(c.position.x + 24, c.get_center().y), "droid" if q.has("id") else KINDS[q["class_of"]], 26.0, UI.GLOW, 1.0 if q.has("id") else 0.75)
		UI.text(self, c.position + Vector2(48, 21), q["name"], 16, NAME, "label", 0, 214.0)
		if q.has("id"):
			_six(c.position + Vector2(48, 30), q["grades"])
			UI.text(self, c.position + Vector2(152, 42), "%s %s" % [q["model_name"], q["class"]], 13, SUB, "text", 0, c.size.x - 250.0)
		else:
			UI.text(self, c.position + Vector2(48, 41), q["maker"], 13, SUB, "text", 0, 214.0)
		var short: bool = q["price"] > d.get("coins", 0.0)
		UI.text(self, Vector2(c.end.x - 12, c.get_center().y + 6), _coins(q["price"]), 16, UI.COIN if not short else LACK, "label", 2)
		hot(k, c, _choose.bind(q)), false)
	pager("o", whole)


## Whoever has been chosen, turning; and the ticket that hangs on them.
func _turning(f: Rect2) -> void:
	if pick.is_empty():
		_behind_glass(f, "Choose one")
		return
	if pick.has("id"):
		_behind_glass(f, "Round the corner, and not to be seen from here")
	else:
		UI.ramp(self, f, Color("4a6d7c"), Color("20343f"))
		draw_texture_rect(stand.get_texture(), f, false)
		UI.frame(self, f, Color(0.02, 0.07, 0.10, 0.9), 1.0)
		hot("spin", f, Callable(), "Drag to turn")
		if _down == "spin":
			stand.turn += (mouse.x - _down_at.x) * 0.012
			_down_at = mouse
	# the ticket, on a string
	var p := Vector2(f.end.x - 66.0, f.position.y + 26.0)
	var sway := sin(age * 1.1) * 0.05
	draw_polyline([p + Vector2(-60, -26), p + Vector2(-10, -12), p + Vector2(0, 2)], Color("d8cfa8"), 1.4, true)
	draw_set_transform(p, 0.08 + sway)
	var t := Rect2(-52, 0, 104, 54)
	draw_rect(t.grow(1.0), Color(0, 0, 0, 0.5))
	draw_rect(t, Color("efe6c8"))
	draw_circle(Vector2(0, 8), 4.0, Color("6a5a3a"))
	draw_string(UI.font("hand"), Vector2(-46, 40), _coins(pick["price"]), HORIZONTAL_ALIGNMENT_CENTER, 92, 25, Color("3a2a20"))
	draw_set_transform(Vector2.ZERO)
	if not pick.has("id"):
		UI.over(self, Vector2(f.position.x + 10, f.end.y - 12), "to be made", 14, Color("a9cbe6"), "label")
	elif not pick["on"]:
		UI.over(self, Vector2(f.position.x + 10, f.end.y - 12), "switched off", 14, UI.AMBER, "label")


## What there is to read before one pays.
func _brochure(r: Rect2) -> void:
	if pick.is_empty():
		return
	var y := r.position.y
	UI.lit(self, Vector2(r.position.x, y + 24), pick["name"], 22, UI.GLOW, "head", 0, r.size.x)
	UI.text(self, Vector2(r.position.x, y + 46), "%s %s, by %s" % [pick["model_name"] if pick.has("id") else "A", pick["class"], pick["maker"]], 15, INK, "text", 0, r.size.x)
	y += 58.0
	y += para(Vector2(r.position.x, y - 6), "\"%s\"" % pick["words"], r.size.x, 15, Color("d8cfa8"), 5) + 10.0
	if pick.has("id"):
		# what is really standing there, whatever the brochure says
		var b := UI.snap(Rect2(r.position.x, y, r.size.x, 58))
		draw_rect(b, LINE_LOW)
		UI.text(self, b.position + Vector2(10, 19), "And as it stands there", 13, UI.DIM)
		_six(b.position + Vector2(b.size.x - 112.0, 8), pick["grades"], 15.0)
		UI.text(self, b.position + Vector2(10, 43), sentence(pick["body"]), 14, UI.AMBER if String(pick["body"]).contains("missing") else SUB, "text", 0, b.size.x - 20.0)
		y = b.end.y + 8.0
	var does: Array = pick["does"]
	for i in does.size():
		DroidCard.ability(self, Rect2(r.position.x, y, r.size.x, 22), i, does[i]["name"], does[i]["v"], does[i]["text"], 0.4057)
		y += 22.0
	y += 8.0
	if pick.has("id") and not made.is_empty():
		_pieces(Rect2(r.position.x, y, r.size.x, 100))
	elif not pick.has("id"):
		UI.text(self, Vector2(r.position.x, y + 14), "In %s" % (String(sprays[coat - 1]["name"]) if coat > 0 else "the colours it was drawn in"), 14, NAME, "label")
		_swatches(Rect2(r.position.x, y + 20, r.size.x, 104), sprays, coat, func(i): coat = i; _dress_stand())
		y += 130.0
		var busy := int(d.get("busy", 0))
		para(Vector2(r.position.x, y), "About %s of work, the head first. %s" % [_hours(pick["hours"]), "Nobody is at the bench just now." if busy == 0 else "It is woken before there is much else, so that it can say whether it feels its hands."], r.size.x, 14, UI.AMBER if busy == 0 else UI.DIM, 3)
	var short: bool = pick["price"] > d.get("coins", 0.0)
	var foot := r.end.y - 52.0
	if said != "":
		para(Vector2(r.position.x, foot - 72.0), said, r.size.x, 15, UI.AMBER if bad else UI.GLOW, 2)
	if pick.has("id"):
		var w := (r.size.x - 8.0) * 0.5
		button("ask", Rect2(r.position.x, foot - 40, w, 34), "Talk to %s" % made.get("given", "it"), func(): game.open("meet", {"id": int(pick["id"]), "talk": true}), {"emblem": "talk", "size": 14, "off": not pick["on"]})
		button("over", Rect2(r.position.x + w + 8.0, foot - 40, w, 34), "Look it over", func(): game.open("droid", {"id": int(pick["id"])}), {"emblem": "lens", "size": 14})
	button("buy", Rect2(r.position.x, foot, r.size.x, 50), "%s, %s" % ["Take %s home" % made.get("given", "it") if pick.has("id") else "Have one made", _coins(pick["price"])], _buy, {"emblem": "coin", "tone": "amber", "size": 18, "off": short, "tip": "You have not got that. It is %s more" % _coins(pick["price"] - d.get("coins", 0.0)) if short else ""})


## The six parts of whoever stands there, with nothing said that is not so.
func _pieces(r: Rect2) -> void:
	var w := (r.size.x - 5.0 * 5.0) / 6.0
	for i in 6:
		var at: String = ["head", "torso", "left_arm", "right_arm", "left_leg", "right_leg"][i]
		var b := UI.snap(Rect2(r.position.x + i * (w + 5.0), r.position.y, w, minf(w, 76.0)))
		var s = made["parts"].get(at)
		if s is Dictionary:
			UI.slot(self, b, false, warm("piece" + at) > 0.3)
			UI.stack(self, b, s, world)
			hot("piece" + at, b, Callable())
			if over == "piece" + at:
				_card = [s, ""]
		elif made["sockets"].has(at):
			UI.ramp(self, b, Color("3a0616"), Color("1c0309"))
			UI.frame(self, b, Color(UI.RED, 0.6), 1.0)
			UI.icon(self, b.get_center(), DroidCard.SIGN[at], b.size.y * 0.55, Color(UI.RED, 0.6))
		else:
			UI.stud(self, b)
		UI.text(self, Vector2(b.get_center().x, b.end.y + 15.0), DroidCard.called(at), 12, SUB if s is Dictionary else LACK if made["sockets"].has(at) else UI.FAINT, "text", 1, w)


func _buy() -> void:
	var o := {"id": int(pick["id"])} if pick.has("id") else {"id": 0, "class_of": pick["class_of"], "model": int(pick["model"]), "coat": coat}
	var b: Dictionary = world.showroom_buy(lot, o)
	if b.get("word", "") != "":
		bad = true
		said = b["word"]
		game.sound("click", 0.6)
		return
	game.sound("coin", 0.9)
	bad = false
	var id: int = b["id"]
	var who: Dictionary = world.droid(id)
	if not pick.has("id"):
		# (there is a name, and not much more yet. One may look on, or come back for it)
		said = "It has a name already: %s. They begin when there is a bench free." % who.get("given", "nobody")
		game.hud.toast("%s will be yours, papers and all, when they have finished." % who.get("name", "It"), "gift", "droid")
		_look()
		return
	game.hud.toast("%s is yours. The papers are in your name." % who.get("name", "It"), "gift", "droid")
	pick = {}
	_look()
	var g := game
	close()
	g.open("droid", {"id": id})
