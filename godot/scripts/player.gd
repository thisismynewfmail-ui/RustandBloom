class_name Player
extends Node3D
## Eyes, hands and feet of whoever is at the keyboard. The body itself lives in Rust;
## this decides what it is asked to do.

var game: Node
var world: BloomWorld
var cam := Camera3D.new()
var hand := Node3D.new()
var yaw := 0.0
var pitch := 0.0
var third := 0  # 0 one's own eyes, 1 from behind, 2 face to face
var fly := false  # from the overseer's toolbar: through anything, wherever one looks
var aloft := false  # in creative mode: off the ground, and walls are walls
var alive := false  # is there a body to move yet
var hovering := false  # the eye has left the body for the gardener's
var aimed := {}
var hold := {}
var move := {}
var portrait := SubViewport.new()
var studio := World3D.new()  # where one's double stands for the portrait, and for the bag
var nudge := Vector3.ZERO  # a step one takes while a window has the floor

var _face_cam := Camera3D.new()
var _stride := 0.0
var _lean := Vector2.ZERO
var _raise := 0.0
var _aside := 0.0  # how far from the middle one's face is, in the portrait
var _hop := 1.0  # since the jump key was last pressed
var _kick := 0.0
var _land := 0.0
var _aim_t := 0.0
var _use_t := -1.0
var _again := 0.0
var _turn := 0.0
var _low := false
var _was_ground := true
var _arms: Node3D
var _outline := MeshInstance3D.new()
var _crack := MeshInstance3D.new()
var _crack_mat := ShaderMaterial.new()
var _digging := false
var _sick := 0.0
var _low_hands := 0.0
var _drag := Vector2.ZERO  # how far a chain has pulled the view round
var _pull_t := 0.0  # how long the hauling button has been down


func _ready() -> void:
	process_priority = -10
	add_child(cam)
	cam.near = 0.05
	cam.far = 9000.0
	cam.cull_mask = 1 | 4
	cam.add_child(hand)
	cam.current = true
	# a picture of how one is, and not of where: one's double stands in a room of its own, so
	# that crouching, falling or lying in bed never take it out of the frame
	portrait.size = Vector2i(224, 392)
	portrait.transparent_bg = true
	portrait.world_3d = studio
	portrait.render_target_update_mode = SubViewport.UPDATE_DISABLED
	portrait.msaa_3d = Viewport.MSAA_4X
	portrait.positional_shadow_atlas_size = 0
	add_child(portrait)
	portrait.add_child(_face_cam)
	_face_cam.cull_mask = 2
	_face_cam.fov = 24.0
	_face_cam.near = 0.1
	_face_cam.far = 9.0
	var env := Environment.new()
	env.background_mode = Environment.BG_CLEAR_COLOR
	env.tonemap_mode = Environment.TONE_MAPPER_LINEAR
	_face_cam.environment = env
	# a lamp in front, and the cold light of the screen at one's back
	for l in [[Vector3(-32, 150, 0), Color("fff4e4"), 0.92], [Vector3(-18, -40, 0), Color("28e6b4"), 0.55]]:
		var lamp := DirectionalLight3D.new()
		lamp.rotation_degrees = l[0]
		lamp.light_color = l[1]
		lamp.light_energy = l[2]
		lamp.light_cull_mask = 2
		portrait.add_child(lamp)
	# the edge of whatever one is about to dig
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	for axis in 3:
		for a in [-0.5, 0.5]:
			for b in [-0.5, 0.5]:
				var rod := BoxMesh.new()
				rod.size = Vector3.ONE * 0.014
				rod.size[axis] = 1.018
				var at := Vector3.ZERO
				at[(axis + 1) % 3] = a * 1.004
				at[(axis + 2) % 3] = b * 1.004
				st.append_from(rod, 0, Transform3D(Basis.IDENTITY, at))
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.albedo_color = Color(0.06, 0.04, 0.10)
	_outline.mesh = st.commit()
	_outline.material_override = m
	_outline.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	var box := BoxMesh.new()
	box.size = Vector3.ONE * 1.006
	_crack_mat.shader = load("res://shaders/crack.gdshader")
	_crack.mesh = box
	_crack.material_override = _crack_mat
	_crack.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	for n in [_outline, _crack]:
		n.top_level = true
		n.visible = false
		add_child(n)


