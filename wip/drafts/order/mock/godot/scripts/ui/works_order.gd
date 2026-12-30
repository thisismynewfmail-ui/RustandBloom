extends "res://scripts/ui/works_page.gd"
## The green sheet. It is laid over the form at the Intake of a great works as soon as somebody puts their mark before "Made into something for me". At the head of it stand seven
## words to turn it by. On the left of it they are printed, from the side and dressed, in twelve fields, and whatever is taken for the thing is hatched; beside that the thing itself
## goes round under a lamp, out of their own parts and in their own colours. Below stands what else could be had of what is over, what can be ticked, what goes on the plate, and
## when all of it is ready.
##
## Whoever it is about stands on the scales meanwhile and reads along, upside down. Their eyes go where one's finger is, and to each of the things they say something, once.
##
## What can come of whom, what it costs and why not is decided in the library (`life/mill/wishes.rs`); it is asked when something else is pointed at, and not three times a second.

const Store := preload("res://scripts/ui/works_store.gd")
const INK_SHADER := preload("res://scripts/ui/chart.gdshader")
const FACE := Vector2(132, 132)
const LEFT := 292.0
const CHART := Vector2(228, 296)  # they, from the side
const ROUND := Vector2(296, 296)  # and the thing itself
const SMALL := 128  # so many units is one of the small prints on its sheet
const PAPER := [Color("c9dcbb"), Color("9fb5a4")]
const INKS := [Color("123b28"), Color("0c241c")]
const ONCE_ROUND := 12.0
const READS := 5.0
## Whatever is too large for a picture in a slot: a sign for it, small and large.
const SIGNS := {
	"hound": ["paw", "paw"], "burden": ["pack", "knapsack"], "scout": ["eye", "wings"], "orderly": ["heart", "medkit"], "post": ["clock", "hourglass"], "roadster": ["road", "cart"], "backbone": ["whip", "cog"], "doorward": ["door", "doorway"],
	"nightwatch": ["moon", "night"], "journeyman": ["hammer", "workbench"], "wireless": ["speech", "talk"], "sidearm": ["gun", "pistol"], "longeye": ["target", "focus"],
}
const SIGN := ["gear", "cog"]
## Where the fields are on somebody who stands: from where to where (across, up, and back; of how tall they are), and how far to both sides. The first that a point is in has it.
const BODY := [
	[3, Vector3(-0.022, 0.936, -0.056), Vector3(0.022, 0.936, -0.056), 0.013], [1, Vector3(0.0, 0.966, -0.012), Vector3(0.0, 0.962, 0.014), 0.026],
	[4, Vector3(0.0, 0.995, -0.010), Vector3(0.0, 0.905, 0.072), 0.030], [5, Vector3(0.0, 0.876, -0.040), Vector3(0.0, 0.862, 0.0), 0.022], [2, Vector3(0.0, 0.925, 0.0), Vector3(0.0, 0.925, 0.01), 0.085],
	[9, Vector3(-0.115, 0.805, 0.0), Vector3(-0.145, 0.465, -0.02), 0.034], [10, Vector3(0.115, 0.805, 0.0), Vector3(0.145, 0.465, -0.02), 0.034],
	[6, Vector3(0.0, 0.83, 0.064), Vector3(0.0, 0.55, 0.060), 0.018], [12, Vector3(0.0, 0.69, -0.050), Vector3(0.0, 0.66, -0.050), 0.034], [7, Vector3(0.0, 0.79, 0.0), Vector3(0.0, 0.585, 0.0), 0.090],
	[8, Vector3(0.0, 0.52, 0.0), Vector3(0.0, 0.36, 0.0), 0.135], [11, Vector3(-0.045, 0.23, 0.01), Vector3(-0.045, 0.075, 0.01), 0.040], [11, Vector3(0.045, 0.23, 0.01), Vector3(0.045, 0.075, 0.01), 0.040],
]
## And on somebody who is only a head.
const HEAD := [
	[3, Vector3(-0.15, 0.50, -0.42), Vector3(0.15, 0.50, -0.42), 0.075], [1, Vector3(0.0, 0.70, -0.06), Vector3(0.0, 0.68, 0.08), 0.15], [5, Vector3(0.0, 0.13, -0.22), Vector3(0.0, 0.08, 0.0), 0.12],
	[4, Vector3(0.0, 0.96, -0.05), Vector3(0.0, 0.35, 0.48), 0.20], [2, Vector3(0.0, 0.48, 0.0), Vector3(0.0, 0.48, 0.02), 0.56],
]

var who := 0  # who stands on the scales; and if it is a thing, its place in the bag
var slot := -1
var tab := 0
var kind := ""  # what is chosen, and which shape of it
var shape := 0
var more := PackedStringArray()  # and what else, of what is over
var ticks := {"off": false, "myself": false, "keeps": true, "bare": false, "free": false}
var plate := ""
var sum := {}
var own: Round
var side: Likeness
var press: Press
var _stand: Store.Stand  # whoever goes about on another body is somebody, and stands there as such
var _is := {}  # what the thing itself looks like: `look`, `doll` or `thing`
var _told := {}  # to which of the things they have said something
var _hers := ""
var _hers_t := 99.0
var _clerk := ""
var _clerk_t := 0.0
var _clerk_next := ""
var _on := ""  # which of the things the pointer is on, and since when
var _on_t := 0.0
var _lit := 0  # and which field
var _stale := false
var _done := {}
var _age := 0.0


