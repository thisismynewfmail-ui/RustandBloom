extends DroidPage
## A machine at a works. One steps up to it, and it finds every part one has brought: those in the bag, and those on whoever is
## with one. On the left what it has found, and on the right the bench: what a part is and what it would be, side by side, what
## that costs and how long they take over it. One may choose one part or a dozen; they are done one after the other.

const TABS := [["Mend", "toolbox"], ["Spray", "spark"]]
const ONE := 0.8  # seconds at the bench for each, as long as one stands and watches
const NOISES := ["hammer", "servo", "zap", "metal"]

var lot := Vector2i.ZERO
var d := {}
var v := []  # what it has found
var tab := 0
var whose := ""  # only those of this one; all of them, if it is nobody
var chosen := {}  # by what they are called here: `_key`
var to := 5  # as good as that
var coat := 0  # nought is as it came
var sprays := []
var said := ""  # what has just been done, at the foot
var bad := false
var _job := []  # what is still to be done, and in all
var _all := 0
var _spent := 0.0
var _took := 0.0
var _done := 0.0
var _t := 0.0
var _want := 0  # whoever one has come about
var spray := [6.0, 0.5]  # what a coat of paint costs, as far as one knows: whoever sprays says so when it is done


func begin(o: Dictionary) -> void:
	keeps = "desk"
	lot = o.get("lot", Vector2i.ZERO)
	tab = clampi(int(o.get("tab", o.get("page", 0))), 0, 1)
	_want = int(o.get("id", 0))
	sprays = world.sprays()
	_look()
	if v.any(func(p): return int(p["id"]) == _want and _want > 0):
		whose = v.filter(func(p): return int(p["id"]) == _want)[0]["whose"]
	# (whatever is the matter with what one has come about)
	for p: Dictionary in v:
		if whose != "" and p["whose"] == whose and p["part"]["grade"] < 5:
			chosen[_key(p)] = true


func _look() -> void:
	d = world.works_finds(lot)
	v = d.get("parts", [])
	# the worst of it first
	v.sort_custom(func(a, b): return a["part"]["grade"] < b["part"]["grade"] if a["part"]["grade"] != b["part"]["grade"] else String(a["whose"]) < String(b["whose"]))
	var there := {}
	for p: Dictionary in v:
		there[_key(p)] = true
	for k in chosen.keys():
		if not there.has(k):
			chosen.erase(k)


static func _key(p: Dictionary) -> String:
	return "%d %s %d" % [p["id"], p["seat"], p["slot"]]


func _process(dt: float) -> void:
	super(dt)
	_t -= dt
	if _t <= 0.0 and _job.is_empty():
		_t = 0.6
		_look()
	if _job.is_empty():
		return
	# ---- the bench is busy
	var was := _done
	_done += dt / minf(ONE, 6.0 / _all)
	if int(was * 3.0) != int(_done * 3.0):
		game.sound(NOISES[randi() % NOISES.size()] if tab == 0 else "steam", 0.35)
	if _done >= 1.0:
		_done = 0.0
		_one(_job.pop_front())


## The next of them, done by whoever does that here.
func _one(p: Dictionary) -> void:
	var b: Dictionary = world.works_mend(lot, p["id"], p["seat"], p["slot"], to) if tab == 0 else world.works_spray(lot, p["id"], p["seat"], p["slot"], coat)
	if b.get("word", "") != "":
		bad = true
		said = b["word"]
		_job.clear()
		game.sound("click", 0.6)
	else:
		_spent += b["coins"]
		_took += b["hours"]
		if tab == 1:
			spray = [b["coins"], b["hours"]]
		chosen.erase(_key(p))
		game.sound("coin", 0.4)
		if _job.is_empty():
			bad = false
			game.sound("pop", 0.6)
			_look()
			var n := "It is" if _all == 1 else "All %d are" % _all
			if d.get("tickets", []).is_empty():
				said = "%s done: %s, and %s of their time." % [n, _coins(_spent), _hours(_took)]
			else:
				# (work takes its time, and somebody has to do it)
				said = "%s on a ticket, and paid for: %s. About %s of work." % [n, _coins(_spent), _hours(_took)]
			return
	_look()


func _start(some: Array) -> void:
	if some.is_empty() or not _job.is_empty():
		return
	_job = some.duplicate()
	_all = some.size()
	_done = 0.0
	_spent = 0.0
	_took = 0.0
	said = ""


# ------------------------------------------------------------- the page

