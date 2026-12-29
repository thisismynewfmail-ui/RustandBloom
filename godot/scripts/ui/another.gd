extends DroidPage
## Somebody is to be made a second time. On the left whose head it could be, in the middle the form, which has five lines, and on the right whoever it is
## about, who has not been asked. Once that is signed the same page shows how far it has got: what is being done, what is on the wire, whose face goes
## with it, and a lever; and one has a hand free for as long as it takes. When it is over there are two of them, and nothing here asks which of them one
## means (`life/double.rs`).

const GLASS := Vector2(300, 330)
const WARM := Color("f0a848")
const COLD := Color("6fb4ff")
const DULL := Color("3f7f6c")
const TOLD := [["Yes", 1], ["No", 0], ["Not required", -1]]
const NOTCH := ["", "the frame", "the plates", "the hair", "the paint"]
const HAND := [["pad", "Open the pad", "She need not look any more. It is the kindest thing one can do there, and she jumps more easily"], ["wire", "Touch the wire", "It is not thick"], ["turn", "Once round, in the dark", "When it is over. Nobody can say any more which is which, but the two of them"]]

var lot := Vector2i.ZERO
var d := {}
var necks := []  # whoever is with one and was made, and whoever of one's own stands about in that house
var id := 0
var offers := []
var kind := "moved"
var mint := true
var told := -1
var notch := 3
var rest := false  # only what is missing, of somebody who was left in the dark in the middle of it
var brought := []  # heads that nobody is in, and that one has with one
var into := -1  # which of them, by its place in the bag
var asked := false
var answer := ""
var said := ""
var bad := false
var under := {}  # what is under way
var done := {}  # those that are over, and that one has seen: by their numbers
var faces := {}  # those that have been on the pane, by the bead they go with
var other := false  # is it the other one one is looking at?
var _t := 0.0


func begin(o: Dictionary) -> void:
	keeps = "desk"
	lot = o.get("lot", Vector2i.ZERO)
	id = int(o.get("id", 0))
	_glass_for(GLASS)
	_look()


func _process(dt: float) -> void:
	super(dt)
	_t -= dt
	if _t <= 0.0:
		_t = 0.3
		_look()


func _look() -> void:
	d = world.works_finds(lot)
	var all: Array = world.copy_state(lot)
	var was := int(under.get("no", 0))
	all = all.filter(func(q): return not q["over"] or not done.has(int(q["no"])))
	under = all[0] if not all.is_empty() else {}
	if int(under.get("no", 0)) != was:
		faces.clear()
		other = false
		said = ""
	var ids := {}
	for i: int in world.copy_whom(lot):
		ids[i] = true
	necks = ids.keys().map(func(i): return world.droid(i)).filter(func(w): return not w.is_empty())
	if not under.is_empty():
		var who: Dictionary = world.droid(int(under["copy"] if other and under["opened"] else under["of"]))
		_sit(int(who.get("id", 0)) if who.get("in_sight", false) else 0, who.get("tall", 0.3))
		return
	if not ids.has(id):
		id = int(necks[0]["id"]) if not necks.is_empty() else 0
		_forget()
	offers = world.copy_offers(id) if id > 0 else []
	brought = world.copy_heads(id) if id > 0 else []
	if not brought.any(func(h): return int(h["slot"]) == into):
		into = -1
	var w := _who()
	_sit(id if w.get("in_sight", false) else 0, w.get("tall", 1.65))


func _forget() -> void:
	asked = false
	answer = ""
	said = ""
	rest = false


func _who() -> Dictionary:
	var v := necks.filter(func(q): return int(q["id"]) == id)
	return v[0] if not v.is_empty() else {}


func _offer() -> Dictionary:
	var v := offers.filter(func(o): return o["kind"] == kind)
	return v[0] if not v.is_empty() else {}


func paint() -> void:
	dim(0.35)
	var r := middle(1180, 700)
	var q := sheet(r, UI.fit(UI.cut(d.get("name", "The works")), 15, "title", 380.0), "droid", "lamp" if under.is_empty() else "lamp_ice")
	_purse(Rect2(q.end.x - 170, q.position.y + 3, 170, 36), d.get("coins", 0.0))
	button("back", Rect2(q.end.x - 374, q.position.y + 3, 194, 36), "The benches", func(): _swap("works", lot), {"emblem": "toolbox", "size": 15})
	var z := Rect2(q.position + Vector2(0, 50), q.size - Vector2(0, 50))
	if not under.is_empty():
		_watch_it(z)
		return
	UI.text(self, Vector2(q.position.x + 2, q.position.y + 27), "They can make another of somebody here. The one there was looks on.", 15, SUB, "text", 0, q.size.x - 390.0)
	_whose(Rect2(z.position, Vector2(262, z.size.y)))
	_form(Rect2(z.position + Vector2(276, 0), Vector2(z.size.x - 276 - 324, z.size.y)))
	_her(Rect2(z.end.x - 310, z.position.y, 310, z.size.y))


