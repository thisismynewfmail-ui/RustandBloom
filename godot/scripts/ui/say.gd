extends Screen
## Something said aloud in the middle of everything: a line to write it on, under what the others
## say, while the world goes on. Whoever is under the crosshair hears it; or whoever one is
## speaking with already; or else the nearest in front of one who has an ear to spare. They stand
## still for it, answer, and go about their business again. Nothing is decided here: the words go
## where those typed in the talk window go (`mind.rs`), and what comes of them comes from there.

const WIDE := 430.0  # as the window over the left console
const MOST := 0.44  # it grows with what is written on it, over so much of the page
const TALL := 26.0
const PX := 13  # as what is said above it
const EARSHOT := 8.0  # metres
const AHEAD := 0.57  # the cosine of how far to either side is still in front: 55 degrees
const MEANT := 0.6  # seconds one has to look at somebody to leave off speaking with another
## Who does not listen to just anybody, besides those who are asleep (`about` in `tidings.rs`).
## One can still speak to them, by looking at them.
const BUSY := ["running away", "fighting", "helping", "making an arrest", "on fire", "dazed"]
## What stands on the empty line, until one has said that many things.
const HINTS := ["Enter says it, Escape closes", "Up: what you said before"]

## What one has said since the program was started, the last of it at the end.
static var past := PackedStringArray()

var words := ""
var whom := 0  # who would hear it
var called := ""  # and what they are called

var _at := 0  # which of the things said before stands on the line
var _draft := ""  # what stood there before one went looking for it
var _shown := ""  # what the line was last told to show, or told of itself
var _held_down := true  # is the key that opened it still down?
var _over := false
var _t := 0.0
var _heard := 0.0  # when the world last said who is there
var _eyed := 0  # who is under the crosshair, since when, and when they last were
var _since := 0.0
var _seen := 0.0
var _framed := {}  # whoever hears it, as the frame round them wants to know them


## `words`: what stands on the line to begin with.
func begin(o: Dictionary) -> void:
	keeps = "all"
	frees = false
	process_priority = -5  # after the player and before the frame round what is looked at
	words = String(o.get("words", "")).replace("_", " ")
	_at = past.size()
	# the key that opened it is not the first letter of anything
	get_viewport().set_input_as_handled()
	var t := _partner()
	if t != null:
		t.line = true
	_write(_box())
	_listen()


func finish() -> void:
	var t := _partner()
	if t != null:
		t.leave()


func _process(dt: float) -> void:
	super(dt)
	var me: Dictionary = game.hud.me
	# (closed here and not when the key comes: Enter is a key for using things too, and the hands
	# are free again as soon as there is no line)
	if _over or not me.get("alive", true) or not me.get("awake", true):
		close()
		return
	_t -= dt
	if _t <= 0.0:
		_t = 0.15
		_listen()
	_pen()
	game.hud.aim = _framed


## Whoever turns away from the program wants the world to wait, here as anywhere.
func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT and game != null and game.screen == self and not game.args.has("shot"):
		game.open.call_deferred("pause")


## One can look about while one types: that is how one chooses whom to speak to. (`player.gd` has
## the same, for when there is no window.)
func _input(e: InputEvent) -> void:
	if game.screen != self:
		return
	if e is InputEventMouseMotion and Input.mouse_mode == Input.MOUSE_MODE_CAPTURED:
		var k: float = deg_to_rad(0.24) * Prefs.v["sensitivity"] * 1.6
		var p: Player = game.player
		p.yaw = wrapf(p.yaw - e.relative.x * k, -PI, PI)
		p.pitch = clampf(p.pitch - e.relative.y * k * (-1.0 if Prefs.v["invert"] else 1.0), -1.54, 1.54)
	elif e is InputEventKey and _held_down and e.is_action("say"):
		if e.echo:
			get_viewport().set_input_as_handled()
		else:
			_held_down = false


func key(e: InputEventKey) -> bool:
	# (a letter written in the same instant is on the line already, but it has not told of it)
	words = _fields["line"].text
	match e.keycode if e.keycode != KEY_NONE else e.physical_keycode:
		KEY_ENTER, KEY_KP_ENTER:
			_type()
		KEY_ESCAPE:
			_over = true
		KEY_UP:
			_recall(-1)
		KEY_DOWN:
			_recall(1)
		_:
			return false
	return true