func paint() -> void:
	dim(0.35)
	var r := middle(1330, 736)
	var q := sheet(r, UI.fit(UI.cut(d.get("name", "The works")), 15, "title", 380.0), "toolbox", "lamp" if _job.is_empty() else "lamp_ice")
	r.position = q.position - Vector2(23, 24)
	tabs("t", Rect2(q.position + Vector2(0, 5), Vector2(300, 34)), TABS, tab, func(i): tab = i; said = "")
	_purse(Rect2(q.end.x - 170, q.position.y + 3, 170, 36), d.get("coins", 0.0))
	button("room", Rect2(q.end.x - 374, q.position.y + 3, 194, 36), "The showroom", func(): _swap("showroom", lot), {"emblem": "plinth", "size": 15, "off": not d.get("makes", false)})
	var z := Rect2(q.position + Vector2(0, 50), Vector2(588, q.size.y - 50))
	_found(z, r)
	_bench(Rect2(z.end.x + 14, z.position.y, q.end.x - z.end.x - 14, z.size.y))


func _shown() -> Array:
	return v if whose == "" else v.filter(func(p): return p["whose"] == whose)


## What it has found: whose, how good, and what a grade more would cost. A press chooses it.
func _found(r: Rect2, whole: Rect2) -> void:
	var names := []
	for p: Dictionary in v:
		if not p["whose"] in names:
			names.append(p["whose"])
	var y := r.position.y
	if names.size() > 1:
		var x := r.position.x
		for n: String in ["all of it"] + names:
			var w := UI.width(sentence(n), 13, "label") + 22.0
			if x + w > r.end.x:
				break
			var one := "" if n == "all of it" else n
			button("whose " + n, Rect2(x, y, w, 28), sentence(n), func(): whose = one, {"on": whose == one, "size": 13})
			x += w + 5.0
		y += 36.0
	var list := _shown()
	r.size.y -= _tickets(r)
	if list.is_empty():
		nothing(Rect2(r.position.x, y, r.size.x, r.end.y - y), "part_arm", "It has found nothing. Bring a part of somebody, in your bag or on them.")
		return
	rows("p", Rect2(r.position.x, y, r.size.x, r.end.y - y - 48.0), list.size(), 52.0, func(i: int, b: Rect2):
		var p: Dictionary = list[i]
		var s: Dictionary = p["part"]
		var id := _key(p)
		var k := "p%d" % i
		var on: bool = chosen.has(id)
		var c := _line(b, true, warm(k) > 0.3 or on)
		if on:
			UI.frame(self, c, UI.GLOW, 1.0)
		# (the square one makes one's mark in)
		var m := UI.snap(Rect2(c.position + Vector2(10, c.size.y * 0.5 - 9), Vector2(18, 18)))
		draw_rect(m, UI.BLACK)
		UI.frame(self, m, UI.GLOW if on else UI.EDGE, 1.0)
		if on:
			UI.icon(self, m.get_center(), "check", 13.0)
		var q := _cell(Rect2(c.position + Vector2(34, 0), c.size - Vector2(34, 0)))
		UI.stack(self, q, s, world)
		UI.text(self, Vector2(q.end.x + 10, c.position.y + 20), "%s %s" % [s["model"], DroidCard.called(DroidCard.seat(s))], 15, NAME, "label", 0, 214.0)
		UI.text(self, Vector2(q.end.x + 10, c.position.y + 38), sentence(p["whose"]), 13, SUB, "text", 0, 214.0)
		DroidCard.pips(self, Vector2(c.position.x + 380.0, c.position.y + 17.0), s["grade"], s["hue"])
		UI.text(self, Vector2(c.position.x + 380.0, c.position.y + 38.0), s["grade_name"], 13, s["hue"], "bold", 2)
		hot(k, c, _choose.bind(id))
		if over == k:
			_card = [s, ""]
		if tab == 1:
			# (here it is what colour it is that one wants to know)
			var had: int = s.get("coat", 0)
			var dab := UI.snap(Rect2(c.end.x - 40.0, c.position.y + 11.0, 28.0, c.size.y - 22.0))
			draw_rect(dab, sprays[had - 1]["hue"] if had > 0 else Color("0a1a16"))
			UI.frame(self, dab, UI.EDGE, 1.0)
			if had == 0:
				draw_line(dab.position + Vector2(3, dab.size.y - 3), Vector2(dab.end.x - 3, dab.position.y + 3), UI.DIM, 1.5, true)
			UI.text(self, Vector2(dab.position.x - 10.0, c.get_center().y + 5), sprays[had - 1]["name"] if had > 0 else "as it came", 14, SUB, "text", 2, 150.0)
			return
		var next: Array = p["mend"].filter(func(x): return x["to"] > s["grade"])
		var all: Array = p["mend"].filter(func(x): return x["to"] == 5)
		UI.text(self, Vector2(c.end.x - 12, c.position.y + 20), "as new" if next.is_empty() else "%s: %s" % [["", "bare", "failing", "worn", "sound", "pristine"][next[0]["to"]], _coins(next[0]["coins"])], 14, UI.COIN if not next.is_empty() else UI.DIM, "label", 2)
		if next.size() > 1:
			UI.text(self, Vector2(c.end.x - 12, c.position.y + 38), "pristine: %s" % _coins(all[0]["coins"]), 13, SUB, "text", 2), false)
	pager("p", whole)
	var w := (r.size.x - 8.0) * 0.5
	var ill := list.filter(func(p): return p["part"]["grade"] < 5 or p["part"]["wear"] > 7 or p["part"]["holes"] > 0)
	button("ill", Rect2(r.position.x, r.end.y - 40, w, 38), "Whatever wants mending (%d)" % ill.size(), func(): for p in ill: chosen[_key(p)] = true, {"emblem": "tick", "size": 14, "off": ill.is_empty()})
	button("none", Rect2(r.position.x + w + 8.0, r.end.y - 40, w, 38), "None of it", func(): chosen.clear(), {"icon": "cross", "size": 14, "off": chosen.is_empty()})


