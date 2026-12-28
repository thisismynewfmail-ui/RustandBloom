extends DroidPage
## A machine at a works. One steps up to it, and it finds every part one has brought: those in the bag, and those on whoever is
## with one. On the left what it has found and what one has left here; on the right the bench: what a part is and what it would be,
## side by side, what that costs and how long they take over it. One may choose one part or a dozen.
##
## Nothing is mended by a window. What one pays for is written on a ticket, and somebody has to stand at a bench for as long as it takes
## (`life/bay.rs`); whoever it is about lies there meanwhile, and as long as nothing else has been chosen one can look on.

const TABS := [["Mend", "toolbox"], ["Spray", "spark"], ["Plate", "knot"]]
const GLASS := Vector2(300, 300)
const ONE := 0.35  # seconds for each while they are being written down
const GOOD := ["Broken", "Bare", "Failing", "Worn", "Sound", "Pristine"]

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
var _job := []  # what is still to be written down, and how many in all
var _all := 0
var _spent := 0.0
var _took := 0.0
var _done := 0.0
var _t := 0.0
var _want := 0  # whoever one has come about
var _on := 0  # which of those who are being seen to one is looking at
var _seen := {}  # and all there is to know of them, as of a moment ago
var necks := []  # and those who have a plate at the back of theirs, which could be opened here
var neck := 0
var _turns := {}  # what it would cost to turn what is behind it, tighter and looser, or why not
var spray := [6.0, 0.5]  # what a coat of paint costs, as far as one knows: whoever sprays says so when it is written down


func begin(o: Dictionary) -> void:
	keeps = "desk"
	lot = o.get("lot", Vector2i.ZERO)
	tab = clampi(int(o.get("tab", o.get("page", 0))), 0, 2)
	_want = int(o.get("id", 0))
	_on = int(o.get("on", 0))
	sprays = world.sprays()
	_glass_for(GLASS)
	_look()
	to = clampi(int(d.get("best", 5)), 1, 5)
	if v.any(func(p): return int(p["id"]) == _want and _want > 0):
		whose = v.filter(func(p): return int(p["id"]) == _want)[0]["whose"]
	# (whatever is the matter with what one has come about)
	for p: Dictionary in v:
		if whose != "" and p["whose"] == whose and not p["mend"].is_empty():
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
	if tab == 2:
		_look_at_necks()
		return
	# ---- and whoever of one's own is being seen to
	var them := _seen_to()
	if not them.any(func(t): return int(t["whom"]) == _on):
		_on = int(them[0]["whom"]) if not them.is_empty() else 0
	var who: Dictionary = world.droid(_on) if _on > 0 and chosen.is_empty() else {}
	_sit(_on if who.get("in_sight", false) else 0, who.get("tall", 1.65))


## Whoever is with one and was made, and what could be done to them with a key.
func _look_at_necks() -> void:
	var ids := {}
	for p: Dictionary in v:
		if int(p["id"]) > 1:
			ids[int(p["id"])] = true
	necks = ids.keys().map(func(i): return world.droid(i)).filter(func(w): return not w.is_empty())
	if not ids.has(neck):
		neck = _want if ids.has(_want) else (int(necks[0]["id"]) if not necks.is_empty() else 0)
	_turns = {} if neck == 0 else {true: world.works_turn(lot, neck, true, true), false: world.works_turn(lot, neck, false, true)}
	var w: Array = necks.filter(func(q): return int(q["id"]) == neck)
	_sit(neck if not w.is_empty() and w[0]["in_sight"] else 0, w[0]["tall"] if not w.is_empty() else 1.65)


