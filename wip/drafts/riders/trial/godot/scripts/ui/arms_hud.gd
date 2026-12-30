class_name ArmsHud
extends RefCounted
## What the page shows of weapons: the crosshair that goes with the one in the hand, how hot it is and how far it is wound up,
## whose work it is and what the keys do with it when one takes it up, the card of one that lies there, and the glass one looks
## through. `Hud` hangs its pieces among its own (`_init`), has them seen to every frame (`step`, `arrange`), and asks here for
## what goes into the console and over the belt. `hold` in it is what `player_frame` says of the hand (`cards::in_hand`).

const LESSONS := 2  # so many times one is told the keys of a sort of weapon, and not for ever
const NAMED := 3.0  # seconds its name stays over the belt,
const TAUGHT := 9.0  # and what the keys do
const ROOM := 590.0  # units between the consoles, over the belt
const REACH := 0.5  # as much further than it is long one can hit with it, in metres (`Trigger::lands`)

var hud: Hud
var glass: Hud.Pane  # what is between one's eye and the world
var works: Hud.Pane  # round the middle
var plate: Hud.Pane  # over the belt
var leaf: Hud.Pane  # beside whatever lies there

var _near := 1.0  # how much nearer things look through whatever one has one's eye to; 1 for nothing
var _by := 2  # whose glass it is, as the gunsmiths are numbered
var _wound := 0.0
var wont: int = 0  # what whoever has been made into it says to whoever stands before the barrel (`trigger`): 0 is yes, 2 a child
var _mist := 0.0  # how far the glass has misted over, from the inside
var _lid := 0.0  # how far the lid is down before it
var _astray := 0.0  # where a shot may go just now, in units of the page round the middle
var _close := 0.0  # 1 when what is looked at is within reach of what is in the hand
var _which := "-"  # what was in the hand a moment ago
var _named := 0.0
var _taught := 0.0
var _told := {}  # which sorts of weapon one has taken up, and how often
var _plate := Rect2()  # where its name stands over the belt,
var _tall := 0.0  # and how high the card is of the one that lies there
var _up := 0.0
var _t := 0.0


## The weapon in the hand, as its place on the belt has it; nothing, if what is there is none.
func hand() -> Variant:
	var b: Array = hud.me.get("belt", [])
	var it = b[hud._slot] if b.size() == 9 else null
	return it if it is Dictionary and it.has("tone") else null


## One's eye is at the sights of it, or is not: what `trigger` said of the weapon, or nothing.
func eye(t: Dictionary) -> void:
	_near = t.get("glass", 1.0) if t.has("weapon") else 1.0
	_mist = t.get("mist", 0.0)
	if _near > 1.0:
		_by = t["weapon"]["maker"]
		_wound = t.get("charge", 0.0)


func step(dt: float) -> void:
	_t += dt
	var hold := hud.hold
	var it = hand()
	var now := "" if it == null else "%d %s" % [hud._slot, it["name"]]
	if now != _which:
		_named = 0.0
		_taught = 0.0
		if it != null and _which != "-":
			_named = NAMED
			_told[it["sign"]] = _told.get(it["sign"], 0) + 1
			_taught = TAUGHT if _told[it["sign"]] <= LESSONS else 0.0
		_which = now
	_named = maxf(_named - dt, 0.0)
	_taught = maxf(_taught - dt, 0.0)
	_up = 1.6 if hold.get("raised", false) else maxf(_up - dt, 0.0)
	# how far off the middle a shot may land, eased; and whether what one looks at is within reach
	var cam := hud.get_viewport().get_camera_3d()
	var to := 0.0
	if cam != null and hold.has("astray"):
		to = tan(deg_to_rad(minf(hold["astray"], 40.0))) / tan(deg_to_rad(cam.fov) * 0.5) * hud.size.y * 0.5
	_astray = lerpf(_astray, to, 1.0 - exp(-dt * (30.0 if to > _astray else 12.0)))
	var close: bool = hud.aim.get("kind", "") in ["person", "beast"] and hud.aim.get("dist", 99.0) < hold.get("reach", 0.0) + REACH
	_close = move_toward(_close, 1.0 if close else 0.0, dt * 8.0)
	# (it is an eye: it blinks, and before a child it is shut)
	var blinks := _by == Eyeglass.WORKS and fposmod(_t, 5.3) < 0.09
	_lid = move_toward(_lid, 1.0 if _by == Eyeglass.WORKS and wont == 2 or blinks else 0.0, dt * 14.0)