## Take on the body the world has made.
func inhabit(w: BloomWorld) -> void:
	world = w
	var rigs: Array = w.player_rigs()
	_arms = rigs[0]
	hand.add_child(rigs[0])
	w.add_child(rigs[1])
	w.add_child(rigs[2])
	portrait.add_child(rigs[3])
	alive = true


func _unhandled_input(e: InputEvent) -> void:
	if not alive or game.busy() or hovering:
		return
	if e is InputEventMouseMotion and Input.mouse_mode == Input.MOUSE_MODE_CAPTURED:
		var k: float = deg_to_rad(0.24) * Prefs.v["sensitivity"] * 1.6 * (0.45 if _raise > 0.5 else 1.0)
		yaw = wrapf(yaw - e.relative.x * k, -PI, PI)
		pitch = clampf(pitch - e.relative.y * k * (-1.0 if Prefs.v["invert"] else 1.0), -1.54, 1.54)
		_lean += e.relative * 0.0011
	elif e is InputEventMouseButton and e.pressed:
		if e.button_index == MOUSE_BUTTON_WHEEL_UP:
			world.belt(posmod(int(game.hud.me.get("slot", 0)) - 1, 9))
			game.hud.me["slot"] = posmod(int(game.hud.me.get("slot", 0)) - 1, 9)
			game.sound("tick", 0.3)
		elif e.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			world.belt(posmod(int(game.hud.me.get("slot", 0)) + 1, 9))
			game.hud.me["slot"] = posmod(int(game.hud.me.get("slot", 0)) + 1, 9)
			game.sound("tick", 0.3)


## Turn to face a point at once.
func look_at_point(p: Vector3) -> void:
	var d := p - cam.global_position
	yaw = atan2(-d.x, -d.z)
	pitch = clampf(atan2(d.y, Vector2(d.x, d.z).length()), -1.5, 1.5)


func look_dir() -> Vector3:
	return Basis.from_euler(Vector3(pitch, yaw, 0)) * Vector3.FORWARD


func _process(dt: float) -> void:
	if not alive:
		return
	dt = minf(dt, 0.1)
	var me: Dictionary = game.hud.me
	var up: bool = me.get("alive", true) and me.get("awake", true)
	var free: bool = not game.busy() and up
	var wish := Vector3.ZERO
	var jump := false
	var run := false
	_hop += dt
	if free and me.get("creative", false) and Input.is_action_just_pressed("jump"):
		if _hop < 0.32:
			_take_off(me)
		_hop = 0.0 if _hop >= 0.32 else 1.0
	if aloft and (not me.get("creative", false) or me.get("chain", "") != "" or not up):
		aloft = false
	if free:
		var i := Input.get_vector("left", "right", "forward", "back")
		wish = Basis(Vector3.UP, yaw) * Vector3(i.x, 0, i.y)
		if fly:
			wish = Basis.from_euler(Vector3(pitch, yaw, 0)) * Vector3(i.x, 0, i.y)
		jump = Input.is_action_pressed("jump") or (Prefs.v["auto_jump"] and wish.length() > 0.5 and move.get("ground", false) and world.ledge(wish))
		run = Input.is_action_pressed("sprint") and i.y < 0.3 and i.length() > 0.2
		if Prefs.v["hold_crouch"]:
			_low = Input.is_action_pressed("crouch")
		elif Input.is_action_just_pressed("crouch"):
			_low = not _low
		if aloft:
			_low = false
			run = Input.is_action_pressed("sprint")
			wish.y = Input.get_axis("crouch", "jump")
	elif up:
		wish = nudge
	var drunk: float = me.get("drunk", 0.0)
	if drunk > 0.2 and wish.length() > 0.1:
		# the road moves about a bit
		wish = wish.rotated(Vector3.UP, sin(Time.get_ticks_msec() * 0.0011) * drunk * 0.8)
	var mode := 2 if _low else (1 if run and me.get("wind", 1.0) > 0.04 else 0)
	if fly or aloft:
		mode = 3 if fly else (5 if run else 4)
	move = world.player_move(dt, wish, jump, mode)
	if move.is_empty():
		return
	if aloft and wish.y < 0.0 and move.get("ground", false):
		aloft = false
	_feel(dt, me)
	if not hovering:
		_place_camera(dt, me)
	hold = world.player_frame(dt, _raise, third > 0 or hovering)
	_dress(dt)
	world.player_palm(cam.global_transform, hand.transform, third > 0 or hovering)
	world.player_tell(-cam.global_basis.z if third == 0 else look_dir(), hold.get("raised", false) or (hold.get("gun", false)), game.busy() and game.screen.stops)
	_aim_t -= dt
	if _aim_t <= 0.0 and free:
		_aim_t = 0.05
		aimed = world.aim(4.6)
	if move.get("held", false) and up:
		# something has you off the ground
		game.hud.mode = "%s to struggle" % Prefs.hint("jump")
		if Input.is_action_just_pressed("jump") or Input.is_action_just_pressed("attack"):
			game.sound("thud", 0.6)
			_land = 0.05
			if world.struggle():
				game.hud.mode = ""
	elif game.hud.mode != "":
		game.hud.mode = ""
	# (with the pointer lent to one, a press is meant for the page)
	if free and not Input.is_action_pressed("pointer"):
		_hands(dt)
	else:
		_stop_digging()
		_pull_t = 0.0
		world.reel(false)
	_mark()
	game.hud.aim = aimed if free else {}
	game.hud.hold = hold
	game.hud.scoped = _raise > 0.8
	game.hud.compass = -yaw