## The tickets that are about somebody, and not about a thing in a bag: those who are being made for one first of all.
func _seen_to() -> Array:
	var v: Array = d.get("tickets", []).filter(func(t): return int(t["whom"]) > 0)
	v.sort_custom(func(a, b): return a["new"] and not b["new"] if a["new"] != b["new"] else a["begun"] and not b["begun"])
	return v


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
	# ---- one after the other is written down, and goes over the counter
	_done += dt / minf(ONE, 4.0 / _all)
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
		game.sound("page", 0.35)
		if _job.is_empty():
			bad = false
			game.sound("coin", 0.5)
			_look()
			said = "%s on a ticket, and paid for: %s. About %s of work%s." % ["It is" if _all == 1 else "All %d are" % _all, _coins(_spent), _hours(_took), "" if int(d.get("busy", 0)) > 0 else ", when there is somebody to do it"]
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
	tabs("t", Rect2(q.position + Vector2(0, 5), Vector2(306, 34)), TABS, tab, func(i): tab = i; said = ""; _look())
	# (who there is to do it, and how well they can, before one pays)
	var best := int(d.get("best", 0))
	var word := "There is nobody here who could do that" if best == 0 else ("Nobody is at the bench just now" if int(d.get("busy", 0)) == 0 else ("One of them is at the bench" if int(d["busy"]) == 1 else "%d of them are at the benches" % int(d["busy"])))
	if best > 0 and best < 5:
		word += ". %s is as good as it gets here" % GOOD[best]
	UI.text(self, Vector2(q.position.x + 312, q.position.y + 27), word, 14, UI.AMBER if best == 0 or int(d.get("busy", 0)) == 0 else SUB, "text", 0, q.size.x - 312.0 - 386.0)
	_purse(Rect2(q.end.x - 170, q.position.y + 3, 170, 36), d.get("coins", 0.0))
	button("room", Rect2(q.end.x - 374, q.position.y + 3, 194, 36), "The showroom", func(): _swap("showroom", lot), {"emblem": "plinth", "size": 15, "off": not d.get("makes", false)})
	var z := Rect2(q.position + Vector2(0, 50), Vector2(588, q.size.y - 50))
	if tab == 2:
		_necks(z)
		_plate(Rect2(z.end.x + 14, z.position.y, q.end.x - z.end.x - 14, z.size.y))
		return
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
			var had: int = s.get("spray", 0)
			var dab := UI.snap(Rect2(c.end.x - 40.0, c.position.y + 11.0, 28.0, c.size.y - 22.0))
			draw_rect(dab, sprays[had - 1]["hue"] if had > 0 else Color("0a1a16"))
			UI.frame(self, dab, UI.EDGE, 1.0)
			if had == 0:
				draw_line(dab.position + Vector2(3, dab.size.y - 3), Vector2(dab.end.x - 3, dab.position.y + 3), UI.DIM, 1.5, true)
			UI.text(self, Vector2(dab.position.x - 10.0, c.get_center().y + 5), sprays[had - 1]["name"] if had > 0 else "as it came", 14, SUB, "text", 2, 150.0)
			return
		var next: Array = p["mend"].filter(func(x): return x["to"] > s["grade"])
		if p["block"]:
			UI.text(self, Vector2(c.end.x - 12, c.position.y + 20), "cut out of it: %s" % _coins(next[0]["coins"]), 14, UI.COIN, "label", 2)
			return
		UI.text(self, Vector2(c.end.x - 12, c.position.y + 20), ("as new" if s["grade"] == 5 else "no better here") if next.is_empty() else "%s: %s" % [GOOD[next[0]["to"]].to_lower(), _coins(next[0]["coins"])], 14, UI.COIN if not next.is_empty() else UI.DIM, "label", 2)
		if next.size() > 1:
			UI.text(self, Vector2(c.end.x - 12, c.position.y + 38), "%s: %s" % [GOOD[next[-1]["to"]].to_lower(), _coins(next[-1]["coins"])], 13, SUB, "text", 2), false)
	pager("p", whole)
	var w := (r.size.x - 8.0) * 0.5
	var ill := list.filter(func(p): return not p["mend"].is_empty())
	button("ill", Rect2(r.position.x, r.end.y - 40, w, 38), "Whatever wants mending (%d)" % ill.size(), func(): for p in ill: chosen[_key(p)] = true, {"emblem": "tick", "size": 14, "off": ill.is_empty()})
	button("none", Rect2(r.position.x + w + 8.0, r.end.y - 40, w, 38), "None of it", func(): chosen.clear(), {"icon": "cross", "size": 14, "off": chosen.is_empty()})