# ------------------------------------------------------------- whose, what, and for how much

func _whose(r: Rect2) -> void:
	if necks.is_empty():
		nothing(r, "part_head", "There is nobody here of your own who was made. They would have to have a head here.")
		return
	rows("whose", r, necks.size(), 62.0, func(i: int, b: Rect2):
		var who: Dictionary = necks[i]
		var k := "whose%d" % i
		var on: bool = int(who["id"]) == id
		var c := _line(b, true, warm(k) > 0.3 or on)
		if on:
			draw_rect(Rect2(c.position, Vector2(3, c.size.y)), UI.CYAN)
		var q := _cell(c)
		DroidCard.picture(self, q.grow(-2.0), who["parts"]["head"], world, 1.0 if who["on"] else 0.5)
		UI.text(self, Vector2(q.end.x + 10, c.position.y + 24), who["name"], 15, NAME, "label", 0, c.end.x - q.end.x - 16.0)
		UI.text(self, Vector2(q.end.x + 10, c.position.y + 43), who["whose"], 13, SUB, "text", 0, c.end.x - q.end.x - 16.0)
		hot(k, c, func(): id = int(who["id"]); _forget(); _look()))


## Five lines. There is none for what she thinks of it.
func _form(r: Rect2) -> void:
	var g := UI.panel(self, r, "To be filled in")
	draw_rect(g, Color("0b0f0a"))
	var who := _who()
	var o := _offer()
	if who.is_empty() or o.is_empty():
		return
	var x := g.position.x + 14.0
	var w := g.size.x - 28.0
	var y := g.position.y + 10.0
	y = _asks(x, y, w, "Whose is it", "%s, %s" % [who["name"], who["whose"]])
	UI.text(self, Vector2(x, y + 14), "What is wanted", 13, UI.DIM)
	y += 20.0
	for i in offers.size():
		var p: Dictionary = offers[i]
		var on: bool = p["kind"] == kind
		var b := Rect2(x, y, w, 29)
		var c := _line(b, true, on or warm("kind%d" % i) > 0.3)
		if on:
			UI.icon(self, Vector2(c.position.x + 13, c.get_center().y), "check", 12.0)
		UI.text(self, Vector2(c.position.x + 28, c.get_center().y + 5), p["name"], 15, UI.GLOW if on else NAME, "label", 0, w - 130.0)
		UI.text(self, Vector2(c.end.x - 10, c.get_center().y + 5), _coins(_asked_for(p)), 14, UI.COIN, "label", 2)
		hot("kind%d" % i, c, func(): kind = p["kind"]; said = "", p["about"])
		y += 29.0
	y += 6.0
	y += para(Vector2(x, y), o["about"], w, 14, SUB, 2) + 8.0
	var half: bool = kind == "true" and int(o["rest"]) > 0
	if kind == "other" and not brought.is_empty():
		# (one after the other, if one has several with one)
		var slots := brought.map(func(h): return int(h["slot"]))
		var h: Dictionary = brought[maxi(slots.find(into), 0)]
		var next: int = slots[(slots.find(into) + 1) % slots.size()]
		UI.text(self, Vector2(x, y + 19), "Which head", 13, UI.DIM)
		button("theirs", Rect2(x + 120.0, y, (w - 120.0) / 2.0 - 5.0, 28), "One of theirs", func(): into = -1, {"on": into < 0, "size": 13, "tip": "Whatever there is in the magazine that is not hers"})
		button("mine", Rect2(x + 120.0 + (w - 120.0) / 2.0, y, (w - 120.0) / 2.0 - 5.0, 28), UI.fit("Yours: %s" % h["part"]["model"], 13, "label", (w - 120.0) / 2.0 - 20.0), func(): into = next, {"on": into >= 0, "size": 13, "tip": "%s, which you have with you" % sentence(h["part"]["plain"])})
	elif half:
		var three := [["As it is", "With whatever has been done to it"], ["As it was", "As on the day it was made"], ["Only the rest", "%s was left in the dark in the middle of it, and is to have what is missing. Bring both" % o["rest_name"]]]
		UI.text(self, Vector2(x, y + 19), "As it is, or", 13, UI.DIM)
		for n in 3:
			button("mint%d" % n, Rect2(x + 120.0 + n * ((w - 120.0) / 3.0), y, (w - 120.0) / 3.0 - 5.0, 28), three[n][0], func(): rest = n == 2; mint = n == 1 or n == 2 and mint, {"on": rest if n == 2 else not rest and mint == (n == 1), "size": 13, "tip": three[n][1]})
	elif kind == "part":
		UI.text(self, Vector2(x, y + 19), "As far as", 13, UI.DIM)
		for n in range(1, 5):
			button("n%d" % n, Rect2(x + 120.0 + (n - 1) * ((w - 120.0) / 4.0), y, (w - 120.0) / 4.0 - 5.0, 28), sentence(NOTCH[n]), func(): notch = n, {"on": notch == n, "size": 13})
	else:
		UI.text(self, Vector2(x, y + 19), "As it is, or", 13, UI.DIM)
		for n in 2:
			button("mint%d" % n, Rect2(x + 120.0 + n * ((w - 120.0) / 2.0), y, (w - 120.0) / 2.0 - 5.0, 28), ["As it is", "As it was"][n], func(): mint = n == 1, {"on": mint == (n == 1), "size": 13, "off": kind == "moved" and n == 0, "tip": ["With whatever has been done to it", "As on the day it was made"][n]})
	y += 36.0
	UI.text(self, Vector2(x, y + 19), "Has it been told", 13, UI.DIM)
	for n in 3:
		button("told%d" % n, Rect2(x + 120.0 + n * ((w - 120.0) / 3.0), y, (w - 120.0) / 3.0 - 5.0, 28), TOLD[n][0], func(): told = TOLD[n][1], {"on": told == TOLD[n][1], "size": 13})
	y += 40.0
	var price := _asked_for(o)
	if half and rest:
		price = o["rest_price"]
	elif kind == "other" and into >= 0:
		price = brought.filter(func(h): return int(h["slot"]) == into)[0]["price"]
	var short: bool = price > d.get("coins", 0.0)
	UI.hair(self, Rect2(x, y, w, 1), UI.FAINT)
	UI.lit(self, Vector2(x, y + 34), _coins(price), 22, UI.RED if short else UI.COIN, "head")
	UI.text(self, Vector2(x, y + 54), "You have not got that" if short else "It takes them not quite three minutes", 13, LACK if short else SUB)
	_twice_over("sign", Rect2(x + w - 210.0, y + 10.0, 210.0, 44.0), "Sign", "Signed, then?", _sign, {"emblem": "doc", "tone": "amber", "size": 18, "off": short, "tip": "You have not got that" if short else ""})
	if said != "":
		para(Vector2(x, y + 66.0), said, w, 14, UI.AMBER if bad else UI.GLOW, 3)