## The thing itself, on a plate that goes round: out of the very parts that are taken for it.
class Round:
	extends SubViewport

	var cam := Camera3D.new()
	var it := MeshInstance3D.new()
	var look := 0
	var ready_ := false
	var turn := 0.0
	var _mid := Vector3.ZERO

	func _init(px: Vector2i) -> void:
		size = px
		own_world_3d = true
		transparent_bg = true
		msaa_3d = Viewport.MSAA_4X
		render_target_update_mode = SubViewport.UPDATE_DISABLED
		var env := Environment.new()
		env.background_mode = Environment.BG_CLEAR_COLOR
		env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
		env.ambient_light_color = Color(0.75, 0.70, 0.62)
		env.ambient_light_energy = 0.30
		env.tonemap_mode = Environment.TONE_MAPPER_LINEAR
		cam.environment = env
		cam.fov = 26.0
		cam.near = 0.02
		add_child(cam)
		add_child(it)
		for l: Array in [[Vector3(-1.5, 3.4, -2.4), 1.45, Color(1.0, 0.92, 0.78)], [Vector3(3.0, 0.7, -0.8), 0.34, Color(0.62, 0.80, 1.0)], [Vector3(0.6, 1.2, 3.0), 0.50, Color(1.0, 0.80, 0.55)]]:
			var lamp := DirectionalLight3D.new()
			lamp.look_at_from_position(l[0], Vector3.ZERO)
			lamp.light_energy = l[1]
			lamp.light_color = l[2]
			add_child(lamp)

	func shows(what: int) -> void:
		if what == look:
			return
		look = what
		ready_ = false
		it.mesh = null
		turn = -0.5

	## As soon as it has been put together it lies there. (`q`: what the library has of it by now.)
	func lies(q: Dictionary) -> void:
		var lo: Vector3 = q["lo"]
		var hi: Vector3 = q["hi"]
		_mid = (lo + hi) * 0.5
		var far := maxf((hi - lo).length() * 0.5, 0.03) / sin(deg_to_rad(cam.fov * 0.5)) * 0.94
		cam.position = Vector3(0, far * 0.30, -far * 0.954)
		cam.look_at(Vector3.ZERO)
		it.mesh = q["mesh"]
		ready_ = true

	func goes_round(dt: float) -> void:
		turn += dt * TAU / ONCE_ROUND
		it.transform = Transform3D(Basis(Vector3.UP, turn), Vector3.ZERO) * Transform3D(Basis.IDENTITY, -_mid)


## Somebody from the side, dressed, as they are drawn on the sheet: they hold still for it.
class Likeness:
	extends SubViewport

	const AWRY := -1.12  # so far they have turned away from whoever draws them
	const ROOM := 1.10

	var rig := NpcRig.new()
	var cam := Camera3D.new()
	var is_ := ""
	var tall := 1.65
	var t := 0.0

	func _init(px: Vector2i) -> void:
		size = px
		own_world_3d = true
		transparent_bg = true
		render_target_update_mode = SubViewport.UPDATE_DISABLED
		var env := Environment.new()
		env.background_mode = Environment.BG_CLEAR_COLOR
		env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
		env.ambient_light_color = Color.WHITE
		env.ambient_light_energy = 0.55
		env.tonemap_mode = Environment.TONE_MAPPER_LINEAR
		cam.environment = env
		cam.projection = Camera3D.PROJECTION_ORTHOGONAL
		cam.near = 0.05
		cam.far = 30.0
		add_child(cam)
		add_child(rig)
		var lamp := DirectionalLight3D.new()
		lamp.look_at_from_position(Vector3(1.4, 4.0, -3.4), Vector3.ZERO)
		lamp.light_energy = 0.95
		add_child(lamp)

	func draws(look: String, how_tall: float) -> void:
		if look == is_:
			return
		is_ = look
		t = 0.0
		rig.visible = look != "" and rig.wear_likeness(look)
		tall = clampf(how_tall, 0.24, 4.2)

	func holds_still(dt: float) -> void:
		t += dt
		cam.size = tall * ROOM
		cam.position = Vector3(0, tall * 0.5, -8.0)
		cam.look_at(Vector3(0, tall * 0.5, 0))
		rig.rotation.y = AWRY
		rig.puppet(dt, {"act": "", "gaze": Vector3(4.0, tall * 0.9, -2.0)})

	## Where a place on them is in the picture, 0 to 1. (`at`: across, up and back, of how tall they are.)
	func where(at: Vector3) -> Vector2:
		var out := at.rotated(Vector3.UP, AWRY)
		var as_ := size.x / float(size.y)
		return Vector2(0.5 - out.x / (ROOM * as_), 0.5 - (at.y - 0.5) / ROOM)


## What is printed with ink on that sheet: they, in their fields, and small beside them whatever can come of them.
class Press:
	extends SubViewport

	const CELLS := 6

	var them := TextureRect.new()
	var ink := ShaderMaterial.new()
	var cells := []
	var looks := [0, 0, 0, 0, 0, 0]
	var wet := 0  # so many pictures it has still to be printed

	func _init(chart: Vector2i, tone: Color, paper: Color) -> void:
		size = Vector2i(chart.x + SMALL, maxi(chart.y, SMALL * CELLS))
		disable_3d = true
		transparent_bg = true
		render_target_update_mode = SubViewport.UPDATE_DISABLED
		ink.shader = INK_SHADER
		ink.set_shader_parameter("px", Vector2(chart))
		them.material = ink
		them.size = chart
		them.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		add_child(them)
		var small := ShaderMaterial.new()
		small.shader = INK_SHADER
		small.set_shader_parameter("px", Vector2(SMALL, SMALL))
		for m: ShaderMaterial in [ink, small]:
			m.set_shader_parameter("ink", tone)
			m.set_shader_parameter("paper", paper)
		for i in CELLS:
			var c := TextureRect.new()
			c.material = small
			c.position = Vector2(chart.x, i * SMALL)
			c.size = Vector2(SMALL, SMALL)
			c.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
			add_child(c)
			cells.append(c)

	## The small ones: each is asked for until it has been drawn.
	func prints(v: Array) -> void:
		for i in CELLS:
			var look: int = v[i] if i < v.size() else 0
			if look != looks[i]:
				looks[i] = look
				cells[i].texture = null
				wet = 2
			if look != 0 and cells[i].texture == null:
				cells[i].texture = ArmsCard._dry(BloomWorld.good_picture(look, SMALL, SMALL))
				wet = 2

	func rolls() -> void:
		render_target_update_mode = SubViewport.UPDATE_ONCE if wet > 0 else SubViewport.UPDATE_DISABLED
		wet -= 1

	func has(i: int) -> bool:
		return i < CELLS and cells[i].texture != null

	func small(c: CanvasItem, r: Rect2, i: int, a := 1.0) -> void:
		c.draw_texture_rect_region(get_texture(), r, Rect2(cells[i].position, cells[i].size), Color(1, 1, 1, a))


