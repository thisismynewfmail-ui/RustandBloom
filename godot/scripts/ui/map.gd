extends Screen
## The world on a sheet of vellum.

const CULTURE_TONES := [Color("e0a84e"), Color("d9534a"), Color("9fd0e8"), Color("ef6fb8"), Color("8a8f98"), Color("f0b8c8"), Color("b87a4a"), Color("5fb8a8"), Color("cfc7a4"), Color("7a2f36")]
const WORLD := 16384.0

var pic: Texture2D
var all := []
var zoom := 1.0
var mid := Vector2(0.5, 0.5)
var pick := {}
var story := {}


func begin(o: Dictionary) -> void:
	pic = world.map_picture(1024)
	all = world.places()
	for p in all:
		if p["name"] == o.get("pick", ""):
			_choose(p)
	var p: Vector3 = world.player_spot()
	mid = Vector2(p.x, p.z) / WORLD
	zoom = 3.2


func wheel(d: int) -> void:
	zoom = clampf(zoom * (0.85 if d > 0 else 1.18), 1.0, 14.0)


func paint() -> void:
	dim(0.4)
	var r := Rect2((size - Vector2(1240, 720)) * 0.5, Vector2(1240, 720))
	var q := sheet(r, "The known world", "map", UI.RUST)
	var v := Rect2(q.position, Vector2(q.size.y + 170, q.size.y))
	draw_style_box(UI.box(UI.INK, UI.BRASS, 3, 6), v.grow(5))
	hot("map", v, Callable())
	if _down == "map":
		mid -= (mouse - _down_at) / (v.size.y * zoom)
		_down_at = mouse
	var half := v.size / (v.size.y * zoom) * 0.5
	mid = mid.clamp(half.min(Vector2(0.5, 0.5)), (Vector2.ONE - half).max(Vector2(0.5, 0.5)))
	draw_texture_rect_region(pic, v, Rect2((mid - half) * pic.get_size(), half * 2.0 * pic.get_size()))
	var to := func(x: float, z: float) -> Vector2: return v.get_center() + (Vector2(x, z) / WORLD - mid) * v.size.y * zoom
	for p in all:
		var k: String = p["kind"]
		var big := {"Capital": 9.0, "Town": 6.5, "Village": 4.5, "Hamlet": 3.0, "Outpost": 3.0, "Works": 5.0, "Ruin": 3.5}.get(k, 3.0) as float
		if zoom < 2.2 and big < 4.0:
			continue
		var c: Vector2 = to.call(p["at"].x, p["at"].z)
		if not v.grow(-6).has_point(c):
			continue
		var col: Color = CULTURE_TONES[clampi(p["culture"], 0, 9)] if not p["gone"] else Color("6b6258")
		if k == "Works":
			UI.icon(self, c, "gear", 18, Color("c8543c"))
		elif p["gone"]:
			UI.icon(self, c, "skull", 14, col.lightened(0.4))
		else:
			draw_circle(c, big + 2, UI.INK, true, -1, true)
			draw_circle(c, big, col, true, -1, true)
		if big > 6.0 or zoom > 4.0 and big > 4.0 or zoom > 7.0:
			UI.text(self, c + Vector2(0, -big - 5), p["name"], 13 + int(big * 0.4), UI.PAPER, "title", 1)
		var id := "at%d" % p["id"]
		hot(id, Rect2(c - Vector2(9, 9), Vector2(18, 18)), _choose.bind(p), p["name"])
	for m in game.marks():
		var c: Vector2 = to.call(m["at"].x, m["at"].z)
		if v.has_point(c):
			UI.icon(self, c, m["icon"], 22, m.get("tone", Color.WHITE))
	var me: Vector3 = world.player_spot()
	var c: Vector2 = to.call(me.x, me.z)
	if v.has_point(c):
		var d := Vector2(-sin(game.player.yaw), -cos(game.player.yaw))
		var n := Vector2(-d.y, d.x)
		draw_colored_polygon([c + d * 15, c - d * 9 + n * 10, c - d * 9 - n * 10], UI.INK)
		draw_colored_polygon([c + d * 11, c - d * 6 + n * 6.5, c - d * 6 - n * 6.5], UI.BLOOM)
	# what is known of the place that was pointed at
	var s := Rect2(v.end.x + 20, q.position.y, q.end.x - v.end.x - 20, q.size.y)
	if pick.is_empty():
		para(s.position, "Drag to move, scroll to look closer. Press a place to hear of it.", s.size.x, 16, UI.PALE)
		return
	var y := s.position.y
	UI.text(self, s.position + Vector2(0, 24), pick["name"], 30, UI.PAPER, "title")
	y += 34
	var what := String(pick["kind"]).to_lower() if pick["purpose"] == "" else String(pick["purpose"])
	y += para(Vector2(s.position.x, y), "%s of %s, founded in the year %d. %s" % [what.capitalize(), pick["people_name"], pick["founded"], "Nobody has lived here for a long time." if pick["gone"] else "%d people." % pick["folk"]], s.size.x, 15) + 8
	var d := (Vector2(pick["at"].x, pick["at"].z) - Vector2(me.x, me.z)).length()
	y += para(Vector2(s.position.x, y), "%.1f km from where you stand." % (d / 1000.0), s.size.x, 15, UI.SUN) + 8
	for e in story.get("news", []):
		if y > s.end.y - 90:
			break
		y += para(Vector2(s.position.x, y), "Lately: %s." % e, s.size.x, 14, UI.BLOOM, 3) + 4
	for e in story.get("said", []):
		if y > s.end.y - 90:
			break
		y += para(Vector2(s.position.x, y), "They say: %s" % e, s.size.x, 14, UI.SUN, 4) + 4
	for e in story.get("folk", []):
		if y > s.end.y - 110:
			break
		y += para(Vector2(s.position.x, y), e, s.size.x, 14, UI.PAPER, 4) + 4
	for e in story.get("past", []):
		if y > s.end.y - 60:
			break
		y += para(Vector2(s.position.x, y), e, s.size.x, 14, UI.PALE, 4) + 4


func _choose(p: Dictionary) -> void:
	pick = p
	story = world.place_story(p["id"])