## What is asked for that, as it has been filled in so far.
func _asked_for(o: Dictionary) -> float:
	if o["kind"] == "part":
		return o["steps"][notch - 1]
	return o["mint"] if mint or o["kind"] == "moved" else o["price"]


func _asks(x: float, y: float, w: float, line: String, what: String) -> float:
	UI.text(self, Vector2(x, y + 14), line, 13, UI.DIM)
	UI.text(self, Vector2(x + 120.0, y + 14), what, 15, INK, "label", 0, w - 120.0)
	UI.hair(self, Rect2(x, y + 21, w, 1), UI.FAINT)
	return y + 28.0


func _sign() -> void:
	var a: Dictionary = world.copy_sign(lot, {"id": id, "kind": kind, "mint": mint, "told": told, "asked": asked, "notch": notch, "rest": int(_offer().get("rest", 0)) if rest and kind == "true" else 0, "into": into if kind == "other" else -1})
	bad = a["word"] != ""
	said = a["word"]
	game.sound("click" if bad else "page", 0.6)
	_look()


## Whoever it is about, for whom there is no line.
func _her(r: Rect2) -> void:
	var who := _who()
	if who.is_empty():
		return
	var f := UI.snap(Rect2(r.position, GLASS))
	_behind_glass(f, "%s is not to be seen from here" % who["given"])
	var awake: bool = who["on"] and who["boot"] <= 0.0
	var y := f.end.y + 12.0
	var b := UI.snap(Rect2(r.position.x, y, r.size.x, 96))
	draw_rect(b, Color("001a22") if awake else LINE_DEAD)
	UI.hair(self, Rect2(b.position, Vector2(3, b.size.y)), UI.CYAN if awake else UI.FAINT)
	var words := "\"%s\"" % answer if answer != "" else ("Nobody has asked %s." % who["given"] if awake else "There is nobody in to ask.")
	para(b.position + Vector2(14, 12), words, b.size.x - 26.0, 15, UI.CYAN if answer != "" else UI.DIM, 4)
	button("ask", Rect2(r.position.x, b.end.y + 8.0, r.size.x, 34), "Ask %s" % who["given"], _ask, {"emblem": "talk", "size": 15, "off": not awake or asked, "tip": "There is no line for it on the form" if not asked else ""})