func begin(o: Dictionary) -> void:
	keeps = "bag"
	lot = o.get("lot", Vector2i.ZERO)
	who = int(o.get("id", 0))
	slot = int(o.get("slot", -1)) if who <= 0 else -1
	_glass_for(FACE)
	_close = true
	_asks()
	own = Round.new(Vector2i(ROUND * 2.0))
	add_child(own)
	_stand = Store.Stand.new(Vector2i(ROUND * 2.0))
	add_child(_stand)
	side = Likeness.new(Vector2i(CHART * 2.0))
	add_child(side)
	press = Press.new(Vector2i(CHART * 2.0), INKS[house], PAPER[house])
	press.them.texture = side.get_texture()
	add_child(press)
	if d.is_empty():
		return
	_sit(who, float(d.get("tall", 1.65)))
	side.draws(world.works_doll(who) if who > 0 else "", float(d.get("tall", 1.65)))
	plate = String(d.get("name", "")) if who > 0 else ""
	ticks["keeps"] = false
	var says: PackedStringArray = d.get("says", PackedStringArray())
	_clerk = says[0] if not says.is_empty() else ""
	_clerk_next = String(d.get("clerk_says", ""))
	# (what whoever stands behind the counter would make of them lies uppermost; else the first thing that can come of them at all)
	var first := String(o.get("kind", d.get("clerk", "")))
	var v: Array = d["things"]
	if not v.any(func(q): return q["id"] == first and q["why"] == ""):
		var can := v.filter(func(q): return q["why"] == "")
		first = String((can if not can.is_empty() else v)[0]["id"])
	for q: Dictionary in v:
		if q["id"] == first:
			tab = int(q["tab"])
	_choose(first, false)


## The whole sheet anew, for whoever stands there now, and with what is over as it is.
func _asks() -> void:
	d = world.works_wishes(lot, who, slot, more)
	house = int(d.get("house", 0))
	_stale = false


func _look() -> void:
	if _stale:
		_asks()
		_adds()


func _it() -> Dictionary:
	for q: Dictionary in d.get("things", []):
		if q["id"] == kind:
			return q
	return {}


func _of_the_tab() -> Array:
	return d.get("things", []).filter(func(q): return int(q["tab"]) == tab)


## What stands on the sheet as it is.
func _written() -> Dictionary:
	var o := {"kind": kind, "shape": shape, "more": more, "plate": plate}
	o.merge(ticks)
	if who > 0:
		o["who"] = who
	else:
		o["slot"] = slot
	return o


func _adds() -> void:
	sum = world.works_sum(lot, _written()) if kind != "" else {}


func _choose(id: String, heard := true) -> void:
	kind = id
	shape = 0
	if more.has(id):
		more.remove_at(more.find(id))
		_stale = true
	said = ""
	_comes_round()
	_adds()
	# (whatever else had been written there and cannot be had beside this is struck out)
	if not more.is_empty() and sum.get("word", "") != "":
		more = PackedStringArray()
		_stale = true
		_adds()
	if heard:
		game.sound("page", 0.3)
		_says_to(id)


## What it looks like, out of whoever that is.
func _comes_round() -> void:
	_is = world.works_would_be(lot, who, slot, kind, shape)
	own.shows(int(_is.get("look", 0)))
	_stand.show_one(String(_is.get("doll", "")), float(_is.get("tall", 1.0)))


## They have read it too, upside down; and to each of the things they say something, once.
func _says_to(id: String) -> void:
	if who <= 0 or not d.get("on", false) or _told.has(id):
		return
	for q: Dictionary in d.get("things", []):
		if q["id"] == id:
			_told[id] = true
			_hers = String(q["says"])
			_hers_t = 0.0


func _process(dt: float) -> void:
	super(dt)
	if d.is_empty():
		return
	_age += dt
	_hers_t += dt
	_clerk_t += dt
	if _clerk_next != "" and _clerk_t > 6.0:
		_clerk = _clerk_next
		_clerk_next = ""
		_clerk_t = 0.0
	# ---- the thing goes round
	var look := int(_is.get("look", 0))
	if look != 0 and not own.ready_:
		var q: Dictionary = world.works_turns(look)
		if not q.is_empty():
			own.lies(q)
	own.render_target_update_mode = SubViewport.UPDATE_ALWAYS if own.ready_ else SubViewport.UPDATE_DISABLED
	own.goes_round(dt)
	var doll: bool = _is.get("doll", "") != ""
	_stand.render_target_update_mode = SubViewport.UPDATE_ALWAYS if doll else SubViewport.UPDATE_DISABLED
	if doll:
		_stand.turn += dt * TAU / ONCE_ROUND
		_stand.turn_on(dt, true)
	# ---- they are drawn once, and hold still for it
	if side.is_ != "" and side.t < 4.0:
		side.holds_still(dt)
		side.render_target_update_mode = SubViewport.UPDATE_ALWAYS
		press.wet = 2
	else:
		side.render_target_update_mode = SubViewport.UPDATE_DISABLED
	press.prints(_of_the_tab().map(func(q): return int(q["look"])))
	press.rolls()
	# ---- what one's finger is on
	var on := ""
	if over.begins_with("thing"):
		var v := _of_the_tab()
		var i := int(over.substr(5))
		on = String(v[i]["id"]) if i < v.size() else ""
	_on_t = _on_t + dt if on == _on else 0.0
	_on = on
	if _on != "" and _on_t > 0.45:
		_says_to(_on)
	_eyes()