## What stands on each of its pieces just now. `gone`: how far a window has pushed the page aside.
func arrange(gone: float) -> void:
	var hold := hud.hold
	var clear := gone < 0.1
	glass.visible = _near > 1.0
	if glass.visible:
		# (only what the Visitors look through looks back)
		glass.keep([_by, _near, roundi(_wound * 24.0), roundi(_t * 20.0) if _by == Eyeglass.VISITOR else 0, roundi(_lid * 16.0), roundi(_mist * 24.0)])
		glass.hang(Vector2(sin(_t * 1.3), cos(_t * 1.7)) * hud.size.y * 0.0025)
	var out: bool = clear and hold.get("arm", false)
	works.visible = out
	if out:
		var full: bool = hold.get("charge", 0.0) > 0.98 or hold.get("heat", 0.0) > 0.98
		works.keep([roundi(_hot() * 60.0), roundi(hold.get("charge", 0.0) * 60.0), hold.get("jammed", false), _wants(), hud.breath(9.0) if full or hold.get("jammed", false) else 0])
	var it = hand()
	# (whoever has their eye to the glass is not reading)
	plate.fade(clampf(_named * 2.0, 0.0, 1.0) * clampf((NAMED - _named) * 6.0, 0.0, 1.0) * (1.0 - gone) if it != null and _near <= 1.0 else 0.0)
	if plate.visible:
		plate.keep(ArmsCard.stamp(it, hud.world))
	# a weapon lying there: all there is to know of it, held against what is in the hand
	var lies = hud.aim.get("item")
	var seen: float = hud._seen_t if clear and not hold.get("raised", false) and not ArmsCard.about(lies, hud.world).is_empty() else 0.0
	leaf.fade(seen)
	if leaf.visible:
		leaf.keep(ArmsCard.stamp(lies, hud.world) + ArmsCard.stamp(it, hud.world))
		_tall = ArmsCard.card(null, Vector2.ZERO, lies, hud.world, it)
		# (clear of the corners round it, of a word of welcome above, and of the small map)
		leaf.hang(Vector2(hud.size.x * 0.5 + 160.0 + 40.0 * (1.0 - seen), clampf((hud.size.y - _tall) * 0.5, 92.0, maxf(hud.size.y - _tall - 130.0, 92.0))))


## Where nothing that hangs over people's heads is to lie half under it.
func solid() -> Array:
	var v := []
	if plate.visible:
		v.append(_plate)
	if _taught > 0.0 and hand() != null:
		var w := _long(keys(hand()))
		v.append(Rect2((hud.size.x - w) * 0.5, hud.size.y - 118.6, w, 28.0))
	if leaf.visible:
		v.append(Rect2(leaf.position, Vector2(ArmsCard.WIDE, _tall)))
	return v


# ------------------------------------------------------------- what the rest of the page asks

## Is it meant for somebody? One that shoots is, as soon as it is out; anything else while it is raised, and for a moment
## after that.
func drawn() -> bool:
	return hud.hold.get("gun", false) or _up > 0.0


## How many are in it. (The hand knows sooner than the belt does.)
func left(it: Dictionary) -> int:
	return int(hud.hold["load"]) if hud.hold.get("arm", false) and hud.hold.get("look", 0) == it.get("look", -1) else int(it["load"])