## What one has left here, and how it is getting on: at the foot of `r`. Returns how much room that has taken. Whatever nobody has begun
## with can be had back, and the money with it.
func _tickets(r: Rect2) -> float:
	var t: Array = d.get("tickets", [])
	if t.is_empty():
		return 0.0
	var fit := mini(t.size(), 4)
	var high := 28.0 + fit * 29.0 + 10.0
	var y := r.end.y - high + 6.0
	var ready := t.filter(func(q): return q["left"] <= 0.0 and int(q["whom"]) == 0)
	y += UI.heading(self, Vector2(r.position.x, y), "Left here" if t.size() <= fit else "Left here, %d in all" % t.size(), r.size.x - (170.0 if not ready.is_empty() else 0.0))
	if not ready.is_empty():
		button("call", Rect2(r.end.x - 160.0, y - 27.0, 160.0, 26.0), "Take what is ready", func(): world.works_call(lot); game.sound("cloth", 0.6); _look(), {"tone": "amber", "size": 13})
	rows("left", Rect2(r.position.x, y, r.size.x, fit * 29.0), t.size(), 29.0, func(i: int, line: Rect2):
		var q: Dictionary = t[i]
		var k := "tk%d" % i
		var b := UI.snap(Rect2(line.position, Vector2(line.size.x, 27)))
		var done: bool = q["left"] <= 0.0
		var whom := int(q["whom"])
		draw_rect(b, LINE if whom > 0 and (warm(k) > 0.3 or whom == _on and chosen.is_empty()) else LINE_LOW)
		if q["begun"] and not done:
			# (how far it has got, along the foot of it)
			UI.hair(self, Rect2(b.position.x, b.end.y - 3.0, b.size.x * float(q["done"]), 3.0), UI.AMBER)
		UI.sign_at(self, Vector2(b.position.x + 16, b.get_center().y), "check" if done else "hourglass", 15.0)
		UI.text(self, Vector2(b.position.x + 32, b.get_center().y + 5), sentence(q["label"]), 14, NAME if done else SUB, "text", 0, b.size.x - 210.0)
		var back: bool = not q["begun"] and not done and not q["new"]
		UI.text(self, Vector2(b.end.x - (34.0 if back else 10.0), b.get_center().y + 5), "ready" if done else ("%s to go" % _hours(q["left"]) if q["begun"] else "waits its turn"), 14, UI.GLOW if done else UI.AMBER if q["begun"] else UI.DIM, "text", 2, 160.0)
		if whom > 0:
			hot(k, b, func(): _on = whom; chosen.clear(); said = ""; _look(), "See how they are getting on with it")
		if back:
			knob("back%d" % i, Vector2(b.end.x - 16.0, b.get_center().y), 9.0, "cross", _back.bind(int(q["id"])), false, "Have it back, and the money"))
	return high


func _back(ticket: int) -> void:
	var b: Dictionary = world.works_back(lot, ticket)
	bad = b["word"] != ""
	said = b["word"] if bad else "They give it back to you, and %s." % _coins(b["coins"])
	game.sound("click" if bad else "coin", 0.5)
	_look()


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
	if some.is_empty() and _job.is_empty() and _on > 0:
		_watched(Rect2(g.position + Vector2(10, 8), Vector2(g.size.x - 20, g.size.y - 18)))
		return
	if some.is_empty() and _job.is_empty():
		nothing(Rect2(g.position, g.size - Vector2(0, 110)), "part_torso", "Choose what is to be done, one of them or as many as you like.")
	elif some.size() == 1:
		_single(Rect2(g.position + Vector2(10, 6), Vector2(g.size.x - 20, 330)), some[0])
	else:
		_many(Rect2(g.position + Vector2(10, 6), Vector2(g.size.x - 20, 330)), some)
	var y := g.position.y + 344.0
	if tab == 1 and d.get("rough", false):
		para(Vector2(g.position.x + 14, y), "There is no booth here to do it in, only a brush, and nobody would thank them for that.", g.size.x - 28.0, 15, UI.AMBER, 2)
	elif tab == 0:
		_grades(Rect2(g.position.x + 10, y, g.size.x - 20, 60))
	else:
		_colours(Rect2(g.position.x + 10, y, g.size.x - 20, foot.position.y - y - 8.0))
	_deed(foot, some)