## They look at whatever the finger is on. The sheet lies between them and oneself: what is to the right on it is to the right of their face, and what is below lies nearer to them.
func _eyes() -> void:
	if _sitting == 0 or not _there or not world.has_method("sitter_sees"):
		return
	var c := face.cam.global_transform
	var off := (_at() - _glass_mid()) / 560.0
	world.sitter_sees(c.origin + c.basis.x * off.x - c.basis.y * maxf(off.y, -0.1) * 0.9)


func _glass_mid() -> Vector2:
	var r := middle(1240, 724)
	return r.position + Vector2(100, 160)


func finish() -> void:
	if _sitting != 0 and world.has_method("sitter_sees"):
		world.sitter_sees(Vector3.ZERO)
	super()


# ------------------------------------------------------------- the page

func paint() -> void:
	dim(0.35)
	var r := middle(1240, 724)
	var q := sheet(r, UI.fit(UI.cut(d.get("works", "The Intake")), 15, "title", 420.0), "letter", "lamp")
	if d.is_empty():
		nothing(q, "door", "Nobody makes anything of anybody here.")
		return
	_purse(Rect2(q.end.x - 170, q.position.y + 3, 170, 36), d.get("coins", 0.0))
	button("form", Rect2(q.end.x - 374, q.position.y + 3, 194, 36), "Back to the form", func(): _on_to("works_intake", {"id": who if _done.is_empty() else 0}), {"emblem": "letter", "size": 14})
	button("pickup", Rect2(q.end.x - 520, q.position.y + 3, 136, 36), "Pickup", func(): _on_to("works_pickup"), {"emblem": "doorway", "size": 14, "tip": "There it is handed out, by the street"})
	UI.text(self, q.position + Vector2(2, 27), UI.fit("\u201c%s\u201d" % _clerk if _clerk != "" else "", 15, "text", q.size.x - 540.0), 15, SUB)
	var b := Rect2(q.position + Vector2(-6, 46), q.size - Vector2(-12, 50))
	Iron.slab(self, b, house)
	b = b.grow(-14.0)
	_they(Rect2(b.position, Vector2(LEFT, FACE.y + 6.0)))
	_what_there_is(Rect2(b.position.x, b.position.y + FACE.y + 16.0, LEFT, b.size.y - FACE.y - 16.0))
	_green(Rect2(b.position.x + LEFT + 18.0, b.position.y, b.size.x - LEFT - 18.0, b.size.y))


func _on_to(page: String, more_ := {}) -> void:
	var o := {"lot": lot}
	o.merge(more_)
	game.shut(self)
	game.open(page, o)


## Whoever stands on the scales, and what they say to it.
func _they(r: Rect2) -> void:
	var f := UI.snap(Rect2(r.position + Vector2(3, 3), FACE))
	Iron.well(self, f, house)
	if who > 0 and _there:
		_behind_glass(f, "")
	else:
		UI.ramp(self, f, Color("11161a"), Color("07090a"))
		if d.has("part"):
			DroidCard.picture(self, f.grow(-10.0), d, world, 1.0)
	var x := f.end.x + 13.0
	var w := r.end.x - x
	var called := String(d.get("name", ""))
	var px := 18
	while px > 13 and UI.width(called, px, "head") > w:
		px -= 1
	UI.over(self, Vector2(x, r.position.y + 20), called, px, UI.GLOW, "head", 0, w)
	var words := ""
	if _hers != "" and _hers_t < 3.0 + _hers.length() * 0.09:
		words = "\u201c%s\u201d" % _hers
	elif who > 0:
		words = "" if d.get("on", false) else "Quite still."
	else:
		words = "It lies on the counter."
	var v := UI.flow(words, 16, w, "hand" if words.begins_with("\u201c") else "text")
	for i in mini(v.size(), 5):
		UI.text(self, Vector2(x, r.position.y + 45 + i * 21.0), v[i], 16, INK if words.begins_with("\u201c") else UI.DIM, "hand" if words.begins_with("\u201c") else "text")


## What there is under the word at the head of the sheet, each with a small print of it. Whatever they cannot become is pale, and says why.
func _what_there_is(r: Rect2) -> void:
	var v := _of_the_tab()
	var h := minf(88.0, r.size.y / maxf(v.size(), 1.0))
	for i in v.size():
		var q: Dictionary = v[i]
		var k := "thing%d" % i
		var mine: bool = q["id"] == kind
		var can: bool = q["why"] == ""
		var b := Rect2(r.position + Vector2(8.0 if mine else 2.0 + 3.0 * warm(k), i * h + 2.0), Vector2(r.size.x - 10.0, h - 8.0))
		_leaflet(b, 1.0 if can else 0.62)
		var ink := Color(INKS[house], 1.0 if can else 0.5)
		var p := UI.snap(Rect2(b.position + Vector2(6, 5), Vector2(b.size.y - 10.0, b.size.y - 10.0)))
		if press.has(i) and int(q["look"]) != 0:
			press.small(self, p, i, 1.0 if can else 0.4)
		else:
			UI.icon(self, p.get_center(), SIGNS.get(q["id"], SIGN)[0], p.size.y * 0.62, Color(ink, ink.a * 0.8))
		var x := p.end.x + 10.0
		var fee := _flat(q["fee"])
		UI.text(self, Vector2(b.end.x - 9.0, b.position.y + 22), fee, 15, ink, "label", 2)
		UI.text(self, Vector2(x, b.position.y + 22), sentence(q["name"]), 17, ink, "title", 0, b.end.x - x - UI.width(fee, 15, "label") - 16.0)
		var words: String = q["why"] if not can else String(q["is"])
		var l := UI.flow(words, 13, b.end.x - x - 8.0)
		for j in mini(l.size(), int((b.size.y - 28.0) / 16.0)):
			UI.text(self, Vector2(x, b.position.y + 39 + j * 16.0), l[j], 13, Color(Iron.SEALING.darkened(0.15), 0.95) if not can else Color(ink, 0.85))
		if mine:
			UI.frame(self, b.grow(1.0), UI.AMBER, 2.0)
		elif warm(k) > 0.02:
			UI.frame(self, b.grow(1.0), Color(UI.ICE, warm(k)), 1.5)
		hot(k, b, func(): _choose(String(q["id"])), String(q["card"]) if can else words)


