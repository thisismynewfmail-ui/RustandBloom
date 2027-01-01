class_name CuckooBench
extends RefCounted
## The overseer's tool for those who came from somewhere else (F6): one of them set down, of any caste, with a man's face on or without; a nest near
## the town below, as full as one likes; what goes on in those there are. And for whoever has been chosen the button that has them fetched: something
## rises from the nearest nest, comes over here, and takes them up in a light. It keeps its own things and paints on the page it is given (`admin.gd`).

var page: Screen
var castes := PackedStringArray()
var caste := 0
var masked := false
var full := 0.3
var nests := []
var nest := 0
var _t := 0.0  # until the nests are asked for again
var _not := {}  # why somebody would not be fetched: by whom, and when that was asked


func begin(p: Screen) -> void:
	page = p
	castes = p.world.cuckoo_castes()
	_ask()


func _ask() -> void:
	nests = page.world.nests()
	nest = clampi(nest, 0, maxi(nests.size() - 1, 0))
	_t = page.age + 1.0


func set_down(at: Vector3) -> void:
	var id: int = page.world.cuckoo_here(castes[caste], masked, at)
	if id > 0:
		page._choose(id)
		page.game.sound("pop", 0.7)


func _found() -> void:
	var r: Dictionary = page.world.nest_comes(page.focus, full)
	if r.has("why"):
		page.game.hud.toast(r["why"], "warn", "cuckoo")
		return
	page.game.sound("rumble", 0.9)
	page.game.hud.toast("%s has come down, near %s." % [r["name"], r["near"]], "omen", "cuckoo")
	_ask()
	for i in nests.size():
		if nests[i]["id"] == r["id"]:
			nest = i


## The button on the page of whoever has been chosen.
func fetching(r: Rect2) -> void:
	var p := page
	var no: String = _why_not()
	p.button("fetch", r, "Have them fetched", _fetch, {"emblem": "craft", "size": 14, "off": no != "", "tone": "red", "tip": no if no != "" else "Something rises from the nearest nest, comes here, and takes them up in a light. If there is no nest anywhere near, one comes down first. It goes back no faster than one can run after it"})


func _why_not() -> String:
	if _not.get("id", -1) != page.chosen or page.age > _not.get("till", 0.0):
		_not = {"id": page.chosen, "till": page.age + 0.8, "why": page.world.nest_not(page.chosen)}
	return _not["why"]


func _fetch() -> void:
	var r: Dictionary = page.world.nest_fetch(page.chosen)
	page.game.hud.toast(r["text"], "omen" if r["ok"] else "warn", "craft")
	if r["ok"]:
		page.game.sound("omen", 0.8)
		page.follow = true
	_not = {}
	_ask()


## `q`: the glass of its window.
func paint(q: Rect2) -> void:
	var p := page
	if p.age > _t:
		_ask()
	var x := q.position.x
	var y := q.position.y
	var w := q.size.x
	y += UI.heading(p, q.position, "One of them", w)
	for i in castes.size():
		p.button("caste%d" % i, Rect2(x + (i % 3) * (w + 5.0) / 3.0, y + (i / 3) * 33.0, (w - 10.0) / 3.0, 29), UI.titled(castes[i]), func(): caste = i, {"on": caste == i, "size": 13, "tip": p.world.cuckoo_word(castes[i])})
	y += 104.0
	p.toggle("masked", Rect2(x, y, w, 30), "With a man's face on", masked, func(v): masked = v, "Of somebody who lives somewhere else, and knows nothing of it. He is a stranger here, and looks for work")
	y += 34.0
	UI.text(p, Vector2(x + 2, y + 14), "Press the ground, and there it stands.", 14, UI.DIM)
	y += 26.0
	y += UI.heading(p, Vector2(x, y), "A nest near here", w)
	p.slider("full", Rect2(x, y, w - 108, 30), full, 0.0, 0.8, func(v): full = v, "%d%% full" % roundi(full * 100.0))
	y += 36.0
	p.button("comes", Rect2(x, y, w, 34), "Let one come down out of sight of this town", _found, {"emblem": "craft", "size": 14, "tone": "amber", "tip": "On dry ground, just out of view of the nearest town. It is on everybody's map as soon as it is there"})
	y += 44.0
	y += UI.heading(p, Vector2(x, y), "Nests: %d" % nests.size(), w)
	var long := clampf(q.end.y - y - 186.0, 44.0, 176.0)
	p.rows("nests", Rect2(x, y, w, long), nests.size(), 44.0, func(i: int, b: Rect2):
		var n: Dictionary = nests[i]
		var k := "nest%d" % i
		UI.row(p, b, i, nest == i, p.warm(k) > 0.3)
		UI.icon(p, b.position + Vector2(20, 22), "at_nest", 26.0, Color("be66f6"))
		UI.text(p, b.position + Vector2(42, 19), n["name"], 15, UI.GLOW if nest == i else UI.TEXT, "label", 0, b.size.x - 120.0)
		UI.text(p, b.position + Vector2(42, 36), n["does"], 12, UI.DIM, "text", 0, b.size.x - 120.0)
		UI.text(p, Vector2(b.end.x - 10, b.position.y + 19), "%d of %d" % [n["held"], n["room"]], 13, UI.TEXT, "label", 2)
		UI.text(p, Vector2(b.end.x - 10, b.position.y + 36), "%.1f km" % (n["at"].distance_to(p.focus) / 1000.0), 12, UI.DIM, "mono", 2)
		p.hot(k, b, func(): nest = i, "%d of theirs. %d fetched, %d got away" % [n["brood"], n["fetched"], n["lost"]]))
	y += long + 8.0
	if nests.is_empty():
		UI.text(p, Vector2(x + 2, y + 10), "There is none in this world.", 15, UI.DIM)
		return
	var n: Dictionary = nests[nest]
	var half := (w - 6.0) * 0.5
	p.button("there", Rect2(x, y, half, 32), "Look there", func(): page.focus = n["at"]; page.follow = false, {"icon": "eye", "size": 14, "tip": "Go over there and look down on it"})
	p.button("goeson", Rect2(x + half + 6.0, y, half, 32), "An hour on", func(): p.world.nest_goes_on(n["id"], 2400.0); _ask(), {"emblem": "hourglass", "size": 14, "tip": "Everything in it goes on for an hour at once"})
	y += 37.0
	p.button("sorties", Rect2(x, y, w, 32), "Send somebody out", func(): p.game.hud.toast(p.world.nest_sends(n["id"]), "omen", "cuckoo"), {"emblem": "cuckoo", "size": 14, "tip": "Somebody puts a face on and goes to have a look, whatever the hour"})
	y += 38.0
	# (in creative mode they never do, whatever is said here)
	var made: bool = p.world.is_creative()
	p.toggle("lets", Rect2(x, y, w, 30), "They take no notice of me" + (": creative mode" if made else ""), not p.world.nest_minds_you(), func(v): p.world.nest_lets_you_be(v), "In creative mode you are not there for them at all" if made else "One can walk through all of it and look, and nobody comes. Whoever has hold of one lets go")
	y += 34.0
	UI.text(p, Vector2(x + 2, y + 12), n["knows"], 13, UI.DIM, "text", 0, w - 4.0)
