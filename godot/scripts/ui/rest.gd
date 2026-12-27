extends Screen
## Lying down. The world goes on without you.

const LEAST := 1.0
const MOST := 14.0

var hours := 8.0
var going := -1.0
var rent := false
var works := -1
var cell := false  # behind bars, and not in bed


func begin(o: Dictionary) -> void:
	rent = o.has("rent")
	stops = true
	var h: float = game.hud.me.get("hour", 22.0)
	hours = clampf(7.0 - h if h < 7.0 else 31.0 - h, 1.0, 12.0)
	if o.has("taken"):
		works = o["taken"]
		hours = 5.0
		going = 0.0
	if o.has("cell"):
		cell = true
		hours = o["cell"]
		going = 0.0


## Once one's eyes are shut, no key opens them again, and least of all a cell or a pen.
func key(_e: InputEventKey) -> bool:
	return going >= 0.0


func _process(dt: float) -> void:
	super(dt)
	if going >= 0.0:
		going += dt
		if going > 1.4 and going - dt <= 1.4:
			if works >= 0:
				var at: Vector3 = world.pen_of(works)
				world.player_at(at)
				world.tagged()
			if cell:
				world.player_at(world.settle(world.serve(hours)))
			else:
				world.sleep(hours)
		if going > 2.6:
			if cell:
				game.hud.toast("They let you out at %s. You owe nothing here." % game.hud.me.get("time", ""), "word", "leave")
			elif works < 0:
				game.hud.toast("You wake at %s." % game.hud.me.get("time", ""), "word", "tired")
			else:
				game.hud.toast("You wake on straw, with a number in your ear.", "harm", "wanted")
			close()


func paint() -> void:
	if going >= 0.0:
		var a := clampf(going / 1.2, 0.0, 1.0) * clampf((2.6 - going) / 0.8, 0.0, 1.0)
		draw_rect(Rect2(Vector2.ZERO, size), Color(0.0, 0.015, 0.02, a))
		return
	dim(0.55)
	var r := middle(660, 312)
	var q := sheet(r, "A bed" if rent else "Rest", "night", "lamp_ice")
	UI.prompt(self, Rect2(q.position, Vector2(q.size.x, 38)), "%sIt is %s. Sleep for how long?" % ["A bed for the night. " if rent else "", game.hud.me.get("time", "")], UI.GLOW, 17)
	var s := Rect2(q.position + Vector2(2, 108), Vector2(q.size.x - 118, 32))
	# (the handle slides from 9 in at one end to 9 in at the other, and so does the sky)
	_skies(Rect2(s.position + Vector2(9, -58), Vector2(s.size.x - 18, 34)))
	slider("h", s, hours, LEAST, MOST, func(v): hours = v, "%d hours" % int(hours) if hours >= 2.0 else "one hour", 1.0)
	var wake := fposmod(float(game.hud.me.get("hour", 22.0)) + hours, 24.0)
	var sun := _sun(wake)
	UI.emblem(self, q.position + Vector2(12, 168), "night" if sun < -0.05 else ("fair" if sun < 0.3 else "clear"), 21.0)
	UI.text(self, q.position + Vector2(30, 174), "You would get up at %02d:%02d, %s." % [int(wake), int(fposmod(wake, 1.0) * 60.0), "in the dark" if sun < -0.05 else ("in the half light" if sun < 0.3 else "in broad daylight")], 16, UI.TEXT)
	var w := q.size.x * 0.58
	button("go", Rect2(q.position + Vector2(0, 204), Vector2(w, 54)), "Close your eyes", func(): going = 0.0, {"emblem": "tired", "size": 18})
	button("no", Rect2(q.position + Vector2(w + 10, 204), Vector2(q.size.x - w - 10, 54)), "Get up", close, {"tone": "metal", "size": 18, "emblem": "figure"})


## How high the sun stands at that hour: 1 at noon, and under 0 at night. (`time.rs`)
func _sun(hour: float) -> float:
	var season: float = game.hud.me.get("season", 0.0)
	return cos((hour - 12.0) / 12.0 * PI) * 0.90 + cos((season - 1.0) * PI * 0.5) * 0.13 + 0.05


## The sky one would get up to after so many hours, over the handle that chooses them, and what
## the clock says then.
func _skies(r: Rect2) -> void:
	r = UI.snap(r)
	UI.inset(self, r)
	var now: float = game.hud.me.get("hour", 22.0)
	const N := 60
	var at := func(h: float) -> float: return r.position.x + r.size.x * (h - LEAST) / (MOST - LEAST)
	var tone := func(h: float) -> Color:
		var sun := _sun(now + h)
		var dusk := 1.0 - clampf(absf(sun - 0.04) / 0.26, 0.0, 1.0)
		return Color("0a1430").lerp(Color("5fa6cc"), smoothstep(-0.10, 0.40, sun)).lerp(Color("cf6f38"), dusk * 0.85)
	for i in N:
		var a := LEAST + (MOST - LEAST) * i / N
		var b := LEAST + (MOST - LEAST) * (i + 1.0) / N
		UI.ramp(self, Rect2(at.call(a), r.position.y, at.call(b) - at.call(a), r.size.y), tone.call(a), tone.call(b), true)
	for i in 46:
		# a few stars, where it is dark enough for them
		var h := LEAST + (MOST - LEAST) * fposmod(i * 0.75488, 1.0)
		var a := clampf(-_sun(now + h) * 1.6 - 0.1, 0.0, 0.8)
		if a > 0.0:
			draw_rect(Rect2(at.call(h), r.position.y + 3.0 + fposmod(i * 0.56984, 1.0) * (r.size.y - 14.0), 1.4, 1.4), Color(0.85, 0.95, 1.0, a))
	# the hours, every third of them written out
	for i in 15:
		var h := ceilf(now + LEAST) - now + i
		if h > MOST:
			break
		var o := int(roundf(now + h)) % 24
		UI.hair(self, Rect2(at.call(h) - 0.5, r.end.y - (7.0 if o % 3 == 0 else 4.0), 1.0, 7.0 if o % 3 == 0 else 4.0), Color(0.8, 1.0, 0.95, 0.75 if o % 3 == 0 else 0.4))
		if o % 3 == 0:
			UI.text(self, Vector2(at.call(h), r.end.y + 15.0), "%02d:00" % o, 11, UI.DIM, "label", 1)
	var x: float = at.call(hours)
	draw_rect(Rect2(x - 1.0, r.position.y - 3.0, 2.0, r.size.y + 6.0), UI.AMBER)