## What one was struck with, for as long as it goes on by itself: a plate each, among those that say how one is.
func woes(add: Callable) -> void:
	var w: Vector4 = hud.hold.get("woe", Vector4.ZERO)
	add.call("hot", "On fire", w.x * 1.6)
	add.call("poison", "Acid eats at you", w.z * 1.6)
	add.call("cold", "Frozen stiff", w.y * 0.9)
	add.call("dazed", "Your ears ring", w.w * 0.6)


func _hot() -> float:
	return hud.hold.get("heat", 0.0) if hud.hold.get("hot", false) else 0.0


## Is there nothing in it, and something to put into it?
func _wants() -> bool:
	var h := hud.hold
	return h.get("room", 0) > 0 and h.get("load", 0) == 0 and h.get("spare", 0) > 0 and not h.get("loading", false) and not h.get("jammed", false)


## For the crosshair, which is painted only when it is another one.
func aim_now() -> Array:
	return [hud.hold.get("cross", "") if hud.hold.get("arm", false) else "", roundi(_astray * UI.k), roundi(_close * 8.0), wont > 0]


## And for the console.
func hand_now() -> Array:
	var h := hud.hold
	return [h.get("load", 0), h.get("spare", 0), roundi(_hot() * 76.0), roundi(h.get("charge", 0.0) * 76.0), h.get("jammed", false), roundi(h.get("done", 0.0) * 68.0) if h.get("loading", false) else -1, ArmsCard.wet()]


## What the keys do with it: the first few times one takes up that sort of weapon. There is so much room between the consoles:
## whoever has given a key a long name is told less.
func keys(it: Dictionary) -> Array:
	if _taught <= 0.0 or _near > 1.0:
		return []
	var shoots: bool = it["sign"] in ["gun", "bow"]
	var hums: bool = it["sign"] == "bolt"
	var v := [
		[Prefs.hint("attack"), "fire" if shoots else ("touch (held: harder)" if hums else "strike (held: harder)")], [Prefs.hint("alt"), "aim" if shoots else ("warn them off" if hums else "ward off")],
		[Prefs.hint("shape"), "load (held: look it over)" if it["room"] > 0 else "held: look it over"], [Prefs.hint("stow"), "put away"],
	]
	while v.size() > 1 and _long(v) > ROOM:
		v.pop_back()
	return v


## How wide a strip with these keys and words on it is (`Hud._keys`).
static func _long(v: Array) -> float:
	return v.reduce(func(w: float, b: Array): return w + maxf(UI.width(b[0], 11, "label") + 14.0, 22.0) + UI.width(b[1], 13) + 28.0, 4.0)


## The card of whatever weapon the pointer is on, on the belt or in the console. False if it is on something else.
func hint(c: Hud.Pane, id: String, at: Vector2) -> bool:
	var it = _under(id)
	if ArmsCard.about(it, hud.world).is_empty():
		return false
	ArmsCard.tip(c, at, it, hud.world, hand())
	return true


func hint_now(id: String) -> Array:
	return ArmsCard.stamp(_under(id), hud.world)


func _under(id: String) -> Variant:
	if id == "held":
		return hand()
	var b: Array = hud.me.get("belt", [])
	return b[int(id.substr(4))] if id.begins_with("belt") and b.size() == 9 else null


## On the screen that says what is in the hand: heat climbs along its upper edge, and a charge along the lower one.
func held(c: Hud.Pane, r: Rect2, it: Dictionary) -> void:
	var h := hud.hold
	c.spot("held", r, Callable(), UI.titled(it["name"]))
	if h.get("hot", false):
		UI.thread(c, Rect2(r.position + Vector2(6.0, 2.2), Vector2(r.size.x - 12.0, 2.4)), _hot(), UI.AMBER.lerp(UI.RED, _hot()), Color("241404"))
	if h.get("arm", false) and (it["sign"] == "bolt" or h.get("charge", 0.0) > 0.01):
		UI.thread(c, Rect2(Vector2(r.position.x + 6.0, r.end.y - 4.6), Vector2(r.size.x - 12.0, 2.4)), h.get("charge", 0.0), h.get("hue", UI.ICE), Color("071c22"))