## Whoever is being seen to, for as long as nothing else has been chosen: they are awake, mostly, and one can look on and talk to them.
func _watched(r: Rect2) -> void:
	var t: Dictionary = _seen_to().filter(func(q): return int(q["whom"]) == _on)[0]
	var who: Dictionary = world.droid(_on) if _t > 0.55 or _seen.is_empty() or int(_seen["id"]) != _on else _seen
	_seen = who
	if who.is_empty():
		return
	var f := UI.snap(Rect2(r.position, GLASS))
	var new: bool = t["new"]
	_behind_glass(f, "%s is not to be seen from here" % who["given"])
	# ---- who it is, and what is being done
	var x := f.end.x + 14.0
	var w := r.end.x - x
	var awake: bool = who["on"] and who["boot"] <= 0.0
	UI.lit(self, Vector2(x, r.position.y + 20), who["given"], 20, UI.GLOW if awake else Color("d8a8b0"), "head", 0, w)
	var y := r.position.y + 28.0
	y += para(Vector2(x, y), sentence(who["body"]) + ".", w, 14, SUB, 3) + 10.0
	y += para(Vector2(x, y), ("Being put together: the head first, so that it can say whether it feels its hands. %d of six parts are on." % who["parts"].size()) if new else sentence(String(t["label"]).get_slice(": ", 1)) + ".", w, 15, INK, 4) + 10.0
	y += para(Vector2(x, y), ("%s is at it." % t["by"]) if t["begun"] and t["by"] != "" else "Nobody has begun with it yet.", w, 14, SUB if t["begun"] else UI.AMBER, 2) + 4.0
	# ---- how far it has got
	y = f.end.y + 14.0
	UI.text(self, Vector2(r.position.x, y + 12), "%s to go" % sentence(_hours(t["left"])) if t["left"] > 0.0 else "They have finished", 15, UI.AMBER, "label")
	UI.bar(self, Rect2(r.position.x, y + 20, r.size.x, 18), t["done"], "amber")
	y += 52.0
	# ---- and what it makes of it
	var b := UI.snap(Rect2(r.position.x, y, r.size.x, 58))
	draw_rect(b, Color("001a22") if awake else LINE_DEAD)
	UI.hair(self, Rect2(b.position, Vector2(3, b.size.y)), UI.CYAN if awake else UI.FAINT)
	UI.sign_at(self, b.position + Vector2(22, 29), "talk" if awake else "night", 22.0)
	var v := UI.flow("\"%s\"" % who["say"] if who["say"] != "" else ("They have switched it off for this. It will know nothing of it." if not new else "There is nobody in yet."), 15, b.size.x - 58.0).slice(0, 2)
	for i in v.size():
		UI.text(self, Vector2(b.position.x + 44, b.get_center().y + 5.0 + (i - (v.size() - 1) * 0.5) * 20.0), v[i], 15, UI.CYAN if awake else UI.DIM)
	var foot := r.end.y - 38.0
	var half := (r.size.x - 8.0) * 0.5
	if said != "":
		para(Vector2(r.position.x, foot - 58.0), said, r.size.x, 14, UI.AMBER if bad else UI.GLOW, 2)
	button("talk", Rect2(r.position.x, foot, half, 36), "Talk to %s" % who["given"], func(): game.open("meet", {"id": _on, "talk": true}), {"emblem": "talk", "size": 15, "off": not awake or who["near"] != "", "tip": "" if awake and who["near"] == "" else (who["near"] if awake else "There is nobody in to talk to")})
	button("over", Rect2(r.position.x + half + 8.0, foot, half, 36), "Look it over", func(): game.open("droid", {"id": _on}), {"emblem": "lens", "size": 15})


