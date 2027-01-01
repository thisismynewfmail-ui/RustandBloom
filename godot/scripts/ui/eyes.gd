extends Screen
## Behind somebody else's eyes (F6, *Background / idle*): the world as they see it, wherever they go, for as long as one likes. One's own body
## stays where it stood, and nothing befalls it.
##
## Where those eyes are is said by `host_eyes` in every picture: behind the head that is drawn, as it is held just then. What there is to say of
## whoever has them is fetched a few times a second and painted on a glass before them (L). The key that let one in lets one out (F6).
##
## They may sleep, be switched off, be put in a bag, be out of anybody's sight on the road, or die. One stays with them through all of it: there
## is a word on it for each (`WORDS`), and the last of them has a page of its own.

## What is said while there is nothing to be seen: over what, and under it. (`%s` is whoever it is.)
const WORDS := {
	"shut": ["%s is asleep.", "The eyes are shut. What there is to be heard, they hear."],
	"dark": ["There is nobody in.", "%s has been switched off. When somebody puts a hand to the switch again, it will be later."],
	"bag": ["It is dark in here.", "%s is in somebody's bag, and hears what goes on outside of it."],
	"away": ["%s is on the way.", "Nobody is near enough to see them go. The country is being caught up with."],
}
const SIDE := 372.0  # how wide a column is,
const FOOT := 216.0  # how high the log,
const EDGE := 10.0  # and how far from the edge
const INTO := 0.85  # seconds on the way into somebody's head
const STEP := 0.07  # so far up and down a step rocks a head, metres, and no further is that held still
const NEEDS := Hud.NEEDS
const MOODS := {"joy": "fun", "sadness": "sad", "anger": "angry", "fear": "uneasy", "disgust": "sick", "surprise": "spark", "shame": "hidden", "pride": "medal", "love": "heart", "lonely": "lonely"}

var id := 0
var eyes := {}  # where they are in this picture, and what they are doing
var now := {}  # what changes from one moment to the next,
var them := {}  # and what does not
var lines := []  # everything that has been said by them, to them and round them, the oldest first
var thoughts := []  # and everything that went through their head
var glass := false  # is it all before one's eyes?
var tab := 0  # what is said, or what they thought

var _from := Transform3D.IDENTITY
var _look := Vector3.FORWARD  # which way one looks, and how the head is held: a moment behind the head that is drawn
var _up := Vector3.UP
var _at := Vector3.INF
var _lids := 1.0  # how far they are shut
var _shows := 0.0  # how far the glass has come up
var _now_t := 0.0
var _sheet_t := 0.0
var _said_t := 0.0
var _body_t := 0.0
var _moved_t := 0.0  # since anybody touched the mouse
var _sight := ""
var _sight_t := 0.0
var _home := {}  # one is on the way back, and this is where that is
var _home_t := 0.0
var _rows := [[], []]  # the two logs, cut into lines
var _wide := 0.0  # for how much room they were cut
var _mused := ""  # what went through their head last, and since when it hangs there
var _mused_t := 99.0
var _fresh_at := []  # when each of the last few lines was heard
var _begun := false  # has all been fetched that had been before one came?
var _muse_t := 0.0


func _init() -> void:
	super()
	frees = false
	bubbles = true


func begin(o: Dictionary) -> void:
	id = o.get("id", 0)
	var p: Player = game.player
	_from = o.get("from", p.cam.global_transform)
	p.leave_oneself()
	_read()


## However one leaves: one is oneself again.
func finish() -> void:
	game.troubles = {}
	if not is_instance_valid(world):
		return
	if _home.is_empty():
		_home = world.back_to_oneself()
	if is_instance_valid(game.player):
		game.player.be_oneself(_home)


## Where the lines of the log go: clear of the glass.
func log_at() -> Vector2:
	return Vector2(SIDE + EDGE + 14.0, 96.0) if glass else Vector2(8, 8)


func key(e: InputEventKey) -> bool:
	if not _home.is_empty():
		return true
	if e.is_action("admin"):
		_back()
		return true
	if e.is_action("mind"):
		glass = not glass
		frees = glass
		game.free_mouse(glass)
		game.sound("open" if glass else "close", 0.35)
		_sheet_t = 0.0
		_now_t = 0.0
		return true
	if e.is_action("menu"):
		# (one may leave it running all night, and still wants to be able to stop, or to leave)
		if _sight == "dead":
			_back()
		else:
			game.open("pause")
		return true
	if e.is_action("photo"):
		game._photo()
		return true
	if e.is_action("inspect"):
		game.open("person", {"id": id})
		return true
	if e.is_action("use") and _sight == "dead":
		_back()
		return true
	return false


## Back behind one's own eyes. There may be no ground there any more: that is waited for behind closed lids.
func _back() -> void:
	if not _home.is_empty():
		return
	_home = world.back_to_oneself()
	if _home.is_empty():
		_home = {"at": world.player_spot(), "yaw": game.player.yaw}
	_home_t = 0.0
	glass = false
	frees = false
	game.troubles = {}
	game.free_mouse(false)


func _gui_input(e: InputEvent) -> void:
	if e is InputEventMouseMotion:
		_moved_t = 0.0
	super(e)


# ------------------------------------------------------------- what there is to know

func _read() -> void:
	eyes = world.host_eyes()


## Fetched as often as it changes, and no oftener. (While the world is in the middle of a step it says nothing: then it is asked again at once.)
func _fetch(dt: float) -> void:
	_body_t -= dt
	if _body_t <= 0.0:
		var b: Dictionary = world.host_body()
		if not b.is_empty():
			game.troubles = b
			_body_t = 0.1
	_now_t -= dt
	if _now_t <= 0.0:
		var n: Dictionary = world.host_now()
		if not n.is_empty():
			now = n
			_now_t = 0.2 if glass else 0.6
	_sheet_t -= dt
	if _sheet_t <= 0.0:
		var s: Dictionary = world.host_sheet()
		if not s.is_empty():
			them = s
			_sheet_t = 0.5 if glass else 1.5
	_said_t -= dt
	if _said_t <= 0.0:
		_said_t = 0.22
		if them.is_empty():
			return
		var v: Array = world.host_lines(lines[-1]["n"] if not lines.is_empty() else 0, 400)
		for l: Dictionary in v:
			lines.append(l)
			_fresh_at.append(age if _begun else -99.0)
			_cut(0, l)
		v = world.host_thoughts(thoughts[-1]["n"] if not thoughts.is_empty() else 0, 200)
		for t: Dictionary in v:
			thoughts.append(t)
			_cut(1, t)
			if t["text"] != "":
				_mused = t["text"]
				_mused_t = 0.0 if _begun else 99.0
		_begun = true
		for a: Array in [lines, _fresh_at, thoughts]:
			while a.size() > 1500:
				a.pop_front()