## Off the ground, or back to it: the jump key, twice in a row.
func _take_off(me: Dictionary) -> void:
	if not aloft and me.get("chain", "") != "":
		game.hud.toast("Not with %s on the other end of the chain." % me["chain"], "warn", "chained")
		return
	aloft = not aloft
	game.sound("swish", 0.35)


## Step, landing and breath, as felt through the head.
func _feel(dt: float, me: Dictionary) -> void:
	var speed: float = move["speed"]
	if move["ground"]:
		_stride += dt * speed * (1.9 if speed > 4.0 else 2.35)
	if move["fell"] > 2.5:
		_land = minf(move["fell"] * 0.018, 0.30)
		game.sound(move["floor"] + "_step", clampf(move["fell"] * 0.1, 0.3, 1.0))
	_was_ground = move["ground"]
	_land = lerpf(_land, 0.0, 1.0 - exp(-dt * 8.0))
	if move["step"]:
		game.sound(move["floor"] + "_step", 0.22 if move["crouch"] else (0.75 if speed > 4.0 else 0.45))
	var sick: float = me.get("nausea", 0.0) + me.get("drunk", 0.0) * 0.5
	_sick = lerpf(_sick, sick, 1.0 - exp(-dt))


func _place_camera(dt: float, me: Dictionary) -> void:
	var k: float = Prefs.v["bob"] * clampf(move["speed"] / 3.0, 0.0, 1.4) * (1.0 if move["ground"] else 0.0)
	var b := Vector3(cos(_stride) * 0.022 * k, -absf(sin(_stride)) * 0.036 * k, 0)
	var eye: Vector3 = move["eye"] + Basis(Vector3.UP, yaw) * b - Vector3(0, _land, 0)
	var t := Time.get_ticks_msec() * 0.001
	var roll := sin(t * 0.8) * _sick * 0.10 + sin(_stride) * 0.004 * k
	var shake: float = me.get("shock", 0.0) * 0.05
	# somebody leaning on the other end of a chain turns one's shoulders, and jerks one's head
	var pull: Vector4 = world.chain_pull()
	var side := Vector3(pull.x, pull.y, pull.z) * Basis(Vector3.UP, yaw)
	_drag = _drag.lerp(Vector2(side.x, side.y + 0.35) * pull.w, 1.0 - exp(-dt * 14.0))
	shake += pull.w * pull.w * 0.006
	_kick = lerpf(_kick, hold.get("kick", 0.0), 1.0 - exp(-dt * 30.0))
	var rot := Vector3(pitch + _kick + sin(t * 1.1) * _sick * 0.04 + _drag.y * 0.035 + randf_range(-shake, shake), yaw + sin(t * 0.7) * _sick * 0.05 - _drag.x * 0.05 + randf_range(-shake, shake), roll - _drag.x * 0.05)
	if not me.get("alive", true):
		eye = move["pos"] + Vector3(0, 0.35, 0)
		rot = Vector3(-0.1, yaw, 1.2)
	cam.basis = Basis.from_euler(rot)
	cam.cull_mask = 1 | 4 | (2 if third > 0 else 0)
	if third == 0:
		cam.position = eye
	else:
		var d := cam.basis.z * (2.9 if third == 1 else -2.4) + Vector3(0, 0.15, 0)
		if third == 2:
			cam.basis = Basis.looking_at(d.normalized() * Vector3(1, 1, 1) * -1.0)
		var far: float = world.clear_to(eye, d.normalized(), d.length())
		cam.position = eye + d.normalized() * maxf(far - 0.2, 0.2)
	var gun: bool = hold.get("gun", false)
	var want := 1.0 if gun and not game.busy() and Input.is_action_pressed("alt") else 0.0
	_raise = lerpf(_raise, want, 1.0 - exp(-dt * 12.0))
	var fov: float = Prefs.v["fov"]
	fov += clampf((move["speed"] - 3.6) * 3.2, 0.0, 7.0)
	cam.fov = lerpf(cam.fov, lerpf(fov, fov * 0.62, _raise), 1.0 - exp(-dt * 12.0))
	world.face(-cam.global_basis.z)
	if world.sky:
		cam.attributes = null