## A small sheet of the same paper.
func _leaflet(r: Rect2, a: float) -> void:
	r = UI.snap(r)
	var tone: Color = PAPER[house]
	draw_rect(Rect2(r.position + Vector2(2, 4), r.size), Color(0, 0, 0, 0.45))
	UI.ramp(self, r, tone.lightened(0.05).lerp(Color("23302a"), 1.0 - a), tone.darkened(0.06).lerp(Color("23302a"), 1.0 - a))
	draw_texture_rect(Leaf.grain(), r, true, Color(INKS[house], 0.06))


# ------------------------------------------------------------- the green sheet

func _green(r: Rect2) -> void:
	Iron.sheet(self, r, house, 1, PAPER[house])
	var ink: Color = INKS[house]
	var x := r.position.x + 22.0
	var w := r.size.x - 44.0
	var e := x + w
	UI.text(self, Vector2(x, r.position.y + 31), "TO BE MADE INTO", 21, ink, "title")
	_words(Rect2(x + 206.0, r.position.y + 10.0, w - 206.0, 28.0))
	UI.hair(self, Rect2(x, r.position.y + 42.0, w, 1.6), Color(ink, 0.7))
	var y := r.position.y + 50.0
	_drawn(Rect2(Vector2(x, y), CHART))
	var f := UI.snap(Rect2(Vector2(x + CHART.x + 12.0, y), ROUND))
	_goes_round(f)
	var q := _it()
	_about(Rect2(f.end.x + 18.0, y, e - f.end.x - 18.0, ROUND.y), q)
	y += ROUND.y + 8.0
	y = _over(Rect2(x, y, w, 74.0), q)
	y = _ticked(Rect2(x, y + 4.0, w, 56.0))
	_signs(Rect2(x, y + 4.0, w, r.end.y - y - 14.0), q)


## Seven words to turn it by.
func _words(r: Rect2) -> void:
	var v: PackedStringArray = d.get("tabs", PackedStringArray())
	var ink: Color = INKS[house]
	var all := 0.0
	for t in v:
		all += UI.width(t, 16, "label")
	var gap := (r.size.x - all) / maxf(v.size(), 1.0)
	var x := r.position.x + gap * 0.5
	for i in v.size():
		var wide := UI.width(v[i], 16, "label")
		var b := Rect2(x - gap * 0.5 + 1.0, r.position.y, wide + gap - 2.0, r.size.y)
		var k := "tab%d" % i
		if i == tab:
			draw_rect(b, ink)
		elif warm(k) > 0.02:
			draw_rect(b, Color(ink, 0.16 * warm(k)))
		UI.text(self, Vector2(b.get_center().x, r.position.y + 20), v[i], 16, PAPER[house].lightened(0.3) if i == tab else ink, "label", 1)
		hot(k, b, func(): _turns_to(i))
		x += wide + gap


func _turns_to(i: int) -> void:
	tab = i
	game.sound("page", 0.45)
	var v := _of_the_tab()
	if v.is_empty() or v.any(func(q): return q["id"] == kind):
		return
	var can := v.filter(func(q): return q["why"] == "")
	_choose(String((can if not can.is_empty() else v)[0]["id"]))


## They, from the side, dressed, in their fields: hatched what is taken, white what is over. With a number to each, and what it is called when one points at it.
func _drawn(r: Rect2) -> void:
	var ink: Color = INKS[house]
	UI.frame(self, r, Color(ink, 0.35), 1.0)
	var q := _it()
	var takes: PackedInt32Array = q.get("takes", PackedInt32Array())
	var names: PackedStringArray = d.get("fields", PackedStringArray())
	if side.is_ == "":
		# (a limb, or a trunk, as it lies there)
		if d.has("part"):
			DroidCard.picture(self, Rect2(r.position + Vector2(20, 40), r.size - Vector2(40, 90)), d, world, 0.9)
		UI.text(self, Vector2(r.get_center().x, r.end.y - 12.0), "All of it" if q.get("why", "") == "" else "Nothing of it", 14, ink, "label", 1)
		return
	var has: Dictionary = d.get("has", {})
	var fields: Array = BODY if has.get("back", false) else HEAD
	# (whoever is built like nobody else, on wheels or on four legs, has no such lines on them: only their number is counted)
	var plain: bool = String(d.get("class_of", d.get("kind", ""))) == "misc" and has.get("back", false)
	var from := PackedVector4Array()
	var wide := PackedFloat32Array()
	var state := PackedInt32Array()
	var lit := -1
	var any: Array = _extra_fields()
	for i in fields.size():
		var n: int = fields[i][0]
		var there: bool = not (n == 9 and not has.get("left", true) or n == 10 and not has.get("right", true) or n == 11 and not has.get("shins", true))
		var a := side.where(fields[i][1])
		var b := side.where(fields[i][2])
		from.append(Vector4(a.x, a.y, b.x, b.y))
		wide.append(float(fields[i][3]) / Likeness.ROOM if there and not plain else 0.0)
		state.append(1 if takes.has(n) else (3 if any.has(n) else 2))
		if n == _lit:
			lit = i
	press.ink.set_shader_parameter("fields", fields.size())
	press.ink.set_shader_parameter("field", from)
	press.ink.set_shader_parameter("wide", wide)
	press.ink.set_shader_parameter("state", state)
	press.ink.set_shader_parameter("lit", lit)
	press.wet = maxi(press.wet, 1)
	draw_texture_rect_region(press.get_texture(), r, Rect2(Vector2.ZERO, CHART * 2.0))
	# ---- a number to each, on whichever side it is nearer to
	var rows_ := [[], []]
	var seen := []
	for i in fields.size():
		var n: int = fields[i][0]
		if seen.has(n):
			continue
		seen.append(n)
		var m := (Vector2(from[i].x, from[i].y) + Vector2(from[i].z, from[i].w)) * 0.5
		rows_[1 if n in [9, 6, 4, 7, 8, 11] else 0].append([m.y, n, r.position + m * r.size, wide[i] > 0.0])
	var on := 0
	for s in 2:
		var v: Array = rows_[s]
		v.sort_custom(func(a, b): return a[0] < b[0])
		var y := r.position.y + 6.0
		for l: Array in v:
			y = maxf(y + 19.0, l[2].y + 5.0)
			y = minf(y, r.end.y - 8.0)
			var p := Vector2(r.position.x + 13.0 if s == 0 else r.end.x - 13.0, y)
			var taken: bool = takes.has(l[1])
			var tone := Color(ink, 1.0 if taken else 0.62)
			var hit := UI.snap(Rect2(p - Vector2(11, 13), Vector2(22, 17)))
			if taken:
				draw_rect(hit, ink)
			UI.text(self, p, "%d" % l[1], 14, PAPER[house].lightened(0.3) if taken else tone, "label", 1)
			if l[3]:
				_dotted(Vector2(hit.end.x + 2.0 if s == 0 else hit.position.x - 2.0, p.y - 5.0), l[2], Color(ink, 0.55))
			var k := "field%d" % l[1]
			if warm(k) > 0.5:
				on = l[1]
			hot(k, hit, Callable(), "%s: %s" % [sentence(names[l[1]] if l[1] < names.size() else ""), "it is taken for this" if taken else ("it goes into something else" if any.has(l[1]) else "it is over")])
	_lit = on