## What was said, or thought, as lines of the log: how it is written, and where it begins.
func _cut(which: int, l: Dictionary) -> void:
	var wide := _wide
	if wide <= 0.0:
		return
	var at: Array = _ends.get("log%d" % which, [0, 0])
	var out: Array = _rows[which]
	var end: bool = at[0] >= at[1]
	var hour := String(l["at"]).get_slice(", ", String(l["at"]).get_slice_count(", ") - 1)
	if which == 0:
		var deed: bool = l["via"] == "deed"
		var own: bool = l["own"]
		var who: String = l["name"] if not own else them.get("given", l["name"])
		var to: String = "" if l["mine"] or l["to"] == 0 else " to %s" % l["to_name"]
		var tone: Color = UI.SILVER if deed else (UI.GLOW if own else (UI.CYAN if l["mine"] else UI.TEXT))
		var head := "%s%s" % [Screen.sentence(who), to]
		var x := UI.width(head, 13, "label") + 12.0
		var v := UI.flow(l["text"], 14, wide - 62.0 - x) if x < wide * 0.4 else UI.flow(l["text"], 14, wide - 74.0)
		var side: float = 56.0 + (x if x < wide * 0.4 else 12.0)
		if x >= wide * 0.4:
			out.append({"hour": hour, "head": head, "tone": tone, "text": "", "x": 0.0, "via": l["via"], "place": l["place"]})
		for i in v.size():
			out.append({"hour": hour if i == 0 and x < wide * 0.4 else "", "head": head if i == 0 and x < wide * 0.4 else "", "tone": tone, "text": v[i], "x": side, "via": l["via"] if i == 0 else "", "ink": Color("c9d6d2") if deed else (Color("d8fff2") if own else (Color("dcf6fa") if l["mine"] else Color("9adfc8"))), "place": l["place"]})
	else:
		var head := String(l["what"])
		out.append({"hour": hour, "head": Screen.sentence(MindCard.doing(head)), "tone": UI.GLOW, "text": l["about"], "x": 66.0 + UI.width(Screen.sentence(MindCard.doing(head)), 13, "label"), "via": "", "ink": UI.DIM, "secs": l["secs"]})
		if l["text"] != "":
			for s in UI.flow(l["text"], 14, wide - 76.0):
				out.append({"hour": "", "head": "", "text": s, "x": 56.0, "via": "", "ink": Color("d8fff2")})
		for d: Dictionary in l["did"]:
			out.append({"hour": "", "head": "", "text": UI.fit(d["call"], 12, "mono", wide - 84.0), "x": 56.0, "via": "", "ink": UI.CYAN, "mono": true})
			for s in UI.flow(String(d["came"]).replace("\n", " "), 13, wide - 96.0).slice(0, 3):
				out.append({"hour": "", "head": "", "text": s, "x": 70.0, "via": "", "ink": UI.DIM})
	while out.size() > 4000:
		out.pop_front()
	if end:
		# (whoever reads the end of it goes on reading the end of it)
		_rolls["log%d" % which] = 1 << 20


## Another page, or another width: cut anew.
func _recut(wide: float) -> void:
	if absf(wide - _wide) < 1.0:
		return
	_wide = wide
	_rows = [[], []]
	_ends.erase("log0")
	_ends.erase("log1")
	for l: Dictionary in lines:
		_cut(0, l)
	for t: Dictionary in thoughts:
		_cut(1, t)


# ------------------------------------------------------------- the eye itself

func _process(dt: float) -> void:
	super(dt)
	_moved_t += dt
	_mused_t += dt
	var cam: Camera3D = game.player.cam
	if not _home.is_empty():
		_go_home(cam, dt)
		return
	_read()
	if eyes.is_empty():
		# (whoever it was is not there to be looked out of any more: the world has thought better of it)
		_back()
		return
	_fetch(dt)
	var sight: String = eyes["sight"]
	if sight != _sight:
		_sight = sight
		_sight_t = 0.0
		if sight == "dead":
			glass = false
			frees = true
			game.free_mouse(true)
			game.sound("thud", 0.5)
	_sight_t += dt
	_see(cam, dt)
	_shows = move_toward(_shows, 1.0 if glass else 0.0, dt * 5.0)
	_muse_t -= dt
	# ---- the lids
	var shut := 0.0
	match sight:
		"shut", "dark", "bag": shut = 1.0
		"away": shut = 1.0 if game.wants > 60 or _sight_t < 0.6 else 0.25
		"dead": shut = clampf((_sight_t - 1.5) / 7.0, 0.0, 0.55)
	if age < INTO:
		shut = clampf((age - INTO + 0.16) / 0.12, 0.0, 1.0)
	_lids = move_toward(_lids, shut, dt * (9.0 if sight in ["open", "dark"] or age < INTO + 0.3 else 1.6))


## Where one looks from, and how one's head is held.
func _see(cam: Camera3D, dt: float) -> void:
	var at: Vector3 = eyes["eye"]
	var ahead: Vector3 = eyes["look"]
	var up := Vector3.UP
	if eyes.has("basis"):
		var b: Basis = eyes["basis"]
		ahead = -b.z
		# (as far as a head leans; and whoever lies looks up past their own brow, and not past the ceiling)
		var stands := clampf((b.y.dot(Vector3.UP) - 0.35) / 0.45, 0.0, 1.0)
		up = b.y.lerp(Vector3.UP, stands * (1.0 - 0.35 * float(Prefs.v["bob"]))).normalized()
	# the eyes go further than the head does, towards whatever they rest on
	if eyes.has("gaze"):
		var to: Vector3 = eyes["gaze"] - at
		if to.length() > 0.3:
			var turn := ahead.angle_to(to)
			if turn > 0.001 and turn < 1.15:
				ahead = ahead.slerp(to.normalized(), 0.62)
	var jump := _at == Vector3.INF or _at.distance_to(at) > 2.5
	var k := 1.0 if jump else 1.0 - exp(-dt * 10.0)
	_look = _look.slerp(ahead, k).normalized() if _look.dot(ahead) > -0.98 else ahead
	_up = _up.lerp(up, k).normalized()
	# (a step rocks the head: as much of that as one has said that one can bear. Whatever is more than a step, sitting down or being thrown, one goes along with the whole way)
	var still := at if jump else Vector3(at.x, clampf(lerpf(_at.y, at.y, 1.0 - exp(-dt * 7.0)), at.y - STEP, at.y + STEP), at.z)
	_at = still
	var seen := still.lerp(at, clampf(float(Prefs.v["bob"]), 0.0, 1.0))
	if absf(_look.dot(_up)) > 0.985:
		_up = cam.global_basis.y
	var there := Transform3D(Basis.looking_at(_look, _up), seen)
	if age < INTO:
		# down into their head, from wherever one was
		var t := clampf(age / INTO, 0.0, 1.0)
		there = _from.interpolate_with(there, t * t * (3.0 - 2.0 * t))
	cam.global_transform = there
	cam.cull_mask = 1
	cam.fov = lerpf(cam.fov, Prefs.v["fov"], 1.0 - exp(-dt * 6.0))
	world.face(-cam.global_basis.z)


## Behind closed lids, until there is ground under one's own feet.
func _go_home(cam: Camera3D, dt: float) -> void:
	_home_t += dt
	_shows = move_toward(_shows, 0.0, dt * 8.0)
	_lids = move_toward(_lids, 1.0, dt * 9.0)
	if _lids < 1.0:
		return
	var p: Player = game.player
	cam.global_transform = Transform3D(Basis(Vector3.UP, _home["yaw"]), _home["at"] + Vector3(0, 1.6, 0))
	if _home_t > 0.3 and world.player_ready() or _home_t > 60.0:
		p.yaw = _home["yaw"]
		p.pitch = 0.0
		close()


# ------------------------------------------------------------- the page