## Say what is on the line, to whoever hears it. With nothing on it there is nothing more to say.
func _type() -> void:
	var s := words.strip_edges()
	if s == "":
		_over = true
		return
	_stand("")
	if past.is_empty() or past[-1] != s:
		past.append(s)
		if past.size() > 100:
			past.remove_at(0)
	_at = past.size()
	game.hud.notes.hear(game.hud.me.get("name", "You"), s, 2)
	if whom == 0 or world.head_of(whom) == Vector3.ZERO:
		_listen(true)
	if whom > 0:
		Talk.with(game, whom).hear(s)


## Up and Down go through what one has said.
func _recall(by: int) -> void:
	var to := clampi(_at + by, 0, past.size())
	if to == _at:
		return
	if _at == past.size():
		_draft = words
	_at = to
	_stand(_draft if to == past.size() else past[to])


# ------------------------------------------------------------- who hears it

## Whoever one is speaking with already, if there is anybody.
static func _partner() -> Talk:
	return Talk.now if is_instance_valid(Talk.now) and not Talk.now.done else null


## Who would hear it, if it were said now? The world only answers between two of its steps, so
## no answer is not the same as nobody. `sure`: it is being said, and one has to know.
func _listen(sure := false) -> void:
	var v: Array = world.faces(EARSHOT)
	for i in 8:
		if not sure or not v.is_empty():
			break
		world.musing()  # (which waits for the end of a step)
		v = world.faces(EARSHOT)
	if v.is_empty() and not sure and age - _heard < 0.5:
		_t = 0.0
		return
	_heard = age
	var aim: Dictionary = world.aim(EARSHOT)
	var at: int = aim["id"] if aim.get("kind", "") == "person" else 0
	if at == _eyed:
		_seen = age
	elif at > 0 or age - _seen > 0.4:
		_eyed = at
		_since = age
		_seen = age
	# (somebody who only walks past in front of whoever one is speaking with is not meant)
	var with := _partner()
	var passing := with != null and with.who != at and age - _since < MEANT
	var look: Vector3 = (game.player.look_dir() * Vector3(1, 0, 1)).normalized()
	var from: Vector3 = world.player_spot()
	var was := whom
	var least := INF
	whom = 0
	called = ""
	for f: Dictionary in v:
		var id: int = f["id"]
		var doing: String = f["doing"]
		var h: Vector3 = world.head_of(id)
		if h == Vector3.ZERO:
			continue
		var d := (h - from) * Vector3(1, 0, 1)
		var far := d.length()
		if id == at and not passing:
			far = -2.0
		elif far > 0.6 and d.normalized().dot(look) < AHEAD:
			continue
		elif with != null and with.who == id:
			far = -1.0
		elif doing in BUSY or doing.begins_with("sleeping"):
			continue
		elif id == was:
			far -= 0.6  # (or two who are as near as each other would take turns)
		if far < least and "Talk" in world.verbs_for(id):
			least = far
			whom = id
			called = _call(f["name"], f["known"])
	# (so far off, or the strip at the top would name keys that only write letters now)
	_framed = aim.merged({"dist": INF}, true) if whom > 0 and whom == at else {}


## What somebody is called whom one may never have met.
static func _call(s: String, known: bool) -> String:
	return s if known else ("somebody %s" if s in ["out of work", "tagged"] else "the %s") % s


# ------------------------------------------------------------- the line

func _box() -> Rect2:
	var w := UI.width(words, PX, "mono") + _room() + 62.0
	return UI.snap(Rect2(game.hud.line_at, Vector2(clampf(w, WIDE, maxf(size.x * MOST, WIDE)), TALL)))


func _to() -> String:
	return "to %s" % (called if whom > 0 else "nobody in particular")


## How much room it takes to say who hears it.
func _room() -> float:
	return UI.width(_to(), 12) + 34.0