## Which fields go into what else is to be made of them.
func _extra_fields() -> Array:
	var v := []
	for q: Dictionary in d.get("things", []):
		if more.has(q["id"]):
			v.append_array(Array(q["takes"]))
	return v


func _dotted(a: Vector2, b: Vector2, tone: Color) -> void:
	var n := int(a.distance_to(b) / 4.0)
	for i in n:
		var p := a.lerp(b, i / float(maxi(n, 1)))
		draw_rect(Rect2(p.round(), Vector2(1.3, 1.3)), tone)


## The thing itself, under a lamp, once round in twelve seconds.
func _goes_round(f: Rect2) -> void:
	Iron.well(self, f, house)
	UI.ramp(self, f, Color("3a3120"), Color("0a0907"))
	draw_colored_polygon(PackedVector2Array([Vector2(f.get_center().x - 34, f.position.y), Vector2(f.get_center().x + 34, f.position.y), f.end, Vector2(f.position.x, f.end.y)]), Color(1.0, 0.82, 0.48, 0.10))
	draw_set_transform(Vector2(f.get_center().x, f.end.y - 34.0), 0.0, Vector2(1.0, 0.22))
	draw_circle(Vector2.ZERO, 112.0, Color(0, 0, 0, 0.45), true, -1.0, true)
	draw_arc(Vector2.ZERO, 112.0, 0.0, TAU, 48, Color(_iron()["edge"], 0.35), 2.0, true)
	draw_set_transform(Vector2.ZERO)
	if own.ready_:
		draw_texture_rect(own.get_texture(), f, false)
	elif _is.get("doll", "") != "":
		draw_texture_rect(_stand.get_texture(), f, false)
	elif _is.has("thing"):
		UI.stack(self, f.grow(-54.0), _is["thing"], world)
	elif int(_is.get("look", 0)) == 0:
		UI.emblem(self, f.get_center(), SIGNS.get(kind, SIGN)[1], 130.0, 0.8)
	UI.scan(self, f, 0.4)
	hot("round", f, Callable(), "Drag to turn" if own.ready_ or _is.get("doll", "") != "" else "")
	if _down == "round":
		own.turn += (mouse.x - _down_at.x) * 0.01
		_stand.turn += (mouse.x - _down_at.x) * 0.01
		_down_at = mouse
	# ---- and where it can be one of several, which
	var shapes: PackedStringArray = _it().get("shapes", PackedStringArray())
	for i in shapes.size():
		var wide := (f.size.x - 16.0) / shapes.size()
		var b := Rect2(f.position.x + 8.0 + i * wide, f.end.y - 31.0, wide - 4.0, 24.0)
		Iron.label(self, b, shapes[i], house, shape == i, false, 13, 1)
		hot("shape%d" % i, b, func():
			shape = i
			_comes_round()
			game.sound("tick", 0.4))


## What there is to say of it.
func _about(r: Rect2, q: Dictionary) -> void:
	if q.is_empty():
		return
	var ink: Color = INKS[house]
	var y := r.position.y + 20.0
	var fee := _flat(q["fee"])
	UI.text(self, Vector2(r.end.x, y), fee, 21, ink, "label", 2)
	var called := "The %s" % q["name"]
	var px := 24
	while px > 15 and UI.width(called, px, "title") > r.size.x - UI.width(fee, 21, "label") - 10.0:
		px -= 1
	UI.text(self, Vector2(r.position.x, y), called, px, ink, "title")
	y += 8.0
	UI.hair(self, Rect2(r.position.x, y, r.size.x, 1.2), Color(ink, 0.55))
	y += 4.0
	for l in _of_lines(String(q["card"]), 15, r.size.x, 5):
		y += 19.0
		UI.text(self, Vector2(r.position.x, y), l, 15, ink)
	y += 8.0
	if q["does"] != "":
		for l in _of_lines(sentence(q["does"]), 14, r.size.x, 2):
			y += 18.0
			UI.text(self, Vector2(r.position.x, y), l, 14, Color(ink, 0.85))
		y += 6.0
	# ---- whether there will be anybody in it, and how good a one
	if q["why"] == "":
		var awake: bool = q["awake"]
		for l in _of_lines("Somebody will be awake in it." if awake else "There will be nobody in it.", 15, r.size.x, 2):
			y += 19.0
			UI.text(self, Vector2(r.position.x, y), l, 15, ink, "label")
		y += 21.0
		UI.text(self, Vector2(r.position.x, y), "Grade: probably %d" % int(q["grade"]), 15, ink, "text")
		for i in 5:
			draw_rect(UI.snap(Rect2(r.position.x + 142.0 + i * 15.0, y - 10.0, 11.0, 11.0)), Color(ink, 0.95) if i < int(q["grade"]) else Color(ink, 0.18))
		if String(d.get("clerk", "")) == q["id"] and d.get("clerk_says", "") != "":
			y += 5.0
			for l in _of_lines(String(d["clerk_says"]), 14, r.size.x, 3):
				y += 18.0
				UI.text(self, Vector2(r.position.x, y), l, 14, Color(ink, 0.8))
	else:
		y += 6.0
		for l in _of_lines(String(q["why"]), 17, r.size.x, 4):
			y += 22.0
			UI.text(self, Vector2(r.position.x, y), l, 17, Iron.SEALING, "label")
	var arms := int(q["arms"])
	if arms > 0 and q["why"] == "":
		y += 8.0
		for l in _of_lines("With %s of the house to it, %s." % ["one arm" if arms == 1 else "two arms", _flat(arms * 2.0)], 14, r.size.x, 2):
			y += 18.0
			UI.text(self, Vector2(r.position.x, minf(y, r.end.y - 2.0)), l, 14, ink)