func paint() -> void:
	var a := _shows * _shows * (3.0 - 2.0 * _shows)
	var sight := _sight
	if them.get("made", false) and sight != "dead":
		# (whoever was made sees in lines)
		UI.scan(self, Rect2(Vector2.ZERO, size), 0.55)
	_shut_lids()
	if not _home.is_empty():
		if _home_t > 0.8:
			_between("Back behind your own eyes.", "The ground is not there yet.")
		return
	if sight == "dead":
		_the_end()
		return
	if sight in WORDS and _sight_t > 0.5 and _lids > 0.2:
		_nothing_to_see(1.0 - a * 0.65)
	if a > 0.01:
		if _lids < 0.5 and eyes.get("near", false):
			_the_way(a)
			_before_them(a)
		draw_set_transform(Vector2((a - 1.0) * 60.0, 0.0))
		_who_they_are(a)
		draw_set_transform(Vector2((1.0 - a) * 60.0, 0.0))
		_what_they_think(a)
		draw_set_transform(Vector2(0.0, (1.0 - a) * 40.0))
		_the_log(a)
		draw_set_transform(Vector2.ZERO)
		_over_it_all(a)
	if a < 0.99:
		_subtitles(1.0 - a)
		_plate(1.0 - a)


## Two lids, darkest at the edge.
func _shut_lids() -> void:
	if _lids <= 0.0:
		return
	var h := size.y * 0.5 * _lids
	var soft := 90.0 * (1.0 - _lids) + 2.0
	var dark := Color(0.012, 0.006, 0.008)
	draw_rect(Rect2(0, 0, size.x, h), dark)
	draw_rect(Rect2(0, size.y - h, size.x, h), dark)
	UI.ramp(self, Rect2(0, h, size.x, soft), dark, Color(dark, 0.0))
	UI.ramp(self, Rect2(0, size.y - h - soft, size.x, soft), Color(dark, 0.0), dark)


func _between(s: String, under: String, a := 1.0) -> void:
	var m := size * 0.5
	UI.lit(self, Vector2(m.x, m.y - 6.0), s, 26, Color(UI.GLOW, a), "head", 1, size.x - 80.0)
	UI.text(self, Vector2(m.x, m.y + 24.0), under, 16, Color(UI.DIM, a), "text", 1, size.x - 80.0)


func _nothing_to_see(a: float) -> void:
	var w: Array = WORDS[_sight]
	var n: String = them.get("given", "Somebody")
	var t := clampf((_sight_t - 0.5) * 1.2, 0.0, 1.0) * a
	var under: String = w[1]
	if _sight == "away" and now.has("status"):
		under = "%s. %s" % [Screen.sentence(now["status"]).trim_suffix("."), under]
	_between(w[0] % n if "%s" in String(w[0]) else w[0], under % n if "%s" in under else under, t)
	if _sight == "shut" and now.has("time"):
		UI.text(self, Vector2(size.x * 0.5, size.y * 0.5 - 44.0), now["time"], 15, Color(UI.DIM, t), "label", 1)
		# what comes to them in the night
		for i in range(thoughts.size() - 1, maxi(thoughts.size() - 6, -1), -1):
			if thoughts[i]["what"] == "dreams" and thoughts[i]["text"] != "":
				var v := MindCard.flow(thoughts[i]["text"], 24, 720.0, "hand")
				for j in mini(v.size(), 5):
					UI.text(self, Vector2(size.x * 0.5, size.y * 0.5 + 76.0 + j * 28.0), v[j], 24, Color(Color("b8d8ff"), t * 0.8), "hand", 1)
				break
	elif _sight == "dark" and fposmod(age, 1.1) < 0.6:
		draw_rect(Rect2(size.x * 0.5 - 6.0, size.y * 0.5 + 48.0, 12.0, 3.0), Color(UI.GLOW, t * 0.8))


# ------------------------------------------------------------- without the glass

## What was said within the last few seconds, as one reads it under a film.
func _subtitles(a: float) -> void:
	if not Prefs.v["subtitles"]:
		return
	var y := size.y - 74.0
	var n := 0
	for i in range(lines.size() - 1, maxi(lines.size() - 5, -1), -1):
		var l: Dictionary = lines[i]
		var t: float = age - _fresh_at[i]
		var long := 3.0 + String(l["text"]).length() * 0.055
		if t > long + 0.8 or l["via"] == "deed" or n >= 3:
			continue
		n += 1
		var b := a * clampf(t * 6.0, 0.0, 1.0) * clampf((long + 0.8 - t) * 1.6, 0.0, 1.0)
		var who: String = Screen.sentence(l["name"]) + ":"
		var v := MindCard.flow(l["text"], 19, 860.0)
		var tone: Color = UI.GLOW if l["own"] else (UI.CYAN if l["mine"] else Color("9adfc8"))
		y -= v.size() * 25.0
		for j in v.size():
			UI.over(self, Vector2(size.x * 0.5, y + (j + 1) * 25.0), v[j], 19, Color(1, 1, 1, b), "text", 1)
		UI.over(self, Vector2(size.x * 0.5, y), who, 14, Color(tone, b), "label", 1)
		y -= 26.0


## Whose eyes these are, and which keys there are: said at first, and whenever anybody touches the mouse.
func _plate(a: float) -> void:
	var t := a * clampf((age - INTO) * 2.0, 0.0, 1.0)
	var clear := t * maxf(clampf((11.0 - age) * 0.6, 0.0, 1.0), clampf((4.0 - _moved_t) * 0.8, 0.0, 1.0))
	var name_: String = them.get("name", "")
	if name_ == "":
		return
	var on: bool = them.get("on", false)
	var asks: String = them.get("asks", "")
	var x := 16.0
	var y := size.y - 34.0
	var low := t * 0.42 + clear * 0.58
	_lamp(Vector2(x + 7.0, y - 5.0), on, asks != "", low)
	UI.over(self, Vector2(x + 24.0, y), name_, 17, Color(UI.GLOW, low), "label")
	if clear > 0.0:
		UI.over(self, Vector2(x + 24.0, y + 19.0), "True LLM Mode%s" % ("" if on else " is off: they live by their own wits"), 13, Color(UI.TEXT, clear))
		var s := size.x - 16.0
		for k: Array in [[Prefs.hint("menu"), "menu"], [Prefs.hint("admin"), "back to yourself"], [Prefs.hint("mind"), "what goes on in there"]]:
			UI.over(self, Vector2(s, y), k[1], 15, Color(UI.TEXT, clear), "text", 2)
			s -= UI.width(k[1], 15) + 8.0
			var w := maxf(UI.width(k[0], 14, "label") + 14.0, 26.0)
			var q := Rect2(s - w, y - 17.0, w, 22.0)
			UI.ramp(self, q, Color(Color("62f4ca"), clear), Color(Color("16a37c"), clear))
			UI.text(self, Vector2(q.get_center().x, y - 1.0), k[0], 14, Color(Color("063a2d"), clear), "label", 1)
			s = q.position.x - 18.0


## A light that says whether a model is their mind; it beats while they think.
func _lamp(p: Vector2, on: bool, busy: bool, a := 1.0) -> void:
	var b := 0.55 + 0.45 * sin(age * 7.0) if busy else 1.0
	draw_circle(p, 6.5, Color(0, 0, 0, 0.6 * a))
	draw_circle(p, 5.0, Color(UI.GLOW.darkened(0.2) if on else Color("23413a"), a * (0.35 + 0.65 * b if on else 1.0)))
	if on:
		draw_circle(p, 10.0, Color(UI.GLOW, 0.16 * b * a))


# ------------------------------------------------------------- the glass: a piece of it

