extends Screen
## Anything made of words: books, letters, who one knows, what one is known for.

var page := ""
var title := ""
var text := ""
var leaf := 0
var data := []
var far := []
var _t := 0.0


func begin(o: Dictionary) -> void:
	page = o.get("page", "book")
	title = o.get("title", "")
	text = o.get("text", "")
	stops = page == "book"
	_load()


func _load() -> void:
	match page:
		"people", "phone": data = world.acquaintances()
		"party": data = world.party()
		"standing":
			data = world.standing(true)
			far = world.standing(false)


func _process(dt: float) -> void:
	super(dt)
	_t += dt
	if _t > 1.0:
		_t = 0.0
		_load()


func paint() -> void:
	dim(0.35)
	match page:
		"book": _book()
		"standing": _standing()
		"party": _party()
		"phone": _phone()
		_: _people()


## Two pages of paper, with a spine.
func _book() -> void:
	var r := Rect2((size - Vector2(980, 620)) * 0.5, Vector2(980, 620))
	modulate.a = clampf(age / 0.15, 0.0, 1.0)
	draw_style_box(UI.box(UI.RUST_DARK, UI.INK, 3, 14, 14), r.grow(14))
	hot("book", r, Callable())
	var lines := UI.wrap(text, 17, 400)
	var per := 21
	var pages := ceili(lines.size() / float(per))
	for s in 2:
		var p := Rect2(r.position + Vector2(s * 490, 0), Vector2(490, 620))
		draw_style_box(UI.box(Color("efe3c6") if s == 0 else Color("f4e9cf"), Color("b99f70"), 1, 6), p)
		for i in 5:
			draw_line(p.position + Vector2((484 - i * 2) if s == 0 else i * 2.0 + 4, 6), p.position + Vector2((484 - i * 2) if s == 0 else i * 2.0 + 4, 614), Color(0.55, 0.42, 0.24, 0.16), 2.0)
		var ink := Color("3a2a20")
		if s == 0 and leaf == 0:
			var tv := UI.wrap(title, 34, 400, "title")
			for i in tv.size():
				draw_string(UI.font("title"), p.position + Vector2(44, 70 + i * 38), tv[i], HORIZONTAL_ALIGNMENT_CENTER, 400, 34, ink)
			UI.sprig(self, p.position + Vector2(210, 90 + tv.size() * 38), 1.0, 1.2)
			var top := 130 + tv.size() * 38
			for i in mini(lines.size(), 13):
				draw_string(UI.font(), p.position + Vector2(44, top + i * 25), lines[i], HORIZONTAL_ALIGNMENT_LEFT, 410, 17, ink)
		else:
			var from := 13 + (leaf * 2 + s - 1) * per
			for i in per:
				if from + i < lines.size():
					draw_string(UI.font(), p.position + Vector2(44, 52 + i * 25), lines[from + i], HORIZONTAL_ALIGNMENT_LEFT, 410, 17, ink)
		draw_string(UI.font("bold"), p.position + Vector2(0, 598), str(leaf * 2 + s + 1), HORIZONTAL_ALIGNMENT_CENTER, 490, 13, Color(ink, 0.6))
	if leaf > 0:
		knob("back", r.position + Vector2(-26, 310), 20, "arrow", func(): leaf -= 1; game.sound("leaves", 0.4))
	if 13 + (leaf * 2 + 1) * per < lines.size():
		knob("next", r.position + Vector2(1006, 310), 20, "arrow", func(): leaf += 1; game.sound("leaves", 0.4))
	knob("close", r.position + Vector2(985, -6), 15, "cross", close, false, "Close", UI.RUST)


func _people() -> void:
	var r := Rect2((size - Vector2(940, 640)) * 0.5, Vector2(940, 640))
	var q := sheet(r, "People you know", "people")
	if data.is_empty():
		para(q.position, "Nobody yet. They will have noticed you before you notice them.", q.size.x, 18, UI.PALE)
	rows("p", q, data.size(), 58.0, _person_row)


func _person_row(i: int, b: Rect2) -> void:
	var p: Dictionary = data[i]
	var k := "p%d" % i
	draw_style_box(UI.box(UI.DEEP.lerp(UI.ENAMEL, snappedf(warm(k), 0.25)), UI.INK, 2, 10), b.grow_individual(0, 0, -6, -6))
	var col := UI.PAPER if p["alive"] else Color(UI.PALE, 0.5)
	UI.icon(self, b.position + Vector2(24, 26), "heart" if p["love"] > 0.4 else ("skull" if not p["alive"] else ("angry" if p["like"] < -0.3 else "person")), 30)
	UI.text(self, b.position + Vector2(50, 22), p["name"], 18, col, "round")
	UI.text(self, b.position + Vector2(50, 42), p["where"], 13, UI.PALE)
	UI.text(self, b.position + Vector2(400, 24), p["status"], 13, UI.PALE, "text", 0, 290)
	var x := b.position.x + 700
	UI.tube(self, Rect2(x, b.position.y + 10, 120, 12), (p["like"] + 1.0) * 0.5, UI.mood((p["like"] + 1.0) * 0.5))
	UI.tube(self, Rect2(x, b.position.y + 28, 120, 12), p["love"], UI.BLOOM)
	hot(k, b, func(): game.open("person", {"id": p["id"]}))
	knob("f%d" % i, Vector2(b.end.x - 30, b.position.y + 25), 13, "heart", func(): world.favourite(p["id"], not p["favourite"]); _keep(p), p["favourite"], "Keep them in your thoughts, and on the title page")


## The favourite waits beside the title when the game next opens.
func _keep(p: Dictionary) -> void:
	Prefs.put("favourite", world.likeness(p["id"]) if not p["favourite"] else {})
	_load()