## Where one writes. It is there from the first moment, or whatever is typed in a hurry is lost.
func _write(b: Rect2) -> void:
	var first := not _fields.has("line")
	var hint: String = HINTS[past.size()] if past.size() < HINTS.size() else ""
	field("line", Rect2(b.position.x + 19.0, b.position.y, b.size.x - 25.0 - _room(), b.size.y), words, _written, hint, false, Callable(), {"bare": true, "font": UI.font("mono"), "size": PX, "tone": Color("b9e7f1"), "faint": Color(UI.CYAN, 0.36)})
	if first or words != _shown:
		_stand(words)
	if first:
		var e: LineEdit = _fields["line"]
		e.max_length = 600  # (nobody listens to more than that: `talk_type` in `mind.rs`)
		e.caret_blink = true
		e.keep_editing_on_text_submit = true
		_pen()


## Something stands on the line that nobody typed; or nothing does. (At once: the next letter may
## come before the next picture.)
func _stand(s: String) -> void:
	words = s
	_shown = s
	var e: LineEdit = _fields["line"]
	if e.text != s:
		e.text = s
		e.caret_column = s.length()


func _written(t: String) -> void:
	words = t
	_shown = t
	if t == "" or whom == 0 or game.screen != self:
		return
	var p := _partner()
	if p != null and p.who == whom:
		p.wait()
	elif whom == _eyed:
		# whoever one looks at stops as soon as one draws breath to speak to them, or they would be
		# round the next corner before one had done
		Talk.with(game, whom).attend()


## The pen stays on the line for as long as there is one.
func _pen() -> void:
	var e: LineEdit = _fields.get("line")
	if e == null:
		return
	if not e.has_focus():
		e.grab_focus()
	if not e.is_editing():
		e.edit()


func paint() -> void:
	modulate.a = clampf(age / 0.1, 0.0, 1.0)
	var b := _box()
	var y := b.get_center().y
	draw_rect(b, Color(0.03, 0.06, 0.09, 0.92))
	UI.frame(self, b, Color("3f6c88"), 1.0)
	UI.hair(self, Rect2(b.position, Vector2(2.0, b.size.y)), UI.AMBER)
	draw_polyline(PackedVector2Array([Vector2(b.position.x + 12.0, y - 5.0), Vector2(b.position.x + 17.0, y), Vector2(b.position.x + 12.0, y + 5.0)]), UI.AMBER, 2.0, true)
	_write(b)
	# who hears it; and whether they are about to say something
	var t := _partner()
	var mine := t != null and t.who == whom
	var ink := Color(UI.CYAN, 0.52 if whom > 0 else 0.34)
	if mine and t.state.get("hostile", false):
		ink = Color(UI.RED, 0.85)
	UI.text(self, Vector2(b.end.x - 9.0, y + 4.5), _to(), 12, ink, "text", 2)
	if mine and t.thinking():
		var x := b.end.x - 21.0 - UI.width(_to(), 12)
		for i in 3:
			draw_rect(Rect2(x - i * 6.0, y - 1.5, 3.5, 3.5), Color(UI.GLOW, 0.20 + 0.75 * maxf(sin(age * 6.0 + i * 0.9), 0.0)))


# ------------------------------------------------------------- whoever answers