## Smoked glass with a name along the top. Returns what is inside.
func _pane(r: Rect2, title: String, sign_name: String, a: float, id_ := "") -> Rect2:
	r = UI.snap(r)
	if id_ != "":
		hot(id_, r, Callable())
	UI.ramp(self, r, Color(0.0, 0.085, 0.068, 0.80 * a), Color(0.0, 0.040, 0.034, 0.84 * a))
	UI.scan(self, r, 0.45 * a)
	UI.frame(self, r, Color(UI.EDGE, 0.55 * a))
	UI.hair(self, Rect2(r.position, Vector2(r.size.x, 1.5)), Color(UI.GLOW, 0.55 * a))
	UI.brackets(self, r, Color(UI.GLOW, 0.8 * a), 9.0, 2.0)
	if title != "":
		UI.emblem(self, r.position + Vector2(17, 15), sign_name, 17.0, a)
		UI.text(self, r.position + Vector2(32, 20), title.to_upper(), 13, Color(UI.GLOW, a), "label")
	return Rect2(r.position + Vector2(10, 28 if title != "" else 8), r.size - Vector2(20, 34 if title != "" else 16))


func _ink(c: Color, a: float) -> Color:
	return Color(c, c.a * a)


# ------------------------------------------------------------- at the left: who they are, how they are, what they have

func _who_they_are(a: float) -> void:
	if them.is_empty() or now.is_empty():
		return
	var made: bool = them["made"]
	var x := EDGE
	var y := EDGE
	# ---- who
	var q := _pane(Rect2(x, y, SIDE, 128), "", "", a, "g_who")
	UI.lit(self, q.position + Vector2(0, 19), them["name"], 21, _ink(UI.GLOW, a), "label", 0, q.size.x - 118.0)
	UI.text(self, q.position + Vector2(0, 38), Screen.sentence(them["what"]), 13, _ink(UI.TEXT, a), "text", 0, q.size.x - 118.0)
	var on: bool = them["on"]
	var k := Rect2(q.end.x - 112.0, q.position.y, 112.0, 34.0)
	var hover := warm("llm") > 0.4
	draw_rect(k.grow(1.0), Color(0, 0, 0, 0.7 * a))
	UI.ramp(self, k, _ink(Color("16c795") if on else (Color("006850") if hover else Color("00382b")), a), _ink(Color("0a7d5e") if on else Color("00271e"), a))
	UI.frame(self, k, _ink(Color("9ff5dc") if on else UI.EDGE, a))
	_lamp(k.position + Vector2(13, 17), on, them["asks"] != "", a)
	UI.text(self, k.position + Vector2(25, 15), "TRUE LLM", 11, _ink(Color("052e24") if on else UI.GLOW, a), "label")
	UI.text(self, k.position + Vector2(25, 28), "on" if on else "off", 11, _ink(Color("052e24") if on else UI.TEXT, a), "label")
	if them["not"] == "" or on:
		hot("llm", k, _switch_mind, "True LLM Mode for %s: %s" % [them["given"], "a model is their mind. Press to give them back their own wits; what they remember is kept" if on else "press, and a model is their mind from now on"])
	MindCard.para(self, q.position + Vector2(0, 44), Screen.sentence(now["status"]) + ".", q.size.x, 13, _ink(Color("b4f6e6"), a), 3)
	UI.emblem(self, Vector2(q.position.x + 7, q.end.y - 6), "coin", 14.0, a)
	UI.text(self, Vector2(q.position.x + 18, q.end.y - 1), "%.0f" % now["coins"], 13, _ink(UI.COIN, a), "label")
	UI.text(self, Vector2(q.end.x, q.end.y - 1), them["post"] if them["post"] != "" else now.get("stance", ""), 12, _ink(UI.DIM, a), "text", 2, q.size.x - 90.0)
	y += 134.0
	# ---- the body: what it wants, and what is wrong with it
	var high := 232.0 if made else 202.0
	q = _pane(Rect2(x, y, SIDE, high), "The body" if not made else "The works of it", "anatomy" if not made else "droid", a, "g_body")
	if made:
		_made_of(q, a)
	else:
		_flesh(q, a)
	y += high + 6.0
	# ---- what they feel
	q = _pane(Rect2(x, y, SIDE, 128), "Feelings", "heartbreak", a, "g_moods")
	var moods: Array = now["moods"]
	var half := (q.size.x - 12.0) * 0.5
	for i in moods.size():
		var p := q.position + Vector2((i % 2) * (half + 12.0), (i / 2) * (96.0 / ceilf(moods.size() * 0.5)))
		var v: float = moods[i]["v"]
		UI.text(self, p + Vector2(0, 11), UI.titled(moods[i]["name"]), 12, _ink(UI.TEXT if v > 0.15 else UI.DIM, a), "text", 0, 62.0)
		_thread(Rect2(p + Vector2(66, 4), Vector2(half - 66.0, 5)), v, UI.RED if moods[i]["name"] in ["anger", "fear", "disgust", "shame", "sadness"] else UI.GLOW, a)
	y += 134.0
	# ---- what they have on, in their hands, and about them
	_belongings(Rect2(x, y, SIDE, size.y - y - EDGE), a)


func _thread(r: Rect2, v: float, tone: Color, a: float) -> void:
	r = UI.snap(r)
	draw_rect(r, Color(0, 0, 0, 0.55 * a))
	draw_rect(Rect2(r.position, Vector2(r.size.x * clampf(v, 0.0, 1.0), r.size.y)), Color(tone, 0.85 * a))
	UI.hair(self, Rect2(r.position.x, r.position.y, r.size.x * clampf(v, 0.0, 1.0), 1.0), Color(1, 1, 1, 0.35 * a))


func _flesh(q: Rect2, a: float) -> void:
	var y := q.position.y
	var third := (q.size.x - 16.0) / 3.0
	var g := [["HEALTH", now["health"], UI.GLOW], ["BLOOD", clampf((now["blood"] - 0.35) / 0.65, 0.0, 1.0), Color("e80f44")], ["BREATH", now["wind"], Color("f29a2a")]]
	for i in 3:
		var p := Vector2(q.position.x + i * (third + 8.0), y)
		UI.text(self, p + Vector2(0, 10), g[i][0], 11, _ink(UI.DIM, a), "label")
		UI.text(self, p + Vector2(third, 10), "%d%%" % roundi(float(g[i][1]) * 100.0), 11, _ink(UI.TEXT, a), "label", 2)
		_thread(Rect2(p + Vector2(0, 14), Vector2(third, 6)), g[i][1], g[i][2], a)
	y += 28.0
	var needs: PackedFloat32Array = now["needs"]
	var half := (q.size.x - 12.0) * 0.5
	for i in needs.size():
		var p := Vector2(q.position.x + (i % 2) * (half + 12.0), y + (i / 2) * 20.0)
		var v := needs[i]
		UI.emblem(self, p + Vector2(8, 9), NEEDS[i][1], 16.0, a * (1.0 if v < 0.5 else 0.75))
		UI.text(self, p + Vector2(21, 13), UI.titled(NEEDS[i][0]), 12, _ink(UI.TEXT if v > 0.3 else UI.AMBER, a), "text", 0, 58.0)
		_thread(Rect2(p + Vector2(80, 6), Vector2(half - 80.0, 6)), v, UI.mood(v), a)
	y += ceili(needs.size() * 0.5) * 20.0 + 5.0
	var ails := PackedStringArray()
	for k: Array in [["pain", "in pain", 0.12], ["drunk", "drunk", 0.2], ["ill", "ill", 0.1], ["shock", "shaken", 0.25], ["nausea", "sick to the stomach", 0.25]]:
		if float(now.get(k[0], 0.0)) > k[2]:
			ails.append(k[1])
	if float(now["heat"]) < 35.4:
		ails.append("cold through")
	elif float(now["heat"]) > 38.6:
		ails.append("in a fever")
	for h in now["hurts"]:
		ails.append(h)
	var s := "Nothing ails them." if ails.is_empty() else Screen.sentence(", ".join(ails)) + "."
	MindCard.para(self, Vector2(q.position.x, y), s, q.size.x, 12, _ink(UI.DIM if ails.is_empty() else Color("ff9aae"), a), int((q.end.y - y) / 16.0))


