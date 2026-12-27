class_name DroidBench
extends RefCounted
## The overseer's tool for those who were made (F6): one set down of any kind, model, grade and colour, with whatever is to be
## missing already gone; and of whoever has been chosen, every part taken off, made worse or better or sprayed, the cell run
## down, the governor turned, the switch thrown. It keeps its own things and paints on the page it is given (`admin.gd`).

const SIX := ["head", "torso", "left_arm", "right_arm", "left_leg", "right_leg"]
const GRADES := ["Pristine", "Sound", "Worn", "Failing", "Bare"]
const YEARS := [["New", 0], ["Five years old", 5], ["Fifteen years old", 15]]

var page: Screen
var book := []
var sprays := []
var kind := 2  # which class, by its place in the book: a nandroid
var model := 0
var grade := 0
var coat := 0
var years := 0
var lose := {}
var mine := false
var asleep := false
var charge := 1.0
var who := {}  # whoever has been chosen, if that is one of them


func begin(p: Screen) -> void:
	page = p
	book = p.world.droid_book()
	sprays = p.world.sprays()


## What there is to know of whoever has been chosen.
func look() -> void:
	who = page.world.droid(page.chosen) if page.chosen > 0 and page.who.get("droid", false) else {}


# ------------------------------------------------------------- one more of them

func set_down(at: Vector3) -> void:
	var o := {"class": book[kind]["key"], "model": model, "coat": coat, "lose": ",".join(lose.keys()), "worn": YEARS[years][1], "mine": mine, "off": asleep, "charge": charge}
	if grade > 0 or years == 0:
		o["grade"] = 5 - grade
	var id: int = page.world.droid_make(o, at)
	if id > 0:
		page._choose(id)
		page.leaf = 2
		page.game.sound("servo", 0.7)


## `q`: the glass of its window.
func paint(q: Rect2) -> void:
	var p := page
	var x := q.position.x
	var y := q.position.y
	var w := q.size.x
	var half := (w - 6.0) * 0.5
	for i in book.size():
		p.button("kind%d" % i, Rect2(x + (i % 2) * (half + 6.0), y + (i / 2) * 34.0, half, 30), UI.titled(book[i]["name"]), func(): kind = i; model = 0, {"on": kind == i, "size": 13})
	p.toggle("yours", Rect2(x + half + 10.0, y + 68.0, half - 10.0, 30), "Yours", mine, func(v): mine = v, "The papers are in your name")
	y += 108.0
	var v: Array = book[kind]["models"]
	y += UI.heading(p, Vector2(x, y), "Which model", w)
	var long := clampf(floorf((q.end.y - y - 300.0) / 44.0), 3.0, 8.0) * 44.0
	p.rows("models", Rect2(x, y, w, long), v.size(), 44.0, func(i: int, b: Rect2):
		var k := "model%d" % i
		UI.row(p, b, i, model == i, p.warm(k) > 0.3)
		UI.text(p, b.position + Vector2(12, 19), v[i]["name"], 15, UI.GLOW if model == i else UI.TEXT, "label", 0, b.size.x - 90.0)
		UI.text(p, b.position + Vector2(12, 36), v[i]["maker"], 12, UI.DIM, "text", 0, b.size.x - 90.0)
		UI.text(p, Vector2(b.end.x - 10, b.get_center().y + 5), "¤%.0f" % v[i]["price"], 13, UI.COIN, "label", 2)
		p.hot(k, b, func(): model = i, v[i]["words"]))
	y += long + 10.0
	p.drop("grade", Rect2(x, y, half, 30), GRADES, grade, func(i): grade = i)
	p.drop("years", Rect2(x + half + 6.0, y, half, 30), YEARS, years, func(i): years = i, "", "What so many years, and whoever had it, would have done to it")
	y += 38.0
	p.drop("coat", Rect2(x, y, half, 30), ["As it came"] + sprays.map(func(s): return UI.titled(s["name"])), coat, func(i): coat = i)
	p.toggle("dark", Rect2(x + half + 10.0, y, half - 10.0, 30), "Off", asleep, func(b): asleep = b, "Switched off, and there until somebody switches it on")
	y += 40.0
	UI.text(p, Vector2(x + 2, y + 20), "Cell", 14, UI.TEXT, "bold")
	p.slider("cell", Rect2(x + 48, y, w - 130, 30), charge, 0.0, 1.0, func(c): charge = c, "%d%%" % roundi(charge * 100.0))
	y += 38.0
	y += UI.heading(p, Vector2(x, y), "Without", w)
	var s := (w - 25.0) / 6.0
	for i in SIX.size():
		var at: String = SIX[i]
		var b := Rect2(x + i * (s + 5.0), y, s, s)
		var gone := lose.has(at)
		var can: bool = at != "head" and (v[model]["legs"] or not at.ends_with("leg")) and (v[model]["arms"] or not at.ends_with("arm"))
		UI.pane_key(p, b, DroidCard.SIGN[at], 3 if not can else (1 if p.warm("lose" + at) > 0.4 else 0), s * 0.6, UI.RED if gone else (UI.GLOW if can else UI.FAINT))
		if gone:
			p.draw_line(b.position + Vector2(8, 8), b.end - Vector2(8, 8), UI.RED, 3.0, true)
		if can:
			p.hot("lose" + at, b, _lose.bind(at), "%s %s" % ["Without" if not gone else "With", "a " + DroidCard.called(at)])
	y += s + 8.0
	UI.text(p, Vector2(x + 2, minf(y + 14.0, q.end.y - 2.0)), "Press the ground, and there it stands.", 14, UI.DIM)