# ------------------------------------------------------------- its pieces

## Whatever its maker has scratched on the glass, and the dark round it.
func paint_glass(c: Hud.Pane) -> void:
	Eyeglass.paint(c, hud.size, _near, _by, _t, Vector2.ZERO, _wound, _lid, _mist)


## A crosshair that says what the weapon is like: how far it scatters, and what it wants pointing at. Short strokes, dark round
## the edge so that they show on anything, as the usual one is. False if that will do.
func reticle(c: Hud.Pane, at: Vector2, tone: Color) -> bool:
	var h := hud.hold
	var kind: String = h.get("cross", "hand") if h.get("arm", false) else "hand"
	# (whoever has to agree and does not: a lid that is shut)
	if wont > 0 and h.get("arm", false):
		kind = "lid"
	if kind == "hand":
		return false
	var strokes: Array[Rect2] = []
	var bends := []  # [how far out, from where, to where]
	# outward from the middle, or a square in it
	var stroke := func(d: Vector2, from: float, long: float) -> void:
		var n := Vector2(absf(d.y), absf(d.x))
		strokes.append(Rect2(at + d * from - n, d * long + n * 2.0).abs())
	var dot := func(n: float) -> void: strokes.append(Rect2(at - Vector2(n, n), Vector2(n, n) * 2.0))
	var s := roundf(clampf(_astray, 5.0, 220.0) * UI.k) / UI.k
	if kind != "lid":
		dot.call(1.0)
	match kind:
		"lid":
			bends.append([12.0, 0.30, PI - 0.30])
			for d: float in [-0.62, 0.0, 0.62]:
				var n := Vector2.DOWN.rotated(d)
				strokes.append(Rect2(at + n * 16.5 - Vector2(1.0, 1.0), Vector2(2.0, 2.0)))
		"ring":
			# all of it goes somewhere in here
			s = maxf(s, 11.0)
			for i in 4:
				bends.append([s, i * PI * 0.5 + 0.22, (i + 1) * PI * 0.5 - 0.22])
		"dot":
			for d: Vector2 in [Vector2.LEFT, Vector2.RIGHT, Vector2.DOWN]:
				stroke.call(d, s + 6.0, 6.0)
		"prod":
			# two jaws, which close on what is near enough to be touched
			var w := roundf((19.0 - 7.0 * _close) * UI.k) / UI.k
			for d: float in [-1.0, 1.0]:
				strokes.append(Rect2(at + Vector2(d * w - 1.0, -11.0), Vector2(2.0, 22.0)))
				for y: float in [-11.0, 9.0]:
					strokes.append(Rect2(at + Vector2(d * w, y), Vector2(-6.0 * d, 2.0)).abs())
		"cone":
			s = maxf(s, 17.0)
			bends.append([s, -0.75, 0.75])
			bends.append([s, PI - 0.75, PI + 0.75])
		"lob":
			for d: Vector2 in [Vector2.LEFT, Vector2.RIGHT]:
				stroke.call(d, s, 8.0)
			# what it throws comes down again: marks for further and further off
			for i in 3:
				strokes.append(Rect2(at + Vector2(-7.0 + i * 2.0, 12.0 + i * 11.0), Vector2(14.0 - i * 4.0, 2.0)))
		_:
			for d: Vector2 in [Vector2.UP, Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT]:
				stroke.call(d, s, 7.0)
	var dark := Color(0, 0.13, 0.09, 0.86)
	for b: Array in bends:
		c.draw_arc(at, b[0], b[1], b[2], 24, dark, 4.0, true)
	for r in strokes:
		c.draw_rect(r.grow(1.0), dark)
	for b: Array in bends:
		c.draw_arc(at, b[0], b[1] + 0.02, b[2] - 0.02, 24, tone, 2.0, true)
	for r in strokes:
		c.draw_rect(r, tone)
	return true