func _made_of(q: Rect2, a: float) -> void:
	var y := q.position.y
	var c: float = them["charge"]
	UI.text(self, Vector2(q.position.x, y + 10), "CELL", 11, _ink(UI.DIM, a), "label")
	UI.text(self, Vector2(q.end.x, y + 10), "%d%%, good for %s" % [roundi(c * 100.0), "%.0f hours" % them["lasts"] if them["lasts"] < 60.0 else "%.0f days" % (them["lasts"] / 24.0)], 11, _ink(UI.TEXT, a), "label", 2)
	_thread(Rect2(q.position.x, y + 14, q.size.x, 7), c, UI.mood(c), a)
	y += 28.0
	UI.text(self, Vector2(q.position.x, y + 10), "WHOLE", 11, _ink(UI.DIM, a), "label")
	_thread(Rect2(q.position.x + 62, y + 4, q.size.x * 0.5 - 70.0, 6), now["health"], UI.mood(now["health"]), a)
	UI.text(self, Vector2(q.position.x + q.size.x * 0.5 + 6.0, y + 10), "DREAD", 11, _ink(UI.DIM, a), "label")
	_thread(Rect2(q.position.x + q.size.x * 0.5 + 56.0, y + 4, q.size.x * 0.5 - 56.0, 6), them["dread"], UI.RED, a)
	y += 20.0
	for p: Dictionary in them["parts"]:
		if y > q.end.y - 44.0:
			break
		var g := clampi(5 - int(p["g"]), 0, 4)
		draw_rect(Rect2(q.position.x, y + 5, 7, 7), _ink(UI.GRADES[g], a))
		UI.text(self, Vector2(q.position.x + 14, y + 12), String(p["seat"]).replace("_", " "), 12, _ink(UI.TEXT, a), "text", 0, 72.0)
		UI.text(self, Vector2(q.position.x + 92, y + 12), p["name"], 12, _ink(Color("b4f6e6"), a), "text", 0, q.size.x - 176.0)
		UI.text(self, Vector2(q.end.x, y + 12), p["grade"], 11, _ink(UI.GRADES[g], a), "text", 2, 82.0)
		y += 17.0
	for l in them["lacks"]:
		if y > q.end.y - 28.0:
			break
		UI.text(self, Vector2(q.position.x + 14, y + 12), "no %s" % l.replace("_", " "), 12, _ink(UI.RED, a))
		y += 17.0
	var needs: PackedFloat32Array = now["needs"]
	var v := PackedStringArray()
	for i in [5, 6, 8, 9]:
		if needs[i] < 0.35:
			v.append({5: "lonely", 6: "bored", 8: "uneasy", 9: "aimless"}[i])
	UI.text(self, Vector2(q.position.x, q.end.y - 1.0), "Papers: %s.%s" % [them["owner"], " Feels %s." % ", ".join(v) if v.size() > 0 else ""], 12, _ink(UI.DIM, a), "text", 0, q.size.x)


## Slots, side by side. Returns how far down they reach.
func _slots(id_: String, at: Vector2, v: Array, cols: int, px: float, most: int, a: float) -> float:
	var n := 0
	for s in v:
		if n >= most:
			break
		var r := Rect2(at + Vector2((n % cols) * (px + UI.GAP), (n / cols) * (px + UI.GAP)), Vector2(px, px))
		var k := "%s%d" % [id_, n]
		draw_rect(r, Color(0, 0, 0, 0.55 * a))
		UI.frame(self, r, Color(UI.EDGE, (0.9 if warm(k) > 0.3 else 0.35) * a))
		if s != null:
			UI.stack(self, r, s, world, a < 0.6)
			hot(k, r, Callable())
			if warm(k) > 0.3:
				_card = [s, ""]
		n += 1
	return at.y + ceili(n / float(cols)) * (px + UI.GAP)


func _belongings(r: Rect2, a: float) -> void:
	var q := _pane(r, "On them and about them", "knapsack", a, "g_bag")
	const PX := 33.0
	var cols := int((q.size.x + UI.GAP) / (PX + UI.GAP))
	var y := q.position.y
	var hold: Array = now.get("hold", [])
	UI.text(self, Vector2(q.position.x, y + 9), "WORN", 11, _ink(UI.DIM, a), "label")
	UI.text(self, Vector2(q.end.x, y + 9), "IN HAND", 11, _ink(UI.DIM, a), "label", 2)
	y += 13.0
	_slots("hh", Vector2(q.end.x - 2.0 * PX - UI.GAP, y), hold if hold.size() == 2 else [null, null], 2, PX, 2, a)
	y = maxf(_slots("ww", Vector2(q.position.x, y), them["wear"], cols - 3, PX, (cols - 3) * 2, a), y + PX) + 5.0
	if y > q.end.y - 48.0:
		return
	var bag: Array = them["bag"]
	UI.text(self, Vector2(q.position.x, y + 9), "CARRIED, %d OF %d" % [bag.size(), them["room"]] if bag.size() > 0 else "CARRIES NOTHING", 11, _ink(UI.DIM, a), "label")
	y += 13.0
	var rows_ := int((q.end.y - y + UI.GAP) / (PX + UI.GAP))
	y = _slots("bb", Vector2(q.position.x, y), bag, cols, PX, cols * rows_, a) + 5.0
	# (and where there is room left: whom they have)
	if y > q.end.y - 34.0:
		return
	UI.text(self, Vector2(q.position.x, y + 9), "WHOM THEY HAVE", 11, _ink(UI.DIM, a), "label")
	y += 14.0
	for t: Dictionary in them["ties"]:
		if y > q.end.y - 14.0:
			break
		var like: float = t["like"]
		var tone := UI.ROSE if t["love"] > 0.35 or like > 0.45 else (UI.RED if like < -0.25 else UI.TEXT)
		UI.text(self, Vector2(q.position.x, y + 11), t["name"], 12, _ink(tone if t["alive"] else UI.DIM, a), "text", 0, 150.0)
		UI.text(self, Vector2(q.position.x + 158.0, y + 11), ("dead" if not t["alive"] else t["kin"]), 11, _ink(UI.DIM, a), "text", 0, 70.0)
		_thread(Rect2(q.end.x - 110.0, y + 5, 110.0, 4), absf(like), tone, a)
		y += 16.0
	y += 5.0
	if y > q.end.y - 46.0:
		return
	UI.text(self, Vector2(q.position.x, y + 9), "GOOD AT", 11, _ink(UI.DIM, a), "label")
	y += 14.0
	for t: Dictionary in them["skills"]:
		if y > q.end.y - 14.0 or t["v"] < 0.08:
			break
		UI.text(self, Vector2(q.position.x, y + 11), t["name"], 12, _ink(UI.TEXT, a), "text", 0, 150.0)
		_thread(Rect2(q.end.x - 110.0, y + 5, 110.0, 4), t["v"], UI.ICE, a)
		y += 16.0