func _of_lines(s: String, px: int, wide: float, most: int) -> Array:
	return Array(UI.flow(s, px, wide)).slice(0, most)


## What can be had besides of what is over: up to three, with nobody in them, and each is made before the other.
func _over(r: Rect2, q: Dictionary) -> float:
	var ink: Color = INKS[house]
	UI.hair(self, Rect2(r.position.x, r.position.y, r.size.x, 1.2), Color(ink, 0.55))
	UI.text(self, r.position + Vector2(0, 19), "And of what is over", 15, ink, "label")
	UI.text(self, Vector2(r.end.x, r.position.y + 19), "Up to three, with nobody in them. They are made first, and each takes some %d minutes more" % maxi(roundi(float(d.get("round", 14.0))), 1), 13, Color(ink, 0.75), "text", 2)
	var v: Array = q.get("over", []).filter(func(o): return o["id"] != kind)
	var wide := (r.size.x + 10.0) / 4.0
	for i in v.size():
		var o: Dictionary = v[i]
		var id: String = o["id"]
		var on := more.has(id)
		var why: String = "" if on else String(o["why"])
		if why == "" and q.get("why", "") != "":
			why = q["why"]
		var b := Rect2(r.position + Vector2((i % 4) * wide, 25.0 + (i / 4) * 24.0), Vector2(wide - 14.0, 22.0))
		_puts_a_mark("over" + id, b, sentence(o["name"]), on, func(): _besides(id), why, _flat(o["fee"]))
	return r.end.y


func _besides(id: String) -> void:
	if more.has(id):
		more.remove_at(more.find(id))
	else:
		more.append(id)
	_done = {}
	said = ""
	_asks()
	_adds()
	game.sound("page", 0.25)
	if not more.is_empty() and more.has(id):
		_says_to(id)


## What can be ticked.
func _ticked(r: Rect2) -> float:
	var ink: Color = INKS[house]
	UI.hair(self, Rect2(r.position.x, r.position.y, r.size.x, 1.2), Color(ink, 0.55))
	var v: Array = d.get("ticks", [])
	var wide := (r.size.x + 10.0) / 3.0
	var nobody: bool = not _it().get("awake", true) or who <= 0
	for i in v.size():
		var t: Dictionary = v[i]
		var id: String = t["id"]
		var why := ""
		if nobody and id in ["myself", "free", "keeps"]:
			why = "There is nobody in that one."
		elif id == "off" and who <= 0:
			why = "It is quite still already."
		elif id == "keeps" and ticks["bare"]:
			why = "Nothing is engraved."
		elif id == "myself" and not d.get("on", false):
			why = "They will have to be woken for it. That is done there."
		var b := Rect2(r.position + Vector2((i % 3) * wide, 6.0 + (i / 3) * 24.0), Vector2(wide - 14.0, 22.0))
		_puts_a_mark("tick" + id, b, String(t["name"]), ticks.get(id, false) and why == "", func():
			ticks[id] = not ticks.get(id, false)
			_done = {}
			said = ""
			_adds()
			game.sound("page", 0.25)
			var says: PackedStringArray = d.get("says", PackedStringArray())
			if id == "myself" and ticks[id] and says.size() > 2:
				_clerk = says[2]
				_clerk_next = "", why, _flat(t["coins"]) if float(t["coins"]) > 0.0 else "")
	return r.end.y


## A square to put one's mark in, what it stands for, and what that costs.
func _puts_a_mark(id: String, b: Rect2, words: String, on: bool, fn: Callable, why: String, price: String) -> void:
	var ink: Color = INKS[house]
	var dead := why != ""
	Iron.box(self, Rect2(b.position + Vector2(1, 3), Vector2(16, 16)), on, house, 0.0 if dead else warm(id))
	UI.text(self, Vector2(b.position.x + 25, b.position.y + 16), words, 14, Color(ink, 0.40 if dead else 1.0), "text", 0, b.size.x - 32.0 - UI.width(price, 14, "label"))
	UI.text(self, Vector2(b.end.x - 2.0, b.position.y + 16), price, 14, Color(ink, 0.40 if dead else 0.95), "label", 2)
	hot(id, b, (func(): _came(why, "")) if dead else fn, why)


