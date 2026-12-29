extends Node
## Keeps the picture moving on whatever it runs on (the switch "smooth" in the settings). When pictures come too slowly for a while,
## what is missed least goes first; when there has been room for a good while, whatever went last comes back. What the player has
## chosen is the most there ever is: `Prefs` is not touched, and `now` says what holds at the moment.

## What goes, one after another: where the graphics card cannot keep up, and where the processor cannot.
## (Fewer dots help most and are seen most, so they come after what is hardly missed.)
const CARD := [["finery", 1.0], ["shadows", 48.0], ["view", 7.0], ["scale", 0.85], ["finery", 0.0], ["scale", 0.7], ["view", 6.0], ["scale", 0.5]]
const HEAD := [["works", 0.5], ["folk", 70.0], ["view", 7.0], ["shadows", 48.0], ["view", 5.0], ["folk", 35.0]]
const NAMES := {"finery": "finery", "scale": "sharpness", "shadows": "shadows", "view": "distance", "folk": "people", "works": "machines far off"}
## So many seconds are looked at together.
const LOOK := 1.5

var game: Node
var went := []  # what has been taken away: 0 of the card's, 1 of the processor's
var _t := -6.0
var _n := 0
var _card := 0.0
var _head := 0.0
var _from := 0  # when the picture that is being made was begun
var _last := 0
var _slow := 0
var _room := 0.0
var _patience := 25.0
var _gave := -1000.0  # when something was given back
var _chosen := {}
var _below = null  # what was gone from the street, while one looks down on it from above


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	_chosen = _choices()
	Prefs.changed.connect(_heard)
	# (from the first script to the last word to the card: that is what the processor has to do for it)
	get_tree().process_frame.connect(func() -> void: _from = Time.get_ticks_usec())
	RenderingServer.frame_pre_draw.connect(_drawn)


func _choices() -> Dictionary:
	var v := {"smooth": Prefs.v["smooth"]}
	for k: String in NAMES:
		v[k] = Prefs.v.get(k, 1.0)
	return v


## Somebody has chosen something. If it is one of these, it holds from now on, whatever has been found out before.
func _heard() -> void:
	_again(1.0)
	var v := _choices()
	if v != _chosen:
		_chosen = v
		went.clear()
		if _below != null:
			_below = []
		_patience = 25.0
		_gave = -1000.0


## What holds now of a choice the player has made. (How much goes on in a great hall of the works nobody chooses: all of it, 1.)
func now(k: String) -> float:
	var v := float(Prefs.v.get(k, 1.0))
	if watching() and not (_below != null and k == "folk"):
		for i in 2:
			for s: Array in [CARD, HEAD][i].slice(0, went.count(i)):
				if s[0] == k:
					v = minf(v, s[1])
	return v


func watching() -> bool:
	return Prefs.v["smooth"] and not Prefs.quiet


## In a few words, what has been taken away for the time being.
func word() -> String:
	var v := []
	for k: String in NAMES:
		if now(k) < float(Prefs.v.get(k, 1.0)):
			v.append(NAMES[k])
	return "" if v.is_empty() else "Just now with less: %s" % ", ".join(v)


func _again(wait: float) -> void:
	_t = -wait
	_n = 0
	_card = 0.0
	_head = 0.0


func _drawn() -> void:
	if _t >= 0.0 and _from > 0:
		_head += (Time.get_ticks_usec() - _from) / 1000.0 + RenderingServer.viewport_get_measured_render_time_cpu(get_viewport().get_viewport_rid())


func _process(_dt: float) -> void:
	var at := Time.get_ticks_usec()
	var took := (at - _last) / 1e6
	_last = at
	if not watching() or not game.playing:
		_again(6.0)
		return
	# (the overseer's view is another picture: what has to go from that one is given back to the street when one comes down)
	var above: bool = game.player.hovering
	if above != (_below != null):
		if above:
			_below = went.duplicate()
		else:
			went = _below
			_below = null
		_tell()
	# (any other page over the picture says nothing about the picture)
	if game.busy() and game.screen.name != &"admin" or not get_window().has_focus() or took > 1.0:
		_again(1.0)
		return
	var vp := get_viewport().get_viewport_rid()
	RenderingServer.viewport_set_measure_render_time(vp, true)
	_t += took
	if _t < 0.0:
		return
	_n += 1
	_card += RenderingServer.viewport_get_measured_render_time_gpu(vp)
	if _t < LOOK:
		return
	look_at(_t * 1000.0 / _n, _card / _n, _head / _n, at / 1e6)


## Pictures have come every `ms` milliseconds; the card has been at work for `card` of them, and the processor for `head`.
func look_at(ms: float, card: float, head: float, clock: float) -> void:
	_again(0.0)
	# (a screen that does not say how fast it is does sixty)
	var hz := DisplayServer.screen_get_refresh_rate()
	var goal := 1000.0 / (clampf(hz, 30.0, 60.0) if hz > 0.0 else 60.0)
	# (if neither of them has much to do, somebody else holds the pictures back, and to take something away would be for nothing.
	# There are cards that do not say what they do)
	if ms > goal * 1.18 and (card <= 0.0 or maxf(card, head) > goal * 0.7):
		_room = 0.0
		_slow += 1
		if _slow < 2:
			return
		_slow = 0
		# what has just come back was too much: that is not tried again for a long time
		var again := clock - _gave < 60.0
		if again:
			_patience = minf(_patience * 3.0, 900.0)
		for i in 2 if ms > goal * 2.2 else 1:
			_take(1 if head > goal * 0.7 and head > card else 0, again)
	elif ms < goal * 1.08 and _spare(card, head, goal) >= 0:
		_slow = 0
		_room += LOOK
		if _room > _patience:
			_room = 0.0
			_gave = clock
			went.remove_at(_spare(card, head, goal))
			_tell()
	else:
		_slow = 0
		_room = 0.0


## Which of the things that have gone there is room for again, the last one first.
func _spare(card: float, head: float, goal: float) -> int:
	for k in range(went.size() - 1, -1, -1):
		if card < goal * 0.45 if went[k] == 0 else head < goal * 0.5:
			return k
	return -1


## (What helps the card does nothing for the processor; the other way about some of it does.)
func _take(which: int, again: bool) -> void:
	for i: int in ([0, 1] if which == 0 else [1]):
		var steps: Array = [CARD, HEAD][i]
		while went.count(i) < steps.size():
			var s: Array = steps[went.count(i)]
			# (what the player does without already is no help; and from above it is the people one has come to look at)
			# (and what goes on in a great hall costs nothing where there is none)
			var less: bool = now(s[0]) > s[1] and not (_below != null and s[0] == "folk") and not (s[0] == "works" and not game.world.in_a_great_hall())
			if again:
				went.push_front(i)
			else:
				went.append(i)
			if less:
				_tell()
				return


func _tell() -> void:
	_again(1.5)
	game.prefer()