## What one has left here, and how it is getting on: at the foot of `r`. Returns how much room that has taken.
func _tickets(r: Rect2) -> float:
	var t: Array = d.get("tickets", [])
	if t.is_empty():
		return 0.0
	var n := mini(t.size(), 4)
	var high := 28.0 + n * 29.0 + 10.0
	var y := r.end.y - high + 6.0
	var ready := t.filter(func(q): return q["left"] <= 0.0 and int(q["whom"]) == 0)
	y += UI.heading(self, Vector2(r.position.x, y), "Left here" if t.size() <= n else "Left here, %d in all" % t.size(), r.size.x - (170.0 if not ready.is_empty() else 0.0))
	if not ready.is_empty():
		button("call", Rect2(r.end.x - 160.0, y - 27.0, 160.0, 26.0), "Take what is ready", func(): world.works_call(lot); game.sound("cloth", 0.6); _look(), {"tone": "amber", "size": 13})
	for i in n:
		var q: Dictionary = t[i]
		var b := UI.snap(Rect2(r.position.x, y + i * 29.0, r.size.x, 27))
		draw_rect(b, LINE_LOW)
		var done: bool = q["left"] <= 0.0
		UI.sign_at(self, Vector2(b.position.x + 16, b.get_center().y), "check" if done else "hourglass", 15.0)
		UI.text(self, Vector2(b.position.x + 32, b.get_center().y + 5), sentence(q["label"]), 14, NAME if done else SUB, "text", 0, b.size.x - 200.0)
		UI.text(self, Vector2(b.end.x - 10, b.get_center().y + 5), "ready" if done else ("%s to go" % _hours(q["left"]) if q["begun"] else "waits its turn"), 14, UI.GLOW if done else UI.AMBER if q["begun"] else UI.DIM, "text", 2, 160.0)
	return high


func _choose(id: String) -> void:
	said = ""
	if chosen.has(id):
		chosen.erase(id)
	else:
		chosen[id] = true


# ------------------------------------------------------------- the bench

func _bench(r: Rect2) -> void:
	var g := UI.panel(self, r, "On the bench")
	draw_rect(g, UI.BLACK)
	var some: Array = v.filter(func(p): return chosen.has(_key(p)))
	var foot := Rect2(g.position.x + 10, g.end.y - 104, g.size.x - 20, 96)
	if some.is_empty() and _job.is_empty():
		nothing(Rect2(g.position, g.size - Vector2(0, 110)), "part_torso", "Choose what is to be done, one of them or as many as you like.")
	elif some.size() == 1:
		_single(Rect2(g.position + Vector2(10, 6), Vector2(g.size.x - 20, 330)), some[0])
	else:
		_many(Rect2(g.position + Vector2(10, 6), Vector2(g.size.x - 20, 330)), some)
	var y := g.position.y + 344.0
	if tab == 0:
		_grades(Rect2(g.position.x + 10, y, g.size.x - 20, 60))
	else:
		_colours(Rect2(g.position.x + 10, y, g.size.x - 20, foot.position.y - y - 8.0))
	_deed(foot, some)