func _switch_mind() -> void:
	var r: Dictionary = world.true_llm(id, not them["on"])
	game.hud.toast(r["text"], "word" if r["ok"] else "warn", "cog")
	game.sound("tick", 0.6)
	_sheet_t = 0.0


# ------------------------------------------------------------- at the right: what goes on in there

func _what_they_think(a: float) -> void:
	if them.is_empty() or now.is_empty():
		return
	var x := size.x - SIDE - EDGE
	var y := EDGE
	# ---- what is being thought, and what came of the last of it
	var high := 292.0
	var q := _pane(Rect2(x, y, SIDE, high), "Mind", "cog", a, "g_mind")
	var on: bool = them["on"]
	var asks: String = them["asks"]
	var s := MindCard.state(them, now["status"])
	_lamp(Vector2(x + 46.0 + UI.width("MIND", 13, "label"), y + 15.0), on, asks != "", a)
	UI.text(self, Vector2(x + SIDE - 10.0, y + 20.0), "%d asked, %d k tokens" % [them.get("asked", 0), int(them.get("tokens", 0)) / 1000] if on else "", 11, _ink(UI.DIM, a), "text", 2)
	var p := q.position
	UI.text(self, p + Vector2(0, 13), s, 14, _ink(UI.CYAN if asks != "" else UI.TEXT, a), "bold", 0, q.size.x)
	if asks != "" and on:
		# (a light that runs to and fro for as long as the answer takes)
		var w := q.size.x * 0.22
		var at := (0.5 - 0.5 * cos(age * 2.4)) * (q.size.x - w)
		draw_rect(Rect2(p.x, p.y + 18.0, q.size.x, 2.0), Color(0, 0, 0, 0.5 * a))
		UI.ramp(self, Rect2(p.x + at, p.y + 18.0, w, 2.0), Color(UI.CYAN, 0.2 * a), Color(UI.CYAN, a), true)
	p.y += 24.0
	var why: String = them.get("why", "")
	if why != "":
		p.y += MindCard.para(self, p, "On their mind: " + why, q.size.x, 12, _ink(UI.AMBER.lerp(UI.TEXT, 0.4), a), 2) + 4.0
	var last: Dictionary = thoughts[-1] if not thoughts.is_empty() else {}
	var words := ""
	for i in range(thoughts.size() - 1, maxi(thoughts.size() - 8, -1), -1):
		if thoughts[i]["text"] != "":
			words = thoughts[i]["text"]
			break
	if words == "":
		if _muse_t <= 0.0:
			_mused = world.host_muses()
			_muse_t = 1.0
		words = _mused
	if words != "":
		p.y += MindCard.para(self, p, words, q.size.x, 21, _ink(Color("e8fff8"), a), 4, "hand", 1.12) + 6.0
	if not last.is_empty():
		for d: Dictionary in last["did"].slice(0, 3):
			if p.y > q.end.y - 34.0:
				break
			UI.text(self, p + Vector2(0, 11), d["call"], 12, _ink(UI.CYAN, a), "mono", 0, q.size.x)
			p.y += 15.0
			p.y += MindCard.para(self, p + Vector2(10, 0), String(d["came"]).replace("\n", " "), q.size.x - 10.0, 12, _ink(UI.DIM, a), 2) + 3.0
	var back: PackedStringArray = them.get("recalled", PackedStringArray())
	if back.size() > 0 and p.y < q.end.y - 34.0:
		UI.text(self, p + Vector2(0, 11), "CAME BACK TO THEM", 11, _ink(UI.DIM, a), "label")
		p.y += 15.0
		for b in back:
			if p.y > q.end.y - 14.0:
				break
			UI.text(self, p + Vector2(0, 11), b, 12, _ink(Color("86bfae"), a), "text", 0, q.size.x)
			p.y += 15.0
	elif not on and p.y < q.end.y - 34.0 and them.get("story", "") != "":
		MindCard.para(self, p, them["story"], q.size.x, 12, _ink(UI.DIM, a), int((q.end.y - p.y) / 16.5))
	y += high + 6.0
	# ---- what they are after
	var foot := 122.0
	high = size.y - y - foot - EDGE - 6.0
	q = _pane(Rect2(x, y, SIDE, high), "What they are after", "purpose", a, "g_aims")
	if them.get("kept", false) or on:
		if a > 0.5:
			MindCard.aims(self, q, them["aims"], them["words"], age)
	else:
		var v: PackedStringArray = now.get("steps", PackedStringArray())
		var e: Dictionary = now.get("errand", {})
		if not e.is_empty():
			UI.text(self, q.position + Vector2(0, 13), "%s: %s" % [Screen.sentence(e["goal"]), e["why"]], 14, _ink(UI.TEXT, a), "bold", 0, q.size.x)
		for i in v.size():
			UI.text(self, q.position + Vector2(10, 34 + i * 17), v[i], 13, _ink(UI.DIM if i > 0 else UI.TEXT, a), "text", 0, q.size.x - 10.0)
	y += high + 6.0
	# ---- and what pulls at them, before anybody has thought about it
	q = _pane(Rect2(x, y, SIDE, foot), "What pulls at them", "gaff", a, "g_pull")
	var pulls: Array = now.get("pulls", [])
	var most := 0.001
	for v: Dictionary in pulls:
		most = maxf(most, v["v"])
	for i in pulls.size():
		var at := q.position + Vector2(0, i * 17.0)
		var v: float = clampf(pulls[i]["v"] / most, 0.0, 1.0)
		UI.text(self, at + Vector2(0, 11), pulls[i]["goal"], 12, _ink(UI.GLOW if i == 0 else UI.TEXT, a), "text", 0, 108.0)
		_thread(Rect2(at + Vector2(114, 5), Vector2(74, 5)), v, UI.GLOW, a)
		UI.text(self, at + Vector2(196, 11), pulls[i]["why"], 11, _ink(UI.DIM, a), "text", 0, q.size.x - 196.0)


# ------------------------------------------------------------- at the foot: every word of it