## The plate, when it is ready, what it comes to, and one's name under it.
func _signs(r: Rect2, q: Dictionary) -> void:
	var ink: Color = INKS[house]
	UI.hair(self, Rect2(r.position.x, r.position.y, r.size.x, 1.6), Color(ink, 0.7))
	var y := r.position.y + 25.0
	# ---- on the plate
	UI.text(self, Vector2(r.position.x, y), "On the plate", 15, ink, "label")
	var f := Rect2(r.position.x + 92.0, y - 21.0, 226.0, 28.0)
	UI.hair(self, Rect2(f.position.x, f.end.y - 1.0, f.size.x, 1.0), Color(ink, 0.6))
	if ticks["bare"]:
		UI.text(self, f.position + Vector2(9, 21), "nothing", 20, Color(ink, 0.5), "hand")
	elif _done.is_empty():
		# (whoever goes about with the arrows gets into it as well)
		hot("name", f, func(): write_in("plate"), "Eighteen letters go on it")
		field("plate", f, plate, func(t: String):
			plate = t.left(18)
			if t.length() > 18:
				_fields["plate"].text = plate
				_fields["plate"].caret_column = 18, "their own name" if who > 0 else "a name", false, func(): _fields["plate"].release_focus(), {"bare": true, "font": UI.font("hand"), "size": 21, "tone": PEN, "faint": Color(ink, 0.45)})
	else:
		UI.text(self, f.position + Vector2(9, 21), plate, 21, PEN, "hand")
	# ---- and when
	var x := f.end.x + 20.0
	var w := r.end.x - x - 168.0
	var minutes := float(q.get("minutes", 0.0)) + more.size() * float(d.get("round", 14.0))
	var cut := maxi(roundi(float(d.get("cut", 0.0))), 1)
	var lines := []
	if not _done.is_empty():
		lines = ["Ready in %d minutes: %s." % [roundi(minutes), _towards(minutes)], "Until the first cut, in %d minutes, they can be had back." % cut if who > 0 else "They will call the number."]
	elif q.get("why", "") == "" and sum.get("word", "") == "":
		lines = ["Ready in %d minutes: %s." % [roundi(minutes), _towards(minutes)], "The first cut is made in %d. Until then they can be had back." % cut if who > 0 else "It is called out when it lies there."]
	for i in lines.size():
		UI.text(self, Vector2(x, r.position.y + 19.0 + i * 18.0), UI.fit(lines[i], 14, "text", w), 14, Color(ink, 1.0 if i == 0 else 0.8))
	# ---- signed
	var all := float(sum.get("all", 0.0))
	var why: String = String(d.get("why", ""))
	if why == "":
		why = String(q.get("why", ""))
	if why == "":
		why = String(sum.get("word", ""))
	if why == "" and _done.is_empty() and all > float(d.get("coins", 0.0)) + 0.004:
		why = "It comes to %s, and you have %s." % [_coins(all), _coins(d.get("coins", 0.0))]
	var b := Rect2(r.end.x - 150.0, r.position.y + 30.0, 150.0, 38.0)
	UI.text(self, Vector2(b.position.x, r.position.y + 21.0), "To pay", 15, ink, "label")
	UI.text(self, Vector2(b.end.x, r.position.y + 22.0), _coins(all), 21, ink, "label", 2)
	if _done.is_empty():
		button("sign", b, "Sign", _signed, {"emblem": "tick", "tone": "amber", "off": why != "", "tip": why})
	else:
		button("on", b, "To Pickup", func(): _on_to("works_pickup"), {"emblem": "doorway", "tone": "amber"})
	var line := r.position.y + 66.0
	UI.text(self, Vector2(r.position.x, line - 4.0), "Signed", 15, Color(ink, 0.85), "label")
	UI.hair(self, Rect2(r.position.x + 92.0, line, 226.0, 1.0), Color(ink, 0.55))
	if not _done.is_empty():
		UI.text(self, Vector2(r.position.x + 100.0, line - 4.0), UI.fit(String(game.hud.me.get("name", "you")), 24, "hand", 214.0), 24, Color(PEN, clampf(_age / 0.5, 0.0, 1.0)), "hand")
		Iron.stamp(self, Vector2(r.position.x + 268.0, line - 16.0), "ORDERED", 27, Iron.SEALING, -0.10, clampf((_age - 0.35) / 0.3, 0.0, 1.0))
	var words := said if said != "" else why
	if words == "" and _done.is_empty():
		words = "What is over belongs to the house. Whoever it is about signs nothing."
	var v := UI.flow(words, 14, r.end.x - x - 168.0)
	for i in mini(v.size(), 2):
		UI.text(self, Vector2(x, r.position.y + 57.0 + i * 17.0), v[i], 14, Color(Iron.SEALING if bad and said != "" or why != "" else ink, 0.95 if said != "" or why != "" else 0.7))


func _signed() -> void:
	var o := _written()
	o["how"] = "make"
	o["why"] = "none"
	var a: Dictionary = world.works_give(lot, o)
	if a.get("word", "") == "":
		_done = {"lot": a.get("lot", 0), "coins": a.get("coins", 0.0)}
		_age = 0.0
	_came(a.get("word", ""), "thud", a.get("said", ""))


## So many coins, without what comes after the point where there is nothing after it.
static func _flat(v: float) -> String:
	return "\u00a4%d" % roundi(v) if absf(v - roundf(v)) < 0.005 else _coins(v)


## When that is by the clock on the wall, as one says it: "this evening, towards nine".
func _towards(minutes: float) -> String:
	const HOURS := ["midnight", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven"]
	var at := float(d.get("hour", 12.0)) + minutes * float(d.get("pace", 1.0))
	var days := int(at / 24.0)
	var h := fposmod(at, 24.0)
	var part := "night" if h < 5.0 or h >= 22.5 else ("morning" if h < 11.5 else ("afternoon" if h < 17.5 else "evening"))
	var day := ""
	if days == 0:
		day = "tonight" if part == "night" else "this " + part
	elif days == 1:
		day = "tomorrow night" if part == "night" else "tomorrow " + part
	else:
		day = "in %d days, in the %s" % [days, part] if part != "night" else "in %d days, at night" % days
	var full := int(h)
	var rest := h - full
	var near := (full + 1) % 24 if rest > 0.5 else full
	var called: String = "noon" if near == 12 else HOURS[near % 12]
	return "%s, %s %s" % [day, "towards" if rest > 0.5 else "about", called]


func _leaf_by(i: int) -> void:
	_turns_to(posmod(tab + i, maxi(d.get("tabs", PackedStringArray()).size(), 1)))