## One of them, as it is and as it would be.
func _single(r: Rect2, p: Dictionary) -> void:
	var s: Dictionary = p["part"]
	var then: Dictionary = world.part_as(s["lump"], maxi(to, s["grade"]) if tab == 0 else -1, coat if tab == 1 else -1)
	var w := (r.size.x - 46.0) * 0.5
	for i in 2:
		var q: Dictionary = [s, then][i]
		if q.is_empty():
			continue
		var b := UI.snap(Rect2(r.position + Vector2(i * (w + 46.0), 0), Vector2(w, 196)))
		draw_rect(b, Color("02120e"))
		DroidCard.picture(self, b.grow(-8.0), q, world)
		UI.frame(self, b, Color(q["hue"], 0.8), 1.0)
		UI.text(self, b.position + Vector2(9, 18), ["As it is", "As it would be"][i], 13, UI.DIM)
		UI.over(self, Vector2(b.position.x + 9, b.end.y - 9), "%s  %s" % [DroidCard.LETTER[q["grade"]], q["grade_name"]], 15, q["hue"], "bold")
	var m := Vector2(r.position.x + w + 23.0, r.position.y + 98.0)
	draw_polyline([m + Vector2(-7, -14), m + Vector2(6, 0), m + Vector2(-7, 14)], UI.GLOW, 3.4, true)
	var a := DroidCard.about(s, world)
	var z := DroidCard.about(then, world)
	var y := r.position.y + 206.0
	UI.text(self, Vector2(r.position.x + 2, y + 13), "%s, %s" % [UI.titled(a.get("plain", s["name"])), p["whose"]], 15, NAME, "label", 0, r.size.x - 4.0)
	y += 22.0
	var does: Array = a.get("does", [])
	var after: Array = z.get("does", [])
	for i in does.size():
		var n: Dictionary = after[i] if i < after.size() else does[i]
		DroidCard.ability(self, Rect2(r.position.x, y, r.size.x, 22), i, n["name"], n["v"], n["text"], a["person"], does[i]["v"])
		y += 22.0
	for l: Array in a.get("lines", []).slice(1, 3):
		UI.text(self, Vector2(r.position.x + 2, y + 16), l[1], 13, UI.AMBER if l[2] else SUB, "text", 0, r.size.x - 4.0)
		y += 18.0


## A good many of them, side by side.
func _many(r: Rect2, some: Array) -> void:
	var cols := 6
	var px := (r.size.x - UI.GAP * cols) / cols
	UI.text(self, r.position + Vector2(2, 14), "%d parts, one after the other" % some.size() if not some.is_empty() else "They are at it", 15, NAME, "label")
	for i in mini(some.size(), cols * 3):
		var s: Dictionary = some[i]["part"]
		var b := Rect2(r.position + Vector2(1.0 + (i % cols) * (px + UI.GAP), 24.0 + (i / cols) * (px + 20.0)), Vector2(px, px))
		var k := "one/%d" % i
		UI.slot(self, b, false, warm(k) > 0.3)
		UI.stack(self, b, s, world)
		var c := b.get_center().x
		var then := maxi(to, s["grade"])
		if tab == 0:
			UI.text(self, Vector2(c - 12, b.end.y + 15), DroidCard.LETTER[s["grade"]], 13, s["hue"], "head", 1)
			UI.icon(self, Vector2(c, b.end.y + 11), "arrow", 9.0, UI.DIM)
			UI.text(self, Vector2(c + 12, b.end.y + 15), DroidCard.LETTER[then], 13, _hue(then), "head", 1)
		hot(k, b, _choose.bind(_key(some[i])), "Not this one")
		if over == k:
			_card = [s, sentence(some[i]["whose"]) + ". Press to leave it out."]
	if some.size() > cols * 3:
		UI.text(self, Vector2(r.position.x + 2, r.end.y - 2), "and %d more" % (some.size() - cols * 3), 14, UI.DIM)


## As good as what?
func _grades(r: Rect2) -> void:
	UI.text(self, r.position + Vector2(2, 13), "Made as good as", 14, UI.DIM)
	var w := (r.size.x - 4.0 * 5.0) / 5.0
	for g in range(1, 6):
		var b := Rect2(r.position + Vector2((g - 1) * (w + 5.0), 22), Vector2(w, 36))
		button("g%d" % g, b, ["", "Bare", "Failing", "Worn", "Sound", "Pristine"][g], func(): to = g; said = "", {"on": to == g, "size": 14})
		UI.hair(self, Rect2(b.position.x + 8, b.end.y - 6, b.size.x - 16, 2), _hue(g))