func _party() -> void:
	var r := Rect2((size - Vector2(780, 560)) * 0.5, Vector2(780, 560))
	var q := sheet(r, "Those who walk with you", "people")
	if data.is_empty():
		para(q.position, "You walk alone. Someone who likes you, or owes you, or has nowhere better to be might come if asked.", q.size.x, 18, UI.PALE)
	rows("q", q, data.size(), 86.0, func(i: int, b: Rect2):
		var p: Dictionary = data[i]
		draw_style_box(UI.box(UI.DEEP, UI.INK, 2, 12), b.grow_individual(0, 0, -6, -8))
		UI.text(self, b.position + Vector2(16, 26), "%s, %s" % [p["name"], p["role"]], 18, UI.PAPER, "round")
		UI.text(self, b.position + Vector2(16, 46), p["status"], 13, UI.PALE, "text", 0, 330)
		for j in 3:
			UI.icon(self, b.position + Vector2(24 + j * 112, 63), ["blood", "food", "moon"][j], 18)
			UI.tube(self, Rect2(b.position + Vector2(36 + j * 112, 57), Vector2(80, 12)), p[["blood", "food", "sleep"][j]], UI.mood(p[["blood", "food", "sleep"][j]]))
		for j in 3:
			button("o%d%d" % [i, j], Rect2(b.end.x - 330 + j * 106, b.position.y + 20, 98, 34), ["Follow", "Wait", "Go home"][j], func(): world.order(p["id"], ["follow", "wait", "home"][j]); _load()))


## A handset reaches anyone else who carries one.
func _phone() -> void:
	var r := Rect2(size.x * 0.5 - 190, 70, 380, 680)
	modulate.a = clampf(age / 0.15, 0.0, 1.0)
	draw_style_box(UI.box(UI.RUST_DARK, UI.INK, 4, 34, 14), r)
	var q := r.grow(-16)
	draw_style_box(UI.box(Color("0e2a33"), UI.INK, 3, 22), q)
	hot("sheet", r, Callable())
	var on := Color("7ff2e2")
	draw_string(UI.font("round"), q.position + Vector2(18, 34), game.hud.me.get("time", ""), HORIZONTAL_ALIGNMENT_LEFT, -1, 20, on)
	draw_string(UI.font(), q.position + Vector2(0, 34), game.hud.me.get("town", ""), HORIZONTAL_ALIGNMENT_RIGHT, q.size.x - 18, 14, Color(on, 0.7))
	var v := data.filter(func(p): return p["phone"] and p["alive"])
	if not world.carries("handset"):
		draw_string(UI.font(), q.position + Vector2(18, 90), "You have no handset.", HORIZONTAL_ALIGNMENT_LEFT, -1, 17, on)
		return
	draw_string(UI.font("bold"), q.position + Vector2(18, 72), "Call", HORIZONTAL_ALIGNMENT_LEFT, -1, 15, Color(on, 0.7))
	if v.is_empty():
		draw_string(UI.font(), q.position + Vector2(18, 104), "Nobody you know carries one.", HORIZONTAL_ALIGNMENT_LEFT, -1, 16, on)
	rows("ph", Rect2(q.position + Vector2(12, 84), q.size - Vector2(24, 110)), v.size(), 50.0, func(i: int, b: Rect2):
		var k := "ph%d" % i
		draw_style_box(UI.box(Color(on, 0.10 + 0.1 * snappedf(warm(k), 0.5)), Color(on, 0.4), 1, 8), b.grow_individual(0, 0, -4, -6))
		draw_string(UI.font("round"), b.position + Vector2(12, 20), v[i]["name"], HORIZONTAL_ALIGNMENT_LEFT, b.size.x - 20, 16, on)
		draw_string(UI.font(), b.position + Vector2(12, 37), v[i]["where"], HORIZONTAL_ALIGNMENT_LEFT, b.size.x - 20, 12, Color(on, 0.7))
		hot(k, b, func(): game.open("meet", {"id": v[i]["id"], "talk": true, "phone": true})))


func _standing() -> void:
	var r := Rect2((size - Vector2(820, 560)) * 0.5, Vector2(820, 560))
	var q := sheet(r, "What they say of you", "star")
	for s in 2:
		var x := q.position.x + s * (q.size.x * 0.5 + 10)
		UI.text(self, Vector2(x, q.position.y + 16), ["In %s" % game.hud.me.get("town", "these parts"), "In the wide world"][s], 19, UI.SUN, "round")
		var v: Array = [data, far][s]
		if v.is_empty():
			UI.text(self, Vector2(x, q.position.y + 50), "Nothing. You could be anybody.", 16, UI.PALE)
		for i in v.size():
			var y := q.position.y + 34 + i * 34
			var bad: bool = v[i]["name"] in ["murderer", "thief", "thug", "despised", "heartbreaker"]
			UI.text(self, Vector2(x, y + 17), String(v[i]["name"]).capitalize(), 17)
			UI.tube(self, Rect2(x + 150, y + 4, q.size.x * 0.5 - 180, 15), v[i]["v"] * clampf((age - i * 0.03) / 0.4, 0.0, 1.0), UI.BLOOD if bad else UI.LEAF)
	var b: Dictionary = world.bounty()
	if b["wanted"] > 0.5:
		para(Vector2(q.position.x, q.end.y - 44), "There is a price of %.0f coins on your head. The watch will take it in money or in time." % b["wanted"], q.size.x, 16, UI.SUN)
	elif b.get("owed", 0.0) > 0.0:
		para(Vector2(q.position.x, q.end.y - 44), "%s expects a tithe of %.0f coins from you." % [b["lord"], b["owed"]], q.size.x, 16, UI.SUN)
