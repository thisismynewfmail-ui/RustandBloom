extends CanvasLayer
## What it is like to be struck, over what one sees: a moment for a blow, longer for whatever goes on. Under everything
## that has to be read. (What the body makes of it afterwards, blood and pain and cold, is `senses.gdshader`.)

const How := preload("res://scripts/blaze_mixes.gd").How
## How much of each is left after a second.
const LEFT := {"current": 0.10, "fire": 0.12, "frost": 0.30, "sour": 0.35, "blast": 0.05, "sonic": 0.09, "venom": 0.40, "knock": 0.004}

var game: Node
var _over := ColorRect.new()
var _mat := ShaderMaterial.new()
var _v := {}
var _from := Vector2.ZERO
var _clock := 0.0


func _ready() -> void:
	layer = 1
	_mat.shader = load("res://shaders/harm.gdshader")
	_over.material = _mat
	_over.set_anchors_preset(Control.PRESET_FULL_RECT)
	_over.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_over.visible = false
	add_child(_over)
	for k in LEFT:
		_v[k] = 0.0


func _more(k: String, v: float) -> void:
	_v[k] = clampf(maxf(_v[k], v), 0.0, 1.0)


## `e`: how, how hard, and which part of one (`Event::Hurt`).
func hurt(e: Dictionary) -> void:
	var f: float = e["force"]
	match int(e["how"]):
		How.SHOCK: _more("current", 0.62 + 0.5 * f)
		How.FIRE: _more("fire", 0.5 + 0.6 * f)
		How.COLD: _more("frost", 0.5 + 0.6 * f)
		How.ACID: _more("sour", 0.5 + 0.6 * f)
		How.TOXIN: _more("venom", 0.5 + 0.5 * f)
		How.SONIC: _more("sonic", 0.55 + 0.6 * f)
		How.BLAST: _more("blast", 0.75 + 0.4 * f)
		How.FORCE:
			_more("blast", 0.45 + 0.3 * f)
			_more("knock", 0.6 + 0.5 * f)
		How.PLASMA, How.BEAM:
			_more("fire", 0.28 + 0.4 * f)
			_more("knock", 0.4 + 0.5 * f)
		_: _more("knock", 0.45 + 0.8 * f)
	var part: String = e.get("part", "")
	_from = Vector2(1 if "right" in part else (-1 if "left" in part else 0), -1 if part in ["head", "neck", "right eye", "left eye"] else (1 if "shin" in part or "foot" in part or "thigh" in part or part == "hips" else 0))
	if _from == Vector2.ZERO:
		_from = Vector2(randf_range(-1, 1), randf_range(-0.6, 0.6))
	_from = _from.normalized()


## Something has gone off close by, 0 far enough .. 1 underfoot.
func shake(k: float) -> void:
	_more("blast", k * k * 0.8)


## For the studio: hold one of them still.
func hold(k: String, v: float, at: float) -> void:
	_v[k] = v
	_clock = at
	_from = Vector2(0.8, -0.6)
	_tell()


func _process(dt: float) -> void:
	if game == null or not game.playing or game.player == null:
		return
	if game.busy() and game.screen.stops:
		return
	_clock += dt
	for k in LEFT:
		_v[k] *= pow(LEFT[k], dt)
	# what has not passed off yet: burning, frozen through, being eaten at, a ringing in the ears
	var w: Vector4 = game.player.hold.get("woe", Vector4.ZERO)
	_more("fire", clampf(w.x * 0.9, 0.0, 0.85))
	_more("frost", clampf(w.y * 0.85, 0.0, 0.85))
	_more("sour", clampf(w.z * 0.8, 0.0, 0.8))
	_more("sonic", clampf((w.w - 0.35) * 0.3, 0.0, 0.2))
	_tell()


func _tell() -> void:
	var on := false
	for k in LEFT:
		if _v[k] < 0.012:
			_v[k] = 0.0
		on = on or _v[k] > 0.0
		if k != "knock":
			_mat.set_shader_parameter(k, _v[k])
	_over.visible = on
	if on:
		_mat.set_shader_parameter("knock", Vector3(_from.x, _from.y, _v["knock"]))
		_mat.set_shader_parameter("clock", fmod(_clock, 256.0))
		_mat.set_shader_parameter("flicker", float(Prefs.v.get("flicker", 1.0)))