## Hang the arms below the eye, and let them lag a little behind it.
func _dress(dt: float) -> void:
	_lean = _lean.lerp(Vector2.ZERO, 1.0 - exp(-dt * 9.0)).limit_length(0.09)
	var h: float = hold.get("eye", 1.55)
	var k: float = Prefs.v["bob"] * clampf(move["speed"] / 3.0, 0.0, 1.3)
	var s: Vector2 = _lean if Prefs.v["sway"] else Vector2.ZERO
	var at := Vector3(-s.x * 0.5 + cos(_stride) * 0.010 * k, -h - 0.02 + s.y * 0.5 - absf(sin(_stride)) * 0.012 * k - _land * 0.2, -0.05)
	at = at.lerp(Vector3(0, -h + 0.015, 0.02), _raise)
	_low_hands = lerpf(_low_hands, 1.0 if game.busy() else 0.0, 1.0 - exp(-dt * 9.0))
	at.y -= _low_hands * 0.55
	hand.position = at
	hand.rotation = Vector3(s.y * 0.9, -s.x * 0.9, -s.x * 0.6)
	hand.visible = third == 0 and not hovering and not fly and game.hud.me.get("alive", true)
	if hold.has("bust"):
		# always the same picture: from the top of the hat to the waist, with the face in the
		# middle of it, whichever leg one is standing on
		var b: Vector2 = hold["bust"]
		var span := (b.x - b.y) * 1.10
		_aside = lerpf(_aside, float(hold.get("aside", 0.0)), 1.0 - exp(-dt * 6.0))
		var mid := Vector3(_aside, (b.x + b.y) * 0.5, 0)
		var d := span * 0.5 / tan(deg_to_rad(_face_cam.fov * 0.5))
		_face_cam.global_transform = Transform3D(Basis.IDENTITY, mid + Vector3(sin(0.2) * d, 0.02 * d, -cos(0.2) * d)).looking_at(mid, Vector3.UP)
		if Engine.get_process_frames() % 2 == 0:
			portrait.render_target_update_mode = SubViewport.UPDATE_ONCE
	game.hud.spread = clampf(move["speed"] * 0.25 + hold.get("kick", 0.0) * 20.0, 0.0, 2.5) * (1.0 - _raise * 0.7)