## One of them, as it is and as it would be.
func _single(r: Rect2, p: Dictionary) -> void:
	var s: Dictionary = p["part"]
	if p["block"]:
		# (whoever is in a block: there is no telling beforehand what it will be, and they say so)
		var one := UI.snap(Rect2(r.position + Vector2(r.size.x * 0.5 - 110.0, 0), Vector2(220, 196)))
		draw_rect(one, Color("02120e"))
		DroidCard.picture(self, one.grow(-8.0), s, world, 0.6)
		UI.frame(self, one, Color(UI.RED, 0.8), 1.0)
		UI.over(self, Vector2(one.position.x + 9, one.end.y - 9), "in a block", 15, UI.RED, "bold")
		UI.text(self, Vector2(r.position.x + 2, r.position.y + 219), "What is left of %s" % p["whose"], 15, NAME, "label", 0, r.size.x - 4.0)
		para(Vector2(r.position.x + 2, r.position.y + 232), "There is a saw for it, as long as the room. They go along the seams, as far as anybody can still find them, and lay out what comes of it in the order in which it goes. All of it will be there. Hardly any of it will move until it has been mended. The head is awake for most of this, because somebody has to say where it is.", r.size.x - 4.0, 14, SUB, 6)
		return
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


## As good as what? No better than whoever is at the bench can make it.
func _grades(r: Rect2) -> void:
	var best := int(d.get("best", 0))
	UI.text(self, r.position + Vector2(2, 13), "Made as good as", 14, UI.DIM)
	if d.get("rough", false):
		UI.text(self, r.position + Vector2(r.size.x - 2, 13), "It will hold, and it will look like it.", 13, UI.AMBER, "text", 2, 300.0)
	var w := (r.size.x - 4.0 * 5.0) / 5.0
	for g in range(1, 6):
		var b := Rect2(r.position + Vector2((g - 1) * (w + 5.0), 22), Vector2(w, 36))
		button("g%d" % g, b, GOOD[g], func(): to = g; said = "", {"on": to == g, "size": 14, "off": g > best, "tip": "Nobody here could make it that good" if g > best else ""})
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
			# (nobody can be sprayed who is in a block: they would have to be cut out of it first)
			if p["block"]:
				continue
			coins += spray[0]
			hours += spray[1]
			due.append(p)
			continue
		for m: Dictionary in p["mend"]:
			# (whoever is in a block is cut out of it, and nobody asks how well)
			if p["block"] or m["to"] == maxi(to, p["part"]["grade"]):
				coins += m["coins"]
				hours += m["hours"]
				due.append(p)
	UI.hair(self, Rect2(r.position.x, r.position.y, r.size.x, 1), UI.FAINT)
	if not _job.is_empty():
		var k := (_all - _job.size() + _done) / float(_all)
		UI.text(self, r.position + Vector2(2, 24), "Being written down: %d of %d" % [mini(_all - _job.size() + 1, _all), _all], 15, UI.AMBER, "label")
		UI.bar(self, Rect2(r.position + Vector2(0, 34), Vector2(r.size.x, 20)), k, "amber")
		button("halt", Rect2(r.end.x - 150, r.position.y + 60, 150, 34), "That will do", func(): _job.clear(); said = "The others stay with you.", {"size": 14, "tone": "metal"})
		return
	var has: float = d.get("coins", 0.0)
	var short := coins > has
	if tab == 1 and d.get("rough", false):
		return
	if some.is_empty():
		if said != "":
			para(r.position + Vector2(2, 2), said, r.size.x - 4.0, 15, UI.AMBER if bad else UI.GLOW, 3)
		else:
			para(r.position + Vector2(2, 2), "Whatever is taken off somebody loses a grade. Here it is given back, for money.", r.size.x - 4.0, 14, UI.DIM, 3)
		return
	UI.lit(self, r.position + Vector2(2, 27), _coins(coins), 21, UI.RED if short else UI.COIN, "head")
	UI.text(self, r.position + Vector2(2, 48), "You have not got that" if short else ("%s of their time" % sentence(_hours(hours)) if not due.is_empty() else ("There is nothing there that one could spray" if tab == 1 else "There is nothing the matter with it" if some.all(func(p): return p["part"]["grade"] == 5) else ("It is broken. Nobody can put that right but an android factory" if d.get("rough", false) and some.any(func(p): return p["part"]["grade"] == 0) else "They could not make it any better here"))), 14, LACK if short else SUB)
	if said != "":
		UI.text(self, r.position + Vector2(2, 70), said, 14, UI.AMBER if bad else UI.GLOW, "text", 0, r.size.x - 4.0)
	var one: Dictionary = some[0]
	button("do", Rect2(r.end.x - 230, r.position.y + 10, 230, 44), ("Spray it" if tab == 1 else "Cut them out of it" if one["block"] else "Mend it") if some.size() == 1 else ("Mend them" if tab == 0 else "Spray them"), _start.bind(due), {"emblem": "toolbox" if tab == 0 else "spark", "tone": "amber", "size": 18, "off": short or due.is_empty(), "tip": "You have not got that" if short else (("Nobody can be sprayed who is in a block. They would have to be cut out of it first" if tab == 1 else "They are as good as that already") if due.is_empty() else "It is paid for now, and done when somebody has done it")})
	# (from here straight on to whoever is to have it)
	var who := v.filter(func(p): return int(p["id"]) > 1)
	if one["slot"] >= 0 and not who.is_empty():
		button("fit", Rect2(r.end.x - 230, r.position.y + 60, 230, 32), "Fit it to %s" % who[0]["whose"], func(): game.open("droid", {"id": int(who[0]["id"]), "tab": 1}), {"emblem": "part", "size": 14})
	elif int(one["id"]) > 1:
		button("fit", Rect2(r.end.x - 230, r.position.y + 60, 230, 32), "Look %s over" % one["whose"], func(): game.open("droid", {"id": int(one["id"]), "tab": 1}), {"emblem": "droid", "size": 14})