func _ask() -> void:
	answer = world.copy_ask(id)
	asked = answer != ""
	game.sound("tick", 0.4)


# ------------------------------------------------------------- while it is done, and after

func _watch_it(r: Rect2) -> void:
	var f := UI.snap(Rect2(r.position, GLASS))
	var name: String = under["second"] if other and under["opened"] else under["first"]
	_behind_glass(f, "%s is not to be seen from here" % name)
	var y := f.end.y + 10.0
	if under["opened"]:
		for i in 2:
			var one: bool = i == 1
			button("one%d" % i, Rect2(r.position.x + i * (GLASS.x * 0.5 + 3.0), y, GLASS.x * 0.5 - 3.0, 32), UI.fit(under["second"] if one else under["first"], 13, "label", GLASS.x * 0.5 - 16.0), func(): other = one; _look(), {"on": other == one, "size": 13})
		y += 42.0
	else:
		UI.lit(self, Vector2(r.position.x, y + 16), under["first"], 17, UI.GLOW, "head", 0, GLASS.x)
		y += 30.0
	for l: Array in under["form"]:
		UI.text(self, Vector2(r.position.x, y + 14), l[0], 13, UI.DIM)
		UI.text(self, Vector2(r.position.x + GLASS.x, y + 14), l[1], 13, SUB, "text", 2, GLASS.x - 130.0)
		UI.hair(self, Rect2(r.position.x, y + 20, GLASS.x, 1), UI.FAINT)
		y += 24.0
	var x := f.end.x + 18.0
	var w := r.end.x - x
	_pane(Rect2(x, r.position.y, w, 270))
	_wire(Rect2(x, r.position.y + 284.0, w, 76))
	var z := r.position.y + 382.0
	var line := String(under["words"]) + "."
	if under["way"] != "":
		line = "%s is on the way to it: %s." % [String(under["first"]).get_slice(" ", 0), under["way"]]
	elif under["waits"]:
		line = under["why"] if under["why"] != "" else "They are about to begin."
	elif under["over"]:
		line = "It is done, and there is nobody there who would look at you: only a voice, in a box." if under["copy"] == 0 else "They both look at you." if under["stays"] or not under["below"] else "It is done, and they are on their way up."
	z += para(Vector2(x, z), line, w, 18, INK, 2) + 8.0
	if under["hands"] != "" and not under["over"]:
		UI.text(self, Vector2(x, z + 12), "%s is at the lever." % under["hands"], 14, SUB, "text", 0, w)
	z += 26.0
	UI.bar(self, Rect2(x, z, w, 16), 1.0 if under["over"] else clampf(float(under["t"]) / float(under["long"]), 0.0, 1.0), "ice" if under["stopped"] else "amber")
	z += 34.0
	if not under["over"] and not under["waits"]:
		var stop: bool = not under["stopped"]
		button("lever", Rect2(x, z, 230, 44), "Stop it" if stop else "Let it go on", func(): world.copy_lever(int(under["no"]), stop); game.sound("lever", 0.7); _look(), {"emblem": "press", "tone": "red" if stop else "amber", "size": 17})
		para(Vector2(x + 246.0, z + 2.0), "Everything stands still for as long as it is up. %s does not." % under["first"] if not stop else "", w - 250.0, 14, SUB, 2)
		# (one has one's hands free for as long as it takes, and she can hear)
		var her: Dictionary = world.droid(int(under["of"]))
		if stop and not her.is_empty():
			var why: String = "There is nobody in to answer." if not her["on"] else String(her["near"])
			button("speak", Rect2(x + 240.0, z, 230, 44), "Say something to %s" % her["given"], func():
				var i := int(under["of"])
				game.shut(self)
				game.meet(i), {"emblem": "talk", "size": 15, "off": why != "", "tip": why if why != "" else "She has her head in a collar, and hears everything"})
		# (and there is a pad that opens, and a wire, and a table that goes round)
		for i in HAND.size():
			var h: Array = HAND[i]
			var not_so: String = under["no_" + h[0]]
			button("do_" + h[0], Rect2(x + i * (w / 3.0), z + 54.0, w / 3.0 - 8.0, 34), h[1], func(): _lay_a_hand(h[0]), {"size": 14, "off": not_so != "", "tip": not_so if not_so != "" else h[2]})
		if said != "":
			para(Vector2(x, z + 98.0), said, w, 15, UI.CYAN if not bad else UI.AMBER, 2)
	elif under["over"]:
		if under["stays"] or not under["below"]:
			para(Vector2(x, z), "Whichever of them you pick up first is the one you meant. They both know that." if under["copy"] != 0 else "It is in your bag.", w, 15, SUB, 2)
		# (there is a new form for whoever comes next)
		button("again", Rect2(x, z + 44.0, 230, 38), "Another form", func(): done[int(under["no"])] = true; game.sound("page", 0.6); _look(), {"emblem": "letter", "size": 15})