func _lose(at: String) -> void:
	if lose.has(at):
		lose.erase(at)
	else:
		lose[at] = true


# ------------------------------------------------------------- whoever has been chosen

func _do(what: String, v: float, noise := "tick") -> void:
	var no: String = page.world.droid_tweak(page.chosen, what, v)
	if no != "":
		page.game.hud.toast(no, "warn", "droid")
	if noise != "" or no != "":
		page.game.sound(noise if no == "" else "click", 0.5)
	page.who = page.world.person(page.chosen)
	look()


func chosen(r: Rect2) -> void:
	var p := page
	if who.is_empty():
		return
	var x := r.position.x
	var y := r.position.y
	var w := r.size.x
	for i in SIX.size():
		var at: String = SIX[i]
		var s = who["parts"].get(at)
		var b := UI.snap(Rect2(x, y, w, 40))
		UI.row(p, b, i)
		UI.slot(p, Rect2(b.position + Vector2(3, 3), Vector2(34, 34)))
		if s is Dictionary:
			UI.stack(p, Rect2(b.position + Vector2(3, 3), Vector2(34, 34)), s, p.world)
			UI.text(p, b.position + Vector2(46, 17), "%s %s" % [s["model"], DroidCard.called(DroidCard.seat(s))], 14, UI.TEXT, "label", 0, w - 200.0)
			UI.text(p, b.position + Vector2(46, 33), s["grade_name"], 13, s["hue"], "bold")
			var g: int = s["grade"]
			for k: Array in [["worse", "minus", g - 1, w - 146.0, "A grade less"], ["better", "plus", g + 1, w - 112.0, "A grade more"]]:
				var can: bool = k[2] <= 5 and k[2] >= (1 if at == "head" else 0)
				p.button(k[0] + at, Rect2(b.position + Vector2(k[3], 6), Vector2(30, 28)), "", _do.bind("grade:" + at, float(k[2])), {"icon": k[1], "off": not can, "tip": k[4] if can else ""})
			if at != "head":
				p.button("off" + at, Rect2(b.position + Vector2(w - 74.0, 6), Vector2(68, 28)), "Off", _do.bind("off:" + at, 1.0, "servo"), {"tone": "red", "size": 13, "tip": "Into your bag, and a grade worse"})
			if Rect2(b.position, Vector2(40, 40)).has_point(p.mouse):
				p._card = [s, ""]
		else:
			UI.icon(p, b.position + Vector2(20, 20), DroidCard.SIGN[at], 22.0, Color(UI.RED, 0.6) if who["sockets"].has(at) else UI.FAINT)
			UI.text(p, b.position + Vector2(46, 25), "No %s" % DroidCard.called(at), 14, Color("e8687e") if who["sockets"].has(at) else UI.DIM, "label")
		y += 42.0
	y += 6.0
	for l: Array in [["charge", "Cell", "cell", who["charge"]], ["govern", "Governor", "knot", who["govern"]], ["dread", "Dread", "uneasy", who["dread"]]]:
		UI.emblem(p, Vector2(x + 12, y + 15), l[2], 18.0)
		UI.text(p, Vector2(x + 28, y + 20), l[1], 14, UI.TEXT, "text", 0, 70.0)
		p.slider("d" + l[0], Rect2(x + 98, y, w - 176, 30), l[3], 0.0, 1.0, func(v): _do(l[0], v, ""), "%d%%" % roundi(float(l[3]) * 100.0))
		y += 34.0
	y += 4.0
	var third := (w - 10.0) / 3.0
	var on: bool = who["on"]
	var yours: bool = who["owner"] == 1
	p.button("dswitch", Rect2(x, y, third, 34), "Switch off" if on else "Switch on", _do.bind("on", 0.0 if on else 1.0, "servo"), {"icon": "power", "size": 13})
	p.button("dmine", Rect2(x + third + 5.0, y, third, 34), "Nobody's" if yours else "Yours", _do.bind("mine", 0.0 if yours else 1.0, "page"), {"emblem": "doc", "size": 13, "on": yours})
	p.button("dnew", Rect2(x + 2.0 * (third + 5.0), y, third, 34), "As new", _do.bind("new", 1.0, "metal"), {"emblem": "toolbox", "size": 13})
	y += 40.0
	p.drop("dcoat", Rect2(x, y, w * 0.5 - 3.0, 32), ["As it came"] + sprays.map(func(s): return UI.titled(s["name"])), -1, func(i): _do("coat:all", float(i), "steam"), "Spray it...")
	p.button("dopen", Rect2(x + w * 0.5 + 3.0, y, w * 0.5 - 3.0, 32), "Its own page", func(): p.game.open("droid", {"id": p.chosen}), {"emblem": "droid", "size": 14})
	y += 40.0
	UI.text(p, Vector2(x + 2, y + 12), "%s. %s." % [Screen.sentence(who["whose"]), Screen.sentence(who["bears"])], 13, UI.DIM, "text", 0, w - 4.0)