# ------------------------------------------------------------- the plate at the back of its neck

## Whose could be opened: everybody who is with one and was made, and how tightly each of them is held.
func _necks(r: Rect2) -> void:
	if necks.is_empty():
		nothing(r, "part_head", "There is nobody with you who has one.")
		return
	rows("neck", r, necks.size(), 70.0, func(i: int, b: Rect2):
		var who: Dictionary = necks[i]
		var k := "neck%d" % i
		var on: bool = int(who["id"]) == neck
		var c := _line(b, true, warm(k) > 0.3 or on)
		if on:
			draw_rect(Rect2(c.position, Vector2(3, c.size.y)), UI.CYAN)
		var q := _cell(c)
		DroidCard.picture(self, q.grow(-2.0), who["parts"]["head"], world, 1.0 if who["on"] else 0.5)
		UI.text(self, Vector2(q.end.x + 12, c.position.y + 26), who["name"], 16, NAME, "label", 0, 220.0)
		UI.text(self, Vector2(q.end.x + 12, c.position.y + 47), "%s, %s" % [sentence(who["class"]), who["whose"]], 13, SUB, "text", 0, 220.0)
		UI.sign_at(self, Vector2(c.position.x + 322, c.position.y + 21), "knot", 17.0)
		UI.bar(self, Rect2(c.position.x + 340, c.position.y + 14, c.size.x - 354, 14), who["govern"], "ice")
		UI.text(self, Vector2(c.position.x + 340, c.position.y + 48), who["governed"], 14, SUB, "text", 0, c.size.x - 354.0)
		hot(k, c, func(): neck = int(who["id"]); said = ""; _look()))