## Every colour on the shelf, and the one it came in.
func _colours(r: Rect2) -> void:
	UI.text(self, r.position + Vector2(2, 13), "Sprayed %s" % (String(sprays[coat - 1]["name"]) if coat > 0 else "as it came"), 14, NAME, "label")
	_swatches(Rect2(r.position + Vector2(0, 22), r.size - Vector2(0, 22)), sprays, coat, func(i): coat = i; said = "")


## What it comes to, and the key that has it done.
func _deed(r: Rect2, some: Array) -> void:
	var coins := 0.0
	var hours := 0.0
	var due := []
	for p: Dictionary in some:
		if tab == 1:
			coins += spray[0]
			hours += spray[1]
			due.append(p)
			continue
		for m: Dictionary in p["mend"]:
			if m["to"] == maxi(to, p["part"]["grade"]):
				coins += m["coins"]
				hours += m["hours"]
				due.append(p)
	UI.hair(self, Rect2(r.position.x, r.position.y, r.size.x, 1), UI.FAINT)
	if not _job.is_empty():
		var k := (_all - _job.size() + _done) / float(_all)
		UI.text(self, r.position + Vector2(2, 24), "At the bench: %d of %d" % [mini(_all - _job.size() + 1, _all), _all], 15, UI.AMBER, "label")
		UI.bar(self, Rect2(r.position + Vector2(0, 34), Vector2(r.size.x, 20)), k, "amber")
		for i in 3:
			UI.icon(self, r.position + Vector2(r.size.x * k, 44) + Vector2(sin(age * 31.0 + i * 2.1) * 9.0, -cos(age * 27.0 + i * 1.7) * 9.0), "spark", 9.0, Color(UI.AMBER, 0.8))
		button("halt", Rect2(r.end.x - 150, r.position.y + 60, 150, 34), "That will do", func(): _job.clear(); said = "They stop there.", {"size": 14, "tone": "metal"})
		return
	var has: float = d.get("coins", 0.0)
	var short := coins > has
	if some.is_empty():
		if said != "":
			para(r.position + Vector2(2, 2), said, r.size.x - 4.0, 15, UI.AMBER if bad else UI.GLOW, 3)
		else:
			para(r.position + Vector2(2, 2), "Whatever is taken off somebody loses a grade. Here it is given back, for money.", r.size.x - 4.0, 14, UI.DIM, 3)
		return
	UI.lit(self, r.position + Vector2(2, 27), _coins(coins), 21, UI.RED if short else UI.COIN, "head")
	UI.text(self, r.position + Vector2(2, 48), "You have not got that" if short else ("%s of their time" % sentence(_hours(hours)) if not due.is_empty() else "There is nothing the matter with it"), 14, LACK if short else SUB)
	if said != "":
		UI.text(self, r.position + Vector2(2, 70), said, 14, UI.AMBER if bad else UI.GLOW, "text", 0, r.size.x - 4.0)
	var one: Dictionary = some[0]
	button("do", Rect2(r.end.x - 230, r.position.y + 10, 230, 44), ("Mend it" if tab == 0 else "Spray it") if some.size() == 1 else ("Mend them" if tab == 0 else "Spray them"), _start.bind(due), {"emblem": "toolbox" if tab == 0 else "spark", "tone": "amber", "size": 18, "off": short or due.is_empty(), "tip": "You have not got that" if short else ("They are as good as that already" if due.is_empty() else "")})
	# (from here straight on to whoever is to have it)
	var who := v.filter(func(p): return int(p["id"]) > 1)
	if one["slot"] >= 0 and not who.is_empty():
		button("fit", Rect2(r.end.x - 230, r.position.y + 60, 230, 32), "Fit it to %s" % who[0]["whose"], func(): game.open("droid", {"id": int(who[0]["id"]), "tab": 1}), {"emblem": "part", "size": 14})
	elif int(one["id"]) > 1:
		button("fit", Rect2(r.end.x - 230, r.position.y + 60, 230, 32), "Look %s over" % one["whose"], func(): game.open("droid", {"id": int(one["id"]), "tab": 1}), {"emblem": "droid", "size": 14})