func _the_log(a: float) -> void:
	var x := SIDE + EDGE * 2.0
	var r := Rect2(x, size.y - FOOT - EDGE, size.x - x * 2.0, FOOT)
	if r.size.x < 260.0:
		return
	var q := _pane(r, "", "", a, "g_log")
	_recut(q.size.x)
	var names := [["What is said", "talk"], ["What they thought", "cog"]]
	var at := q.position - Vector2(2, 3)
	for i in 2:
		var w := UI.width(String(names[i][0]).to_upper(), 12, "label") + 40.0
		var b := Rect2(at, Vector2(w, 23))
		var on := tab == i
		UI.ramp(self, b, _ink(Color("007256") if on else (Color("003d2f") if warm("tab%d" % i) > 0.4 else Color("00271e")), a), _ink(Color("004a38") if on else Color("001a14"), a))
		UI.emblem(self, b.position + Vector2(15, 11.5), names[i][1], 15.0, a)
		UI.text(self, b.position + Vector2(28, 16), String(names[i][0]).to_upper(), 12, _ink(Color("4fe3bb") if on else UI.DIM, a), "label")
		hot("tab%d" % i, b, func(): tab = i)
		at.x += w + 4.0
	var all: Array = _rows[tab]
	UI.text(self, Vector2(q.end.x, q.position.y + 13), "%d lines, all of it in their folder" % (lines.size() if tab == 0 else thoughts.size()) if them.get("folder", "") != "" else "", 11, _ink(UI.DIM, a), "text", 2)
	var g := Rect2(q.position + Vector2(0, 26), q.size - Vector2(0, 26))
	if all.is_empty():
		UI.text(self, g.position + Vector2(2, 18), "Nothing has been said yet that they could hear." if tab == 0 else ("Nothing yet." if them.get("on", false) else "They have no words for what goes through them. (True LLM Mode is off.)"), 14, _ink(UI.DIM, a))
		return
	rows("log%d" % tab, g, all.size(), 18.6, func(i: int, b: Rect2) -> void:
		var l: Dictionary = all[i]
		var y := b.position.y + 13.5
		if l["hour"] != "":
			UI.text(self, Vector2(b.position.x, y), l["hour"], 12, _ink(UI.DIM, a), "mono")
			if l.get("via", "") in ["wire", "paper"]:
				UI.icon(self, Vector2(b.position.x + 46, b.get_center().y), "phone" if l["via"] == "wire" else "letter", 11.0, _ink(UI.ICE, a))
		if l["head"] != "":
			UI.text(self, Vector2(b.position.x + 56, y), l["head"], 13, _ink(l["tone"], a), "label")
		if l["text"] != "":
			UI.text(self, Vector2(b.position.x + float(l["x"]), y), l["text"], 12 if l.get("mono", false) else 14, _ink(l.get("ink", UI.TEXT), a), "mono" if l.get("mono", false) else "text", 0, b.size.x - float(l["x"]) - 4.0)
		if l.has("secs"):
			UI.text(self, Vector2(b.end.x - 4.0, y), "%.1f s" % l["secs"], 11, _ink(UI.DIM, a), "mono", 2))


# ------------------------------------------------------------- over the picture itself

## Where that is on the page; nothing, if it is behind one.
func _spot(p: Vector3) -> Vector2:
	var cam: Camera3D = game.player.cam
	if cam.is_position_behind(p):
		return Vector2.INF
	return cam.unproject_position(p) * (size / get_viewport().get_visible_rect().size)


## Words over people's heads keep out of the way of the glass.
func open_space() -> Rect2:
	return _clear().grow(8.0) if glass else Rect2(Vector2.ZERO, size)


## The middle of the page, between the columns.
func _clear() -> Rect2:
	return Rect2(SIDE + EDGE * 2.0, 60.0, size.x - (SIDE + EDGE * 2.0) * 2.0, size.y - FOOT - 80.0)


## The way they mean to go, laid on the ground before them; and the end of it.
func _the_way(a: float) -> void:
	var way: PackedVector3Array = now.get("way", PackedVector3Array())
	var free := _clear().grow(10.0)
	if way.size() > 1:
		way[0] = eyes["at"]
		var gone := 0.0
		var due := 0.9 - fposmod(age * 0.9, 0.9)  # (it runs on ahead of them)
		for i in way.size() - 1:
			var from := way[i]
			var to := way[i + 1]
			var d := from.distance_to(to)
			while due < d and gone + due < 70.0:
				var p := from.lerp(to, due / d) + Vector3(0, 0.05, 0)
				var ahead := (to - from).normalized() * 0.24
				var side := ahead.cross(Vector3.UP).normalized() * 0.17
				var far := gone + due
				var tone := Color(UI.GLOW, a * clampf(far * 0.8 - 0.4, 0.0, 1.0) * clampf(1.05 - far / 70.0, 0.1, 0.85))
				var pts := PackedVector2Array()
				for v: Vector3 in [p + ahead, p - ahead * 0.35 + side, p, p - ahead * 0.35 - side]:
					var s := _spot(v)
					if s == Vector2.INF:
						break
					pts.append(s)
				if pts.size() == 4 and free.has_point(pts[0]) and absf(_area(pts)) > 1.2:
					draw_colored_polygon(pts, tone)
				due += 0.9 + far * 0.02
			gone += d
			due -= d
			if gone > 70.0:
				break
	var e: Dictionary = now.get("errand", {})
	if e.is_empty() or not e.get("on", false):
		return
	var end: Vector3 = e["to"]
	var far := end.distance_to(eyes["at"])
	if far < 3.0:
		return
	var word := "%s, %s" % [Screen.sentence(e["goal"]), "%d m" % roundi(far) if far < 950.0 else "%.1f km" % (far / 1000.0)]
	var s := _spot(end + Vector3(0, 1.4, 0))
	if s != Vector2.INF and free.has_point(s):
		draw_colored_polygon([s + Vector2(0, -7), s + Vector2(6, 0), s + Vector2(0, 7), s + Vector2(-6, 0)], Color(UI.GLOW, 0.9 * a))
		UI.over(self, s + Vector2(0, -13), word, 13, _ink(UI.GLOW, a), "label", 1)
		return
	# (round the corner, or behind them: which way, at the edge of the glass)
	var cam: Camera3D = game.player.cam
	var side := cam.global_basis.x.dot((end - cam.global_position).normalized())
	var at := Vector2(free.end.x - 24.0 if side > 0.0 else free.position.x + 24.0, free.get_center().y)
	var d := 1.0 if side > 0.0 else -1.0
	draw_colored_polygon([at + Vector2(9 * d, 0), at + Vector2(-5 * d, -9), at + Vector2(-5 * d, 9)], Color(UI.GLOW, 0.75 * a))
	UI.over(self, at + Vector2(-16 * d, 5), word, 13, _ink(UI.GLOW, a), "label", 2 if side > 0.0 else 0)


static func _area(v: PackedVector2Array) -> float:
	var s := 0.0
	for i in v.size():
		var q := v[(i + 1) % v.size()]
		s += v[i].x * q.y - q.x * v[i].y
	return s * 0.5