## One stands there, and has a hand free. What comes of it stands below, and is heard over there as well.
func _lay_a_hand(what: String) -> void:
	var a: Dictionary = world.copy_hand(int(under["no"]), what)
	bad = not a["done"]
	said = a["word"]
	game.sound("click" if bad else ("tick" if what == "wire" else "lever"), 0.5)
	_look()


## What is in the gate just now: whose face that is, how long ago it was, and what she would say of it.
func _pane(r: Rect2) -> void:
	r = UI.snap(r)
	draw_rect(r, Color("010604"))
	UI.frame(self, r, Color("0b4a35"), 2.0)
	var beads: Array = under["beads"]
	var k := -1
	for i in beads.size():
		if beads[i]["gone"]:
			k = i
	if k < 0 or under["waits"]:
		UI.text(self, r.get_center() + Vector2(0, 5), "There is nothing on it yet", 15, UI.DIM, "text", 1)
		return
	var b: Dictionary = beads[k]
	if not faces.has(k):
		faces[k] = world.copy_face(int(under["no"]), k)
	var at := Rect2(r.position + Vector2(24, 24), Vector2(208, 208))
	if faces[k]:
		texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		draw_texture_rect(faces[k], at, false, Color(0.45, 1.0, 0.72, 0.85))
	var y := at.position.y
	while y < r.end.y - 4.0:
		UI.hair(self, Rect2(r.position.x + 3, y, r.size.x - 6, 1.0), Color(0, 0, 0, 0.28))
		y += 3.0
	var x := at.end.x + 24.0
	UI.text(self, Vector2(x, at.position.y + 16), sentence(b["ago"]), 14, Color("2f8f68"))
	para(Vector2(x, at.position.y + 34), sentence(b["text"]) + ("" if String(b["text"]).ends_with(".") else "."), r.end.x - x - 20.0, 20, Color("7dffc0"), 5)
	if b["cut"]:
		UI.text(self, Vector2(x, at.end.y), "It has been cut out, and lies in a dish.", 14, COLD)
	elif b["lost"]:
		UI.text(self, Vector2(x, at.end.y), "The wire broke there. Neither of them has it any more.", 14, LACK)


## Eleven beads on it: those that are over there are lit.
func _wire(r: Rect2) -> void:
	var y := r.position.y + 26.0
	UI.hair(self, Rect2(r.position.x, y - 1.0, r.size.x, 2.0), Color("7a5a38"))
	var beads: Array = under["beads"]
	for i in beads.size():
		var b: Dictionary = beads[i]
		var c := Vector2(r.position.x + (i + 0.5) * r.size.x / beads.size(), y)
		var tone := WARM if b["feel"] > 0.2 else (COLD if b["feel"] < -0.2 else DULL)
		var px := 7.0 + 8.0 * float(b["vivid"])
		if b["cut"] and b["gone"]:
			# (it lies in the dish, and goes on glowing)
			c.y += 32.0
		if b["gone"] and not b["lost"]:
			draw_circle(c, px + 5.0, Color(tone, 0.18))
			draw_circle(c, px, tone)
			draw_circle(c - Vector2(px, px) * 0.3, px * 0.28, Color(1, 1, 1, 0.55))
		else:
			draw_circle(c, px, Color(tone, 0.25))
			draw_arc(c, px, 0.0, TAU, 20, LACK if b["lost"] else Color(tone, 0.6), 1.4, true)
		hot("bead%d" % i, Rect2(c - Vector2(16, 16), Vector2(32, 32)), Callable(), "%s: %s" % [sentence(b["ago"]), b["text"]] if b["gone"] else "")