## Round the middle of the view, through a glass as well: heat climbs on the left and a charge on the right, and a sign says
## when it has stuck, or when there is nothing in it.
func paint_works(c: Hud.Pane) -> void:
	var h := hud.hold
	var at := (hud.size * 0.5 * UI.k).round() / UI.k
	var beat := hud.breath(9.0) / 8.0
	for g: Array in [[_hot(), PI * 0.75, PI * 0.5, UI.AMBER.lerp(UI.RED, _hot())], [h.get("charge", 0.0), PI * 0.25, -PI * 0.5, h.get("hue", UI.ICE)]]:
		if g[0] <= 0.02:
			continue
		c.draw_arc(at, 38.0, g[1], g[1] + g[2], 32, Color(0, 0.05, 0.04, 0.5), 6.0, true)
		if g[0] > 0.98:
			# all there is
			c.draw_arc(at, 38.0, g[1], g[1] + g[2], 32, Color(g[3], 0.18 + 0.25 * beat), 9.0, true)
		c.draw_arc(at, 38.0, g[1], g[1] + g[2] * minf(g[0], 1.0), 32, g[3], 3.0, true)
	if h.get("jammed", false):
		UI.emblem(c, at + Vector2(0, -58), "warn", 24.0, 0.45 + 0.55 * beat)
		hud._keys(c, at + Vector2(0, -92), [[Prefs.hint("shape"), "it has stuck: clear it"]], 13)
	elif _wants():
		hud._keys(c, at + Vector2(0, 92), [[Prefs.hint("shape"), "load it"]], 13)


## What one has just taken up, over the belt: what it is called and how good it is, and under that whose work it is; or, for
## somebody who has no idea what they are holding, that they have none.
func paint_plate(c: Hud.Pane) -> void:
	var it = hand()
	if it == null:
		return
	var a := ArmsCard.about(it, hud.world)
	var tone: Color = it["tone"]
	var small := Hud.px(13)
	var word: String = a.get("about", "")
	var doubt := false
	for m: Array in a.get("mind", []):
		if m[1]:
			word = m[0]
			doubt = true
			break
	word = Screen.sentence(word)
	var name := UI.fit(UI.titled(it["name"]), 17, "label", 380.0)
	var nw := UI.width(name, 17, "label")
	var w := maxf(nw + 74.0, UI.width(word, small)) + 34.0
	var r := UI.snap(Rect2(hud.size.x * 0.5 - w * 0.5, hud.size.y - 173.0, w, 45.0))
	_plate = r
	c.draw_rect(r.grow(1.0), Color(0.0, 0.03, 0.02, 0.62))
	Hud.ramp(c, r, Color(Color("004734"), 0.95), Color(Color("002b21"), 0.95))
	UI.hair(c, Rect2(r.position, Vector2(3.0, r.size.y)), tone)
	UI.hair(c, Rect2(r.position.x, r.end.y - 1.0, r.size.x, 1.0), Color("3a5a50"))
	UI.lit(c, r.position + Vector2(17.0, 20.0), name, 17, tone.lightened(0.12), "label")
	ArmsCard.pips(c, Vector2(r.end.x - 14.0, r.position.y + 14.0), a.get("grade", 1), tone)
	UI.text(c, r.position + Vector2(17.0, 37.5), word, small, UI.AMBER if doubt else Color("66bfa8"), "text", 0, w - 30.0)


## What there is to know of the one that lies there.
func paint_leaf(c: Hud.Pane) -> void:
	var s = hud.aim.get("item")
	if s != null:
		ArmsCard.card(c, Vector2.ZERO, s, hud.world, hand())