## What passes between the player and one of them. It is kept apart from the line, since that may
## be put away before there is an answer; and there is never more than one of it.
class Talk:
	extends Node

	const FAR := 9.0  # metres: one of them has walked away
	const LEASH := 2.6  # whoever is on a chain has to come along sooner than that
	const PATIENCE := 8.0  # seconds they wait for more
	const LONGEST := 100.0  # and that their own answer may take: `brain.rs` gives up after ninety
	## What may have hold of them that is more than a conversation (`React` in `live.rs`).
	const ASTIR := ["Flee", "Cower", "Yield", "Fight", "Arrest", "Help", "Down"]
	## When it comes to goods: is it to be a present? (`meant` in `talk.rs`)
	const GIFTS := ["gift", "present", "for you", "brought you"]
	const DEALS := ["trade", "buy", "sell", "barter", "wares", "shop", "sale", "show me"]

	static var now: Talk

	var game: Node
	var world: BloomWorld
	var who := 0
	var state := {}  # how it stands: `talk_now` in `play.rs`
	var line := true  # is there somewhere to say more?
	var done := false

	var _ours := PackedStringArray()  # said to them, and not put to them yet
	var _theirs := PackedStringArray()  # what they have to say, and have not said yet
	var _told := 0  # so many lines of it have been seen to
	var _last := ""  # what one said last
	var _mouth := 0.0  # seconds until they have said what they are saying
	var _quiet := 0.0  # seconds since anybody said or wrote anything
	var _due := 0.0  # seconds their answer has been awaited
	var _late := 0.0  # seconds they should have been let go of already
	var _poll := 0.0
	var _look := 0.0
	var _react := "Held"
	var _loose := false  # do they move as they like?
	var _lost := false  # nothing more will be heard from them
	var _shop := false
	var _offers := []


	## The conversation with somebody: the one there is, or a new one in its place.
	static func with(g: Node, id: int) -> Talk:
		if is_instance_valid(now) and not now.done:
			if now.who == id and not now._lost:
				return now
			now.end()
		now = Talk.new()
		now.game = g
		now.world = g.world
		now.who = id
		g.hud.add_child(now)
		return now


	func _ready() -> void:
		game.layer.child_entered_tree.connect(_elsewhere)
		_offers = world.offers(who).map(func(o): return o["id"])
		# whoever has spoken with one a moment ago does not say good day again
		var v: Array = world.talk_log(who)
		var met: bool = not v.is_empty() and v[-1]["days"] * Prefs.v["day"] < 4.0
		_open(met)


	func _open(met: bool) -> void:
		state = world.talk_open(who, false)
		_told = state.get("said", []).size() if met else 0
		_react = "Held"
		_loose = false
		if state.get("hostile", false):
			_free()


	## One is about to say something to them: they stop, turn round, and say good day.
	func attend() -> void:
		_quiet = 0.0
		if _told == 0:
			_take(state)


	## One says something to them.
	func hear(s: String) -> void:
		_ours.append(s)
		_quiet = 0.0
		_put()


	## One is still about it.
	func wait() -> void:
		_quiet = 0.0


	func thinking() -> bool:
		return state.get("waiting", false) or not _theirs.is_empty()


	## The line has gone. What they have still to say they say; but whoever walks with one does not
	## have to stand still for it.
	func leave() -> void:
		line = false
		if not done and not _loose and world.person(who).get("follows", false):
			_free()
			world.order(who, "follow")


	## Every way out of this leads through here: they are let go of, whatever has happened.
	func end() -> void:
		if done:
			return
		done = true
		for s in _theirs:
			game.hud.notes.hear(_name(), s, 1)
		world.talk_close()
		world.hold(who, false)
		set_process(false)
		queue_free()


	## Another window: whatever it is about, it is not this.
	func _elsewhere(n: Node) -> void:
		if n is Screen and String(n.name) != "say":
			end()


	func _process(dt: float) -> void:
		_mouth = maxf(_mouth - dt, 0.0)
		if _mouth <= 0.0:
			_quiet += dt
			_speak()
		if state.get("waiting", false) and not _lost:
			_due += dt
			_poll -= dt
			if _poll <= 0.0:
				_poll = 0.1
				var d: Dictionary = world.talk_poll()
				if not d.is_empty():
					_take(d)
					_put()
		_look -= dt
		if _look <= 0.0 and not done:
			_look = 0.2
			_watch(0.2)


	## Put to them what they have not been asked yet, one thing after another.
	func _put() -> void:
		while not done and not _ours.is_empty() and not state.get("waiting", false):
			if state.get("over", false):
				# they had done with one, and are spoken to again
				world.talk_close()
				_open(true)
			_last = _ours[0]
			_ours.remove_at(0)
			_take(world.talk_type(_last))


	## What has come of it: what they say, and what they do.
	func _take(d: Dictionary) -> void:
		if d.is_empty():
			end()
			return
		var calm: bool = not state.get("hostile", false)
		state = d
		_due = 0.0
		if _loose:
			world.hold(who, false)
		if d["hostile"] and calm and _told == 0:
			_told = 1  # nobody says good day to an insult
		var s := ""
		for l: Dictionary in d["said"].slice(_told):
			if not l["me"]:
				s += (" " if s != "" else "") + String(l["text"])
		_told = d["said"].size()
		if s != "":
			_theirs.append(s)
		_speak()
		if d.has("say"):
			game.hud.toast(d["say"], "word", "toolbox")
		if d.has("paid"):
			game.hud.toast("%.0f coins change hands." % d["paid"], "word", "coin")
		if d.has("stow"):
			game.player.put_away(d["stow"])
		if d["hostile"] and calm and not d["over"]:
			game.hud.toast("They mean to hurt you. Talk them round, or get ready.", "harm", "foes")
		for o: Dictionary in world.offers(who):
			if not o["id"] in _offers:
				_offers.append(o["id"])
				game.hud.toast("%s. Talk to them (%s) to say yes or no." % [o["text"], Prefs.hint("use")], "gift", "coin")
		if d.has("rent"):
			_go("sleep", {"rent": true})
			return
		_shop = _shop or d.has("trade")
		if _shop and not d["waiting"]:
			_shop = false
			_trade()


	## They say the next thing, as anybody says anything: over their head, in their voice, and
	## written out at the left.
	func _speak() -> void:
		if _mouth > 0.0 or _theirs.is_empty():
			return
		var s := _theirs[0]
		_theirs.remove_at(0)
		var secs := 0.9 + s.length() * 0.052  # (as `speak` in `sense.rs` has it)
		_mouth = secs if _theirs.is_empty() else minf(secs, 1.4)  # with more to say, they hurry
		_quiet = 0.0
		var name_ := _name()
		game.fx.take([{"kind": "say", "who": who, "to": 1, "name": name_, "text": s, "secs": secs, "loud": 0.8, "at": world.head_of(who)}])
		if not Prefs.v["subtitles"]:
			# whoever has that switched off still wants to read what they have asked for
			game.hud.notes.hear(name_, s, 1)


	func _name() -> String:
		var p: Dictionary = world.person(who)
		return p.get("given" if state.get("known", 0.0) > 0.05 else "role", "Somebody")


	## They want to see what one has, or show what they have. That is done face to face.
	func _trade() -> void:
		if not line and _gap() > 4.0:
			return
		var w := _last.to_lower()
		var gift := GIFTS.any(func(k): return k in w) and not DEALS.any(func(k): return k in w)
		var g := game
		_go("meet", {"id": who} if gift else {"id": who, "trade": true})
		if gift and g.screen != null and g.screen.has_method("_counter_open"):
			g.screen._counter_open("gift")


	func _go(n: String, o: Dictionary) -> void:
		var g := game
		end()
		if g.busy() and String(g.screen.name) == "say":
			g.shut(g.screen)
		if not g.busy():
			g.open(n, o)


	## Their legs are their own again, though it is not over.
	func _free() -> void:
		_loose = true
		world.hold(who, false)


	func _gap() -> float:
		var h: Vector3 = world.head_of(who)
		return INF if h == Vector3.ZERO else h.distance_to(world.player_spot() + Vector3(0, 1.6, 0))


	## Are they still there, and is there still something to wait for?
	func _watch(dt: float) -> void:
		_react = world.inner(who).get("react", _react)
		if _react != "Held" and not _loose:
			_free()
		var me: Dictionary = game.hud.me
		var angry: bool = state.get("hostile", false)
		var led: bool = not line and world.chained() == who
		var able := "Talk" in world.verbs_for(who)
		if not able or _gap() > (LEASH if led else FAR) or _due > LONGEST or not me.get("alive", true) or not me.get("awake", true):
			_lost = true
			_ours.clear()
			_theirs.clear()
			if not able and not world.person(who).get("alive", false):
				end()
				return
		elif thinking() or (_mouth > 0.0 and not led):
			return
		elif line and not state.get("over", false) and (angry or not _loose) and _quiet < (PATIENCE * 0.5 if angry else PATIENCE):
			return
		# whoever is running for their life, or lies on the ground, is left to it: being let go of,
		# they would forget why
		_late += dt
		if angry or not _react in ASTIR or _late > 30.0:
			end()