## An eighth of a turn, and it does not hurt. One way it does as it is told before it has thought about it; the other way it can think about
## it first, and may say no.
func _plate(r: Rect2) -> void:
	var g := UI.panel(self, r, "The plate at the back of its neck")
	draw_rect(g, UI.BLACK)
	var w: Array = necks.filter(func(q): return int(q["id"]) == neck)
	if w.is_empty():
		return
	var who: Dictionary = w[0]
	var f := UI.snap(Rect2(g.position + Vector2(10, 8), GLASS))
	_behind_glass(f, "%s is not to be seen from here" % who["given"])
	var x := f.end.x + 14.0
	var wide := g.end.x - 10.0 - x
	UI.lit(self, Vector2(x, f.position.y + 20), who["given"], 20, UI.GLOW if who["on"] else Color("d8a8b0"), "head", 0, wide)
	var y := f.position.y + 32.0
	y += para(Vector2(x, y), "Somebody here has a key to it. What is behind it takes an eighth of a turn, and that does not hurt.", wide, 15, INK, 5) + 10.0
	para(Vector2(x, y), "Tight, it does as it is told before it has thought about it. Loose, it can think about it first.", wide, 14, SUB, 5)
	y = f.end.y + 12.0
	var z := Rect2(g.position.x + 10, y, g.size.x - 20, 29)
	_meter(z, 0, "knot", "Governor", who["govern"], "ice", who["governed"])
	_meter(Rect2(z.position + Vector2(0, 29), z.size), 1, "safety", "Trusts you", (float(who["trust"]) + 1.0) * 0.5, UI.tone((float(who["trust"]) + 1.0) * 0.5), "would go anywhere with you" if who["trust"] > 0.6 else ("somewhat" if who["trust"] > 0.12 else ("hardly" if who["trust"] > -0.12 else "not at all")))
	y += 68.0
	# ---- in its own words, if it has any for that
	var b := UI.snap(Rect2(z.position.x, y, z.size.x, 52))
	var awake: bool = who["on"] and who["boot"] <= 0.0
	draw_rect(b, Color("001a22") if awake else LINE_DEAD)
	UI.hair(self, Rect2(b.position, Vector2(3, b.size.y)), UI.CYAN if awake else UI.FAINT)
	var v2 := UI.flow("\"%s\"" % who["say"] if who["say"] != "" else "There is nobody in to ask.", 15, b.size.x - 26.0).slice(0, 2)
	for i in v2.size():
		UI.text(self, Vector2(b.position.x + 14, b.get_center().y + 5.0 + (i - (v2.size() - 1) * 0.5) * 20.0), v2[i], 15, UI.CYAN if awake else UI.DIM)
	var foot := g.end.y - 58.0
	if said != "":
		para(Vector2(z.position.x + 2, foot - 48.0), said, z.size.x - 4.0, 15, UI.AMBER if bad else UI.GLOW, 2)
	var half := (z.size.x - 8.0) * 0.5
	for i in 2:
		var tight: bool = i == 1
		var a: Dictionary = _turns.get(tight, {})
		var no: String = a.get("word", "There is nobody here who has a key to that.")
		var short: bool = no == "" and a["coins"] > d.get("coins", 0.0)
		var word := "%s%s" % ["Tighten it" if tight else "Let it out", ", %s" % _coins(a["coins"]) if no == "" else ""]
		var at := Rect2(z.position.x + i * (half + 8.0), foot, half, 48)
		var o := {"emblem": "press" if tight else "wings", "tone": "red" if tight else "amber", "size": 16, "off": no != "" or short, "tip": no if no != "" else ("You have not got that" if short else ("It will not say no to you again, and it will know who had that done" if tight else "It will say so from then on, if it would sooner not"))}
		if tight:
			_twice_over("tight", at, word, "Take that from it?", _turn_it.bind(true), o)
		else:
			button("loose", at, word, _turn_it.bind(false), o)


func _turn_it(tight: bool) -> void:
	var who: Dictionary = necks.filter(func(q): return int(q["id"]) == neck)[0]
	var a: Dictionary = world.works_turn(lot, neck, tight, false)
	bad = a["word"] != ""
	said = a["word"] if bad else ("%s gets up off the stool, and waits to be told what to do." if tight else "%s gets up off the stool, and looks at you for rather longer than it used to.") % who["given"]
	game.sound("click" if bad else "servo", 0.6)
	_look()