func _hands(dt: float) -> void:
	for i in 9:
		if Input.is_action_just_pressed("slot%d" % (i + 1)):
			world.belt(i)
			game.hud.me["slot"] = i
			game.sound("tick", 0.3)
	var kind: String = aimed.get("kind", "none")
	var verbs: PackedStringArray = aimed.get("verbs", PackedStringArray())
	# a tap does the obvious thing; people get a menu of their own
	if Input.is_action_just_pressed("use"):
		if kind == "person" and aimed["dist"] < 3.4:
			game.meet(aimed["id"])
		elif verbs.size() > 0:
			game.outcome(world.act(0))
	if Input.is_action_just_pressed("other") and verbs.size() > 1:
		if kind == "person":
			game.meet(aimed["id"])
		else:
			game.outcome(world.act(1))
	var collar := _holds("NPC collar")
	if Input.is_action_just_pressed("drop"):
		if collar and _tied():
			# the end of a chain is let go of, not thrown away
			var s: String = world.chain_grip()
			if s != "":
				game.hud.toast(s, "word", "chained")
				game.sound("chain", 0.6)
		else:
			world.throw(Input.is_key_pressed(KEY_CTRL))
			game.sound("swish", 0.4)
	if Input.is_action_just_pressed("shape"):
		if hold.get("gun", false):
			reload()
		else:
			_form += -1 if Input.is_key_pressed(KEY_SHIFT) else 1
			world.set_form(_form)
			game.sound("tick", 0.4)
	if Input.is_action_just_pressed("turn"):
		_turn += PI * 0.25
	# a chain in the hand: a tap jerks it, held down it is hauled in
	var led: int = world.chained() if collar else 0
	if led > 0:
		_stop_digging()
		if Input.is_action_pressed("attack"):
			_pull_t += dt
			world.reel(_pull_t > 0.22)
		else:
			if Input.is_action_just_released("attack") and _pull_t < 0.22:
				world.tug()
				_land = 0.03
			_pull_t = 0.0
			world.reel(false)
		if Input.is_action_just_pressed("alt"):
			_collar(kind)
		return
	_pull_t = 0.0
	world.reel(false)
	# left hand: break or strike
	var arm: bool = hold.get("gun", false) or kind in ["person", "beast"] or _weapon()
	if arm and Input.is_action_pressed("attack"):
		_stop_digging()
		if world.attack(_raise > 0.5) >= 0.0 and hold.get("gun", false):
			game.fx.flash(cam.global_transform * Vector3(0.12, -0.12, -0.9))
	elif Input.is_action_pressed("attack"):
		if kind == "block":
			var d: float = world.dig(dt)
			game.hud.dig = d if d >= 0.0 else -1.0
			if d >= 1.0:
				game.hud.dig = -1.0
				_aim_t = 0.0
			elif d >= 0.0:
				_digging = true
				_again -= dt
				_crack_mat.set_shader_parameter("done", d)
				if _again <= 0.0:
					_again = 0.27
					game.sound("dig", 0.5)
		else:
			_stop_digging()
			if Input.is_action_just_pressed("attack"):
				world.attack(false)
	else:
		_stop_digging()
	# right hand: put, sow, eat
	if collar:
		if Input.is_action_just_pressed("alt"):
			_collar(kind)
	elif not hold.get("gun", false):
		_use_t -= dt
		if Input.is_action_just_pressed("alt") or (Input.is_action_pressed("alt") and _use_t <= 0.0 and _use_t > -5.0):
			_use_t = 0.24
			game.outcome(world.place(yaw + _turn))
			_aim_t = 0.0
		elif Input.is_action_just_released("alt"):
			_use_t = -9.0


## Fill the magazine, if there is anything to fill it with.
func reload() -> void:
	var secs: float = world.reload()
	if secs < 0.0:
		game.sound("click", 0.5)
	else:
		game.hud.loading(secs)


## Round a neck, or off it again: once for each press, never by holding on.
func _collar(kind: String) -> void:
	if kind != "person" or aimed.get("dist", 9.0) > 3.4:
		if _tied():
			game.outcome({"say": world.chain_grip()} if world.chained() == 0 else {})
		else:
			game.hud.toast("It wants a neck to go round. Come up close to somebody.", "warn", "chained")
		return
	var d: Dictionary = world.place(0.0)
	game.outcome(d)
	_aim_t = 0.0


## What is in the slot that is chosen?
func _held() -> Dictionary:
	var b: Array = game.hud.me.get("belt", [])
	var s = b[int(game.hud.me.get("slot", 0))] if b.size() == 9 else null
	return s if s is Dictionary else {}


func _holds(n: String) -> bool:
	return _held().get("name", "") == n


## Is there somebody on the collar that is in the hand?
func _tied() -> bool:
	return _held().get("locked", false)


var _form := 0


func _weapon() -> bool:
	return _held().get("kind", "") == "weapon"


func _stop_digging() -> void:
	if _digging:
		_digging = false
		world.dig_stop()
	game.hud.dig = -1.0


func _mark() -> void:
	var on: bool = aimed.get("kind", "") == "block" and not game.busy() and not hold.get("raised", false) and third < 2
	# (what can be used has corners of light round it, and wants no box as well)
	_outline.visible = on and not Hud.framed(aimed)
	_crack.visible = on and _digging
	if on:
		var c: Vector3i = aimed["cell"]
		_outline.global_position = Vector3(c) + Vector3.ONE * 0.5
		_crack.global_position = _outline.global_position
