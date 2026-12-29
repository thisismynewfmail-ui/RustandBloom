import sys
base=sys.argv[1]
def edit(p, reps):
    p=base+'/'+p
    s=open(p).read()
    for a,b in reps:
        assert s.count(a)==1,(p,s.count(a),a)
        s=s.replace(a,b)
    open(p,'w').write(s)
edit('godot/scripts/ui/works_page.gd',[
('''var _stick := Vector2.ZERO
var _stick_t := 0.0
''','''var _stick := Vector2.ZERO
var _stick_t := 0.0
var _roller := 0.0  # how far over the other stick is
'''),
('''			JOY_AXIS_LEFT_X: _stick.x = e.axis_value
			JOY_AXIS_LEFT_Y: _stick.y = e.axis_value


func _by_stick(dt: float) -> void:
	_stick_t -= dt
	if _stick.length() < 0.55:
		_stick_t = 0.0
		return
	if _stick_t > 0.0:
		return
	_stick_t = 0.24
	_steer(Vector2(signf(_stick.x), 0) if absf(_stick.x) > absf(_stick.y) else Vector2(0, signf(_stick.y)))
''','''			JOY_AXIS_LEFT_X: _stick.x = e.axis_value
			JOY_AXIS_LEFT_Y: _stick.y = e.axis_value
			JOY_AXIS_RIGHT_Y: _roller = e.axis_value


func _by_stick(dt: float) -> void:
	_stick_t -= dt
	if _stick.length() < 0.55 and absf(_roller) < 0.55:
		_stick_t = 0.0
		return
	if _stick_t > 0.0:
		return
	_stick_t = 0.24
	if absf(_roller) >= 0.55:
		_stick_t = 0.12
		var k := _list_at(_at())
		if k != "":
			_rolls[k] = clampi(int(_rolls.get(k, 0)) + int(signf(_roller)), 0, int(_ends[k][1]))
		return
	_steer(Vector2(signf(_stick.x), 0) if absf(_stick.x) > absf(_stick.y) else Vector2(0, signf(_stick.y)))


## Where the pointer is, whoever has put it there.
func _at() -> Vector2:
	return pointer if _by_keys and pointer != Vector2.INF else get_local_mouse_position()


## The list that lies under a point; nothing, if there is none.
func _list_at(p: Vector2) -> String:
	for i in range(_hot.size() - 1, -1, -1):
		if String(_hot[i][1]).begins_with("roll:") and _hot[i][0].has_point(p):
			return String(_hot[i][1]).substr(5)
	return ""


## From one thing to the next, as everywhere; and where there is no more to be seen of a list than that it rolls on, as long as there is more of it.
func _steer(way: Vector2) -> void:
	var at := _at()
	var k := _list_at(at)
	if k != "" and way.y != 0.0:
		var r: Rect2 = _hot.filter(func(h): return h[1] == "roll:" + k)[0][0]
		var on := func(h: Array) -> bool: return h[2].is_valid() and r.has_point(h[0].get_center()) and (h[0].get_center() - at).dot(way) > 4.0 and not h[0].has_point(at)
		var to: int = int(_ends[k][0]) + int(way.y)
		if not _hot.any(on) and to >= 0 and to <= int(_ends[k][1]):
			_by_keys = true
			pointer = at
			_rolls[k] = to
			game.sound("tick", 0.25)
			return
	super(way)
'''),
])
edit('godot/scripts/ui/works_desk.gd',[
('''	hot("dial", Rect2(k - Vector2(52, 52), Vector2(104, 104)), Callable(), "How one goes about it. Drag it, or roll it")
''','''	# (whoever has no mouse turns it a notch further every time)
	hot("dial", Rect2(k - Vector2(52, 52), Vector2(104, 104)), _leaf_by.bind(1) if _by_keys else Callable(), "How one goes about it. Drag it, or roll it")
'''),
('''static func _secs(t: float) -> String:
''','''## A notch further, and from the last one back to the first: with the shoulders of a pad, or by pressing it.
func _leaf_by(i: int) -> void:
	slow = posmod(roundi(slow * 4.0) + i, 5) / 4.0
	game.sound("tick", 0.4)


static func _secs(t: float) -> String:
'''),
])
edit('godot/scripts/ui/works_tally.gd',[
('''	field("who", Rect2(r.position.x, y, r.size.x - 98.0, 36.0), words, func(t: String): words = t, ''','''	# (whoever has only keys goes to it like to anything else, writes, and goes on from there with the arrows)
	hot("line", Rect2(r.position.x, y, r.size.x - 98.0, 36.0), func(): write_in("who"))
	field("who", Rect2(r.position.x, y, r.size.x - 98.0, 36.0), words, func(t: String): words = t, '''),
('''func _ask() -> void:
	if _came(''','''func key(e: InputEventKey) -> bool:
	if e.pressed and typing() and e.keycode in [KEY_TAB, KEY_UP, KEY_DOWN]:
		_done_writing()
		return super(e) if e.keycode != KEY_TAB else true
	return super(e)


## The pen is put down, and lies where one has written.
func _done_writing() -> void:
	if not typing():
		return
	var f: LineEdit = _fields["who"]
	f.release_focus()
	_by_keys = true
	pointer = f.position + f.size * 0.5


func _ask() -> void:
	_done_writing()
	if _came('''),
])