## Whom they see, and what they think of them; and round whatever they have their eyes on, a frame.
func _before_them(a: float) -> void:
	var free := _clear()
	var f: Dictionary = now.get("focus", {})
	var taken: Array[Rect2] = []
	# (over whoever says something hangs what they say, and there is no room for their name as well, nor for anybody else's)
	var says := {}
	var words: Array[Rect2] = []
	for l: Dictionary in game.hud._bubbles:
		if Prefs.v["bubbles"] and l["t"] < l["secs"]:
			says[l["who"]] = true
			if l["pane"].visible:
				words.append(Rect2(l["pane"].position, Vector2(l["w"], l["h"])))
	for q: Dictionary in now.get("seen", []):
		var top: Vector3 = world.head_of(q["id"]) if q["folk"] else Vector3.ZERO
		if top == Vector3.ZERO:
			top = q["at"] + Vector3(0, 0.3, 0)
		var s := _spot(top)
		if s == Vector2.INF or not free.has_point(s) or q["id"] == 1:
			continue
		var like: float = q["like"]
		var tone := UI.ROSE if q["love"] > 0.35 or like > 0.45 else (UI.RED if like < -0.25 or q["fear"] > 0.5 else (UI.GLOW if like > 0.12 else UI.ICE))
		var on: bool = f.get("who", 0) == q["id"] and f.get("on", false)
		var b := a * clampf(q["sure"] * 1.2, 0.35, 1.0)
		var word := Screen.sentence(q["name"])
		var under: String = q["kin"] if q["kin"] != "" else ("" if q["known"] < 0.05 else ("a friend" if like > 0.45 else ("no friend" if like < -0.25 else "known")))
		if q["doing"] != "":
			under += ("; " if under != "" else "") + q["doing"]
		var w := maxf(UI.width(word, 13, "label"), UI.width(under, 11)) + 12.0
		var r := Rect2(s.x - w * 0.5, s.y - 38.0, w, 30.0)
		for t in taken:
			if t.intersects(r):
				r.position.y = t.position.y - r.size.y - 3.0
		if r.position.y < 40.0:
			continue
		var talks: bool = says.has(q["id"]) or words.any(func(b: Rect2) -> bool: return b.intersects(r))
		if not talks:
			taken.append(r)
			UI.over(self, Vector2(r.get_center().x, r.position.y + 13), word, 13, Color(tone, b), "label", 1)
		if under != "" and not talks:
			UI.over(self, Vector2(r.get_center().x, r.position.y + 26), under, 11, Color(UI.TEXT, b * 0.85), "text", 1)
		if on:
			var foot := _spot(top - Vector3(0, 1.75, 0))
			if foot != Vector2.INF:
				var h := maxf(foot.y - s.y, 26.0)
				var box := Rect2(s.x - h * 0.24, s.y + h * 0.02, h * 0.48, h * 0.98).intersection(free.grow(20.0))
				if box.size.x > 8.0:
					UI.brackets(self, box, Color(tone, a * (0.75 + 0.25 * sin(age * 4.0))), 16.0, 2.0)
			if q["view"] != "" and not talks:
				var v := MindCard.flow(q["view"], 18, 260.0, "hand")
				for i in mini(v.size(), 3):
					UI.over(self, Vector2(r.end.x + 8.0, r.position.y + 14.0 + i * 19.0), v[i], 18, Color(Color("e8fff8"), a), "hand")
	if not f.get("on", false) or f.get("who", 0) != 0:
		return
	var s := _spot(f["at"])
	if s == Vector2.INF or not free.has_point(s):
		return
	var h := clampf(260.0 / maxf((f["at"] as Vector3).distance_to(eyes["eye"]), 0.8), 14.0, 90.0)
	UI.brackets(self, Rect2(s - Vector2(h, h) * 0.5, Vector2(h, h)), Color(UI.ICE, 0.9 * a), 9.0, 2.0)
	if f["what"] != "":
		UI.over(self, s + Vector2(0, h * 0.5 + 16.0), f["what"], 13, Color(UI.ICE, a), "label", 1)


## Along the top: when and where it is, and what is going through their head.
func _over_it_all(a: float) -> void:
	var m := size.x * 0.5
	var wide := size.x - (SIDE + EDGE * 2.0) * 2.0
	if now.has("time") and wide > 260.0:
		UI.over(self, Vector2(m, 26), "%s   %s" % [now["time"], now["date"]], 15, _ink(UI.GLOW, a), "label", 1, wide)
		var s: String = now["place"]
		var r: String = now.get("react", "")
		UI.over(self, Vector2(m, 45), Screen.sentence(s) + ("; " + r if r != "" else ""), 13, _ink(UI.TEXT if r == "" else UI.AMBER, a), "text", 1, wide)
	var b := a * clampf(_mused_t * 2.0, 0.0, 1.0) * clampf((11.0 - _mused_t) * 0.7, 0.0, 1.0)
	if b > 0.0 and _mused != "" and _lids < 0.5:
		var v := MindCard.flow(_mused, 27, wide - 60.0, "hand")
		for i in mini(v.size(), 4):
			UI.over(self, Vector2(m, 84.0 + i * 30.0), v[i], 27, Color(Color("f2fffb"), b), "hand", 1)


# ------------------------------------------------------------- the end of them

func _the_end() -> void:
	var t := clampf((_sight_t - 2.2) / 1.2, 0.0, 1.0)
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.10, 0.0, 0.015, 0.45 * clampf(_sight_t / 2.0, 0.0, 1.0)))
	if t <= 0.0:
		return
	var r := Rect2(size * 0.5 - Vector2(380, 215), Vector2(760, 430))
	var q := pane("sheet", r, "The end of them", "bounty", Callable(), "", "lamp_red")
	var m := q.get_center().x
	UI.lit(self, Vector2(m, q.position.y + 42), String(them.get("name", "Somebody")).to_upper(), 30, Color(UI.RED, t), "head", 1, q.size.x - 20.0)
	var cause: String = now.get("cause", "")
	UI.text(self, Vector2(m, q.position.y + 70), "dead of %s, %s" % [cause if cause != "" else "something nobody wrote down", now.get("place", "")], 16, Color(Color("ffd0d8"), t), "text", 1, q.size.x - 20.0)
	UI.text(self, Vector2(m, q.position.y + 91), "%s, %s" % [now.get("date", ""), now.get("time", "")], 13, Color(Color("e08a9a"), t), "text", 1)
	var y := q.position.y + 108.0
	var last := ""
	for i in range(lines.size() - 1, -1, -1):
		if lines[i]["own"] and lines[i]["via"] != "deed":
			last = lines[i]["text"]
			break
	var w := q.size.x - 40.0
	if last != "":
		UI.text(self, Vector2(q.position.x + 20, y + 14), "THE LAST THING THEY SAID", 12, Color(Color("e08a9a"), t), "label")
		y += 20.0 + MindCard.para(self, Vector2(q.position.x + 20, y + 18), "\"%s\"" % last, w, 24, Color(Color("fff0f2"), t), 3, "hand", 1.1) + 6.0
	for i in range(thoughts.size() - 1, -1, -1):
		if thoughts[i]["text"] != "":
			UI.text(self, Vector2(q.position.x + 20, y + 14), "AND WHAT LAST WENT THROUGH THEIR HEAD", 12, Color(Color("e08a9a"), t), "label")
			y += 20.0 + MindCard.para(self, Vector2(q.position.x + 20, y + 18), thoughts[i]["text"], w, 21, Color(Color("ffd0d8"), t), 2, "hand", 1.1) + 6.0
			break
	var aims: Array = them.get("aims", [])
	if aims.size() > 0 and y < q.end.y - 110.0:
		UI.text(self, Vector2(q.position.x + 20, y + 14), "WHAT THEY HAD STILL WANTED", 12, Color(Color("e08a9a"), t), "label")
		y += 18.0
		for x: Dictionary in aims.slice(0, 3):
			UI.text(self, Vector2(q.position.x + 20, y + 15), Screen.sentence(x["what"]), 15, Color(Color("ffd0d8"), t), "text", 0, w)
			y += 19.0
	if _sight_t < 3.0:
		return
	var half := (q.size.x - 10.0) * 0.5
	button("home", Rect2(q.position.x, q.end.y - 48, half, 44), "Back to yourself", _back, {"emblem": "leave", "size": 17})
	button("above", Rect2(q.end.x - half, q.end.y - 48, half, 44), "Look down on them", _above_them, {"emblem": "lens", "tone": "metal", "size": 17, "tip": "The overseer's view, over the place where they lie"})


func _above_them() -> void:
	var at := id
	_home = world.back_to_oneself()
	var g := game
	var lies: Vector3 = world.feet_of(at)
	close()
	g.open("admin", {"id": at})
	if lies != Vector3.ZERO:
		g.screen.focus = lies
