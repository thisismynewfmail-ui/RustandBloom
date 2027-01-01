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
var away := false  # one looks out of somebody else (`ui/eyes.gd`), and one's own body stands where it was left
var aimed := {}
var hold := {}
var move := {}
var portrait := SubViewport.new()
var studio := World3D.new()  # where one's double stands for the portrait, and for the bag
var nudge := Vector3.ZERO  # a step one takes while a window has the floor

## One's own arms are seen through a longer lens (`ARM_LENS` in `play.rs`)
const LENS := 1.45

var _face_cam := Camera3D.new()
var _stride := 0.0
var _lean := Vector2.ZERO
var _raise := 0.0  # how nearly one's eye is at the sights
var _trig := {}  # what the weapon in the hand said last (`trigger.rs`); empty without one
var _load := false  # it is to be loaded, or cleared
var _load_t := 0.0  # how long the key for that has been down
var _stowed := -1  # the place on the belt of the one that was put away
var _aside := 0.0  # how far from the middle one's face is, in the portrait
var _hop := 1.0  # since the jump key was last pressed
var _kick := 0.0
var _land := 0.0
var _aim_t := 0.0
var _use_t := -1.0
var _again := 0.0
var _blow_t := 0.0  # for how long what a weapon has done to a wall is still shown
var _down_t := 0.0  # how long the button for blows has been down,
var _taken := false  # and whether the first of them was what the thing is there for
var _turn := 0.0
var _low := false
var _was_ground := true
var _arms: Node3D
var _own := []  # one's own body, as it stands in the world
var _outline := MeshInstance3D.new()
var _crack := MeshInstance3D.new()
var _crack_mat := ShaderMaterial.new()
var _digging := false
var _booted := false  # the button is still down that something was kicked with
var _framed := 0  # which block the edges are drawn for,
var _cracked := 0  # and which thing the cracks are in
var _sick := 0.0
var _low_hands := 0.0
var _drag := Vector2.ZERO  # how far a chain has pulled the view round
var _pull_t := 0.0  # how long the hauling button has been down
var ride := {}  # what one sits in or walks in front of; empty on foot
var _heading := 0.0  # which way it pointed a frame ago
var _eyes := 0  # what one looked through before getting on
var _ways := 0.0  # seconds left in which to be told what the keys are
var _still_t := 0.0  # since the mouse was last moved
var _bump := Vector3.ZERO  # what the springs let through
var _bump_v := Vector3.ZERO
var _pace := Vector3.ZERO
var _far := 0.0  # how far back the eye behind has got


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
	# the edges of the block one is about to dig, and the cracks in whatever is being worked at (`_mark`)
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.albedo_color = Color(0.06, 0.04, 0.10)
	_outline.material_override = m
	_outline.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_crack_mat.shader = load("res://shaders/crack.gdshader")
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
	w.add_child(rigs[4])
	portrait.add_child(rigs[3])
	_own = [rigs[1], rigs[2], rigs[4]]
	alive = true


## One goes to look out of somebody else. Nothing that one was about goes on, and nobody sees one stand there.
func leave_oneself() -> void:
	_stop_digging()
	world.reel(false)
	away = true
	hovering = true
	aimed = {}
	game.hud.aim = {}
	game.hud.mode = ""
	hand.visible = false
	_outline.visible = false
	_crack.visible = false
	for r: Node3D in _own:
		r.visible = false


## And is back behind one's own eyes: `home` is where that is, and which way one looks.
func be_oneself(home: Dictionary) -> void:
	away = false
	hovering = false
	cam.cull_mask = 1 | 4
	for r: Node3D in _own:
		r.visible = true
	if home.has("yaw"):
		yaw = home["yaw"]


func _unhandled_input(e: InputEvent) -> void:
	if not alive or game.busy() or hovering:
		return
	if e is InputEventMouseMotion and Input.mouse_mode == Input.MOUSE_MODE_CAPTURED:
		var k: float = deg_to_rad(0.24) * Prefs.v["sensitivity"] * 1.6 * (0.45 / maxf(_trig.get("glass", 1.0) * 0.6, 1.0) if _raise > 0.5 else 1.0)
		yaw = wrapf(yaw - e.relative.x * k, -PI, PI)
		pitch = clampf(pitch - e.relative.y * k * (-1.0 if Prefs.v["invert"] else 1.0), -1.54, 1.54)
		_lean += e.relative * 0.0011
		_still_t = 0.0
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
	world.carry_on(dt)
	if away:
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
	if aloft and (not me.get("creative", false) or me.get("chain", "") != "" or not up or not ride.is_empty()):
		aloft = false
	if not ride.is_empty():
		_drive(dt, free)
	elif free:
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
	yaw += move.get("swing", 0.0) # (on a roundabout one looks where it is going)
	if aloft and wish.y < 0.0 and move.get("ground", false):
		aloft = false
	_aboard(dt)
	_ways = maxf(_ways - dt, 0.0) if not ride.is_empty() else 0.0
	_feel(dt, me)
	if not hovering:
		_place_camera(dt, me)
	hold = world.player_frame(dt, _raise, third > 0 or hovering)
	_dress(dt)
	world.player_palm(cam.global_transform, hand.transform, third > 0 or hovering)
	world.player_tell(-cam.global_basis.z if third == 0 else look_dir(), hold.get("arm", false) or hold.get("raised", false), game.busy() and game.screen.stops)
	_aim_t -= dt
	if _aim_t <= 0.0 and free:
		_aim_t = 0.05
		aimed = world.aim(4.6)
		if not ride.is_empty() and aimed.get("kind", "") != "person":
			aimed = {}
	if move.get("held", false) and up:
		# something has you off the ground
		game.hud.mode = "%s %s" % [Prefs.hint("jump"), move.get("word", "to struggle")]
		if Input.is_action_just_pressed("jump") or Input.is_action_just_pressed("attack"):
			game.sound("thud", 0.6)
			_land = 0.05
			if world.struggle():
				game.hud.mode = ""
	elif game.hud.mode != "":
		game.hud.mode = ""
	# (with the pointer lent to one, a press is meant for the page)
	var lent := Input.is_action_pressed("pointer")
	if free and not lent and not ride.is_empty():
		_seated()
		_wield(dt, false, false)
	elif free and not lent:
		_hands(dt)
	else:
		_stop_digging()
		_pull_t = 0.0
		world.reel(false)
		if not game.busy() or not game.screen.stops:
			# (whatever one is doing with a weapon goes on meanwhile: loading it, or putting it away)
			_wield(dt, false, false)
	_mark()
	game.hud.aim = aimed if free else {}
	game.hud.hold = hold
	game.hud.scoped = _raise > 0.8
	game.hud.arms.eye(_trig if _raise > 0.86 else {})
	game.hud.compass = -yaw


## Off the ground, or back to it: the jump key, twice in a row.
func _take_off(me: Dictionary) -> void:
	if not aloft and me.get("chain", "") != "":
		game.hud.toast("Not with %s on the other end of the chain." % me["chain"], "warn", "chained")
		return
	aloft = not aloft
	game.sound("swish", 0.35)


# ------------------------------------------------------------- in the saddle, on the box, at the oars

## Getting on and off changes what one looks through, and which way is ahead.
func _aboard(dt: float) -> void:
	var was: bool = not ride.is_empty()
	ride = world.aboard() if move.get("riding", false) else {}
	var on: bool = not ride.is_empty()
	if on and not was:
		_eyes = third
		_low = false
		_heading = move["yaw"]
		_stop_digging()
		yaw = move["yaw"]
		pitch = -0.05
		_still_t = 9.0
		_ways = 9.0
		_far = 0.0
		_pace = move["vel"]
		_bump = Vector3.ZERO
		_bump_v = Vector3.ZERO
	elif was and not on:
		third = _eyes
	if not on:
		return
	# the world goes by outside, and one's head stays where it is in here
	yaw = wrapf(yaw + wrapf(move["yaw"] - _heading, -PI, PI), -PI, PI)
	_heading = move["yaw"]
	_still_t += dt
	if third == 0:
		# as far round as a neck goes
		yaw = _heading + clampf(wrapf(yaw - _heading, -PI, PI), -2.45, 2.45)
	elif third == 1 and _still_t > 1.1 and move["speed"] > 1.5:
		yaw = lerp_angle(yaw, _heading, 1.0 - exp(-dt * 1.7))
		pitch = lerpf(pitch, -0.05, 1.0 - exp(-dt * 0.9))
	# springs: what the road does to it reaches the head a little late, and a little less
	var v: Vector3 = move["vel"]
	var g := ((v - _pace) / maxf(dt, 0.004)).limit_length(30.0)
	_pace = v
	var h := minf(dt, 0.03)
	_bump_v += (-_bump * 130.0 - _bump_v * 15.0 - g * 0.55) * h
	_bump = (_bump + _bump_v * h).limit_length(0.13)


## What the keys mean here.
func _drive(dt: float, free: bool) -> void:
	var way := Input.get_vector("left", "right", "forward", "back") if free and ride.get("seat", 1) == 0 else Vector2.ZERO
	world.player_drive(dt, -way.y, -way.x, free and Input.is_action_pressed("jump"))


func _seated() -> void:
	_stop_digging()
	for i in 9:
		if Input.is_action_just_pressed("slot%d" % (i + 1)):
			world.belt(i)
			game.hud.me["slot"] = i
			game.sound("tick", 0.3)
	if Input.is_action_just_pressed("use"):
		game.outcome(world.player_leave())
		return
	if Input.is_action_just_pressed("other") and aimed.get("kind", "") == "person":
		game.meet(aimed["id"])
		return
	if ride.get("seat", 1) == 0:
		if Input.is_action_just_pressed("bell"):
			world.player_bell()
		if Input.is_action_just_pressed("lantern"):
			var s: String = world.player_lantern()
			if s != "":
				game.hud.toast(s, "word", "cart")
	# one hand is enough for a bun
	if Input.is_action_just_pressed("alt") and _held().get("kind", "") in ["food", "medicine"]:
		game.outcome(world.place(yaw))


## From the seat, or from behind.
func chase() -> void:
	if not ride.is_empty():
		third = 1 if third == 0 else 0
		_still_t = 0.0 if third == 0 else 9.0


## Something hard, felt through the seat.
func jolt(force: float) -> void:
	_bump_v += Vector3(randf_range(-0.6, 0.6), 1.0, randf_range(-0.6, 0.6)) * minf(force * 0.35, 3.0)
	_land = minf(_land + force * 0.012, 0.2)


## The eye of somebody sitting in it, or following it about.
func _ride_camera(dt: float, me: Dictionary) -> void:
	var b: Basis = move["basis"]
	# how it leans, whichever way it points
	var lean := b * Basis(Vector3.UP, -float(move["yaw"]))
	var t := Time.get_ticks_msec() * 0.001
	var shake: float = me.get("shock", 0.0) * 0.05
	var sway := Vector3(sin(t * 1.1) * _sick * 0.04 + randf_range(-shake, shake), sin(t * 0.7) * _sick * 0.05 + randf_range(-shake, shake), sin(t * 0.8) * _sick * 0.10)
	var fov: float = Prefs.v["fov"]
	var rush := clampf(float(ride["speed"]) / maxf(ride["top"], 1.0), 0.0, 1.0)
	cam.cull_mask = 1 | 4 | (2 if third > 0 else 0)
	if third == 0:
		if ride["leans"]:
			# a rider's head stays nearly level
			lean = Basis.IDENTITY.slerp(lean.orthonormalized(), 0.45)
		cam.basis = lean * Basis.from_euler(Vector3(pitch, yaw, 0) + sway)
		# (forward and up as far as it likes, but never back and down into one's own collar)
		var heading := Basis(Vector3.UP, float(move["yaw"]))
		var b1 := heading.inverse() * _bump * float(Prefs.v["bob"])
		b1 = Vector3(clampf(b1.x, -0.07, 0.07), clampf(b1.y - _land * 0.15, -0.025, 0.07), clampf(b1.z, -0.11, 0.015))
		cam.position = move["eye"] + heading * b1
		fov += rush * 7.0
	else:
		var look := Basis.from_euler(Vector3(clampf(pitch - 0.17, -1.45, 1.2), yaw + (PI if third == 2 else 0.0), 0) + sway * 0.5)
		var mid: Vector3 = world.aboard_at() + Vector3(0, float(ride["tall"]) * 0.62 + 0.55, 0)
		var want: float = 1.9 + float(ride["long"]) * 1.02 + rush * 1.3
		var d := look.z
		var room: float = world.clear_to(mid, d, want)
		# in at once where there is a wall, and out again slowly
		_far = minf(lerpf(_far if _far > 0.0 else want, want, 1.0 - exp(-dt * 2.6)), maxf(room - 0.25, 0.4))
		cam.basis = look
		cam.position = mid + d * _far + _bump * 0.5
		fov = lerpf(fov, 75.0, 0.6) + rush * 9.0
	cam.fov = lerpf(cam.fov, fov, 1.0 - exp(-dt * 6.0))
	world.face(-cam.global_basis.z)
	if world.sky:
		cam.attributes = null


## Step, landing and breath, as felt through the head.
func _feel(dt: float, me: Dictionary) -> void:
	var speed: float = move["speed"]
	if not ride.is_empty():
		speed = 0.0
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
	if not ride.is_empty() and me.get("alive", true):
		_raise = 0.0
		_ride_camera(dt, me)
		return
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
	# what the weapon does to one's aim comes on top, and goes off again
	var climb: float = _trig.get("climb", 0.0)
	pitch = minf(pitch + climb * dt * 1.4, PI * 0.49)
	yaw += float(_trig.get("swerve", 0.0)) * dt * 1.2
	var rot := Vector3(pitch + _kick + climb + sin(t * 1.1) * _sick * 0.04 + _drag.y * 0.035 + randf_range(-shake, shake), yaw + sin(t * 0.7) * _sick * 0.05 - _drag.x * 0.05 + randf_range(-shake, shake), roll - _drag.x * 0.05)
	if not me.get("alive", true):
		eye = move["pos"] + Vector3(0, 0.35, 0)
		rot = Vector3(-0.1, yaw, 1.2)
	cam.basis = Basis.from_euler(rot)
	# (whoever puts an eye to a glass looks out of that eye, and not over their own shoulder)
	var from := 0 if _raise > 0.5 and _trig.get("glass", 1.0) > 1.0 else third
	cam.cull_mask = 1 | 4 | (2 if from > 0 else 0)
	if from == 0:
		cam.position = eye
	else:
		var d := cam.basis.z * (2.9 if from == 1 else -2.4) + Vector3(0, 0.15, 0)
		if from == 2:
			cam.basis = Basis.looking_at(d.normalized() * Vector3(1, 1, 1) * -1.0)
		var far: float = world.clear_to(eye, d.normalized(), d.length())
		cam.position = eye + d.normalized() * maxf(far - 0.2, 0.2)
	_raise = _trig.get("sight", 0.0)
	var fov: float = Prefs.v["fov"]
	fov += clampf((move["speed"] - 3.6) * 3.2, 0.0, 7.0)
	# along the sights one looks harder; through a glass everything is as much nearer as the glass makes it
	var glass: float = _trig.get("glass", 1.0)
	var near := fov * 0.62 if glass <= 1.0 else rad_to_deg(2.0 * atan(tan(deg_to_rad(fov) * 0.5) / glass))
	cam.fov = lerpf(cam.fov, lerpf(fov, near, _raise), 1.0 - exp(-dt * 12.0))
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
	# (the hands go down when a window opens, unless it is for talking to whoever is between them)
	var face: bool = bears() > 0 and game.busy() and game.screen.get("id") == bears() and game.screen.name == "meet"
	_low_hands = lerpf(_low_hands, 1.0 if game.busy() and not face else 0.0, 1.0 - exp(-dt * 9.0))
	at.y -= _low_hands * 0.55
	hand.position = at
	hand.rotation = Vector3(s.y * 0.9, -s.x * 0.9, -s.x * 0.6)
	# (with one's eye to a glass there is nothing else to be seen)
	hand.visible = third == 0 and not hovering and not fly and game.hud.me.get("alive", true) and ride.is_empty() and not (_raise > 0.9 and _trig.get("glass", 1.0) > 1.0)
	if hold.has("bust"):
		# always the same picture: from the top of the hat to the waist, with the face in the
		# middle of it, whichever leg one is standing on
		var b: Vector2 = hold["bust"]
		var span := (b.x - b.y) * 1.10
		_aside = lerpf(_aside, float(hold.get("aside", 0.0)), 1.0 - exp(-dt * 6.0))
		var mid := Vector3(_aside, (b.x + b.y) * 0.5, 0)
		var d := span * 0.5 / tan(deg_to_rad(_face_cam.fov * 0.5))
		_face_cam.global_transform = Transform3D(Basis.IDENTITY, mid + Vector3(sin(0.2) * d, 0.02 * d, -cos(0.2) * d)).looking_at(mid, Vector3.UP)
		# (as long as anybody can see it: the bag has another)
		if Engine.get_process_frames() % 2 == 0 and game.hud._vitals.visible:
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
	# a tap does the obvious thing; people get a menu of their own. Whoever is between one's hands is talked to like anybody, unless the
	# key has something to do just where one is looking
	if Input.is_action_just_pressed("use"):
		if kind == "person" and aimed["dist"] < 3.4:
			game.meet(aimed["id"])
		elif verbs.size() > 0:
			_does(verbs[0])
			game.outcome(world.act(0))
		elif bears() > 0:
			game.meet(bears())
		elif int(_held().get("who", 0)) > 0:
			# (and so is whoever is awake in what one has in one's hand)
			game.meet(int(_held()["who"]))
	if Input.is_action_just_pressed("other"):
		if kind == "person" and aimed.get("droid", false):
			# (whoever was put together has a page of their own, about what they are put together out of)
			if aimed["dist"] < 3.4:
				made_of(aimed["id"])
		elif verbs.size() > 1:
			if kind == "person":
				game.meet(aimed["id"])
			else:
				# (furniture has a third thing to it, now and then)
				_does(verbs[2 if Input.is_key_pressed(KEY_SHIFT) and verbs.size() > 2 else 1])
				game.outcome(world.act(2 if Input.is_key_pressed(KEY_SHIFT) and verbs.size() > 2 else 1))
		elif bears() > 0:
			made_of(bears())
	# (the plate of a display stand: this button opens its dials, whatever one has in the hand)
	if int(aimed.get("stand", 0)) > 0 and Input.is_action_just_pressed("alt"):
		_use_t = -9.0
		_stop_digging()
		game.open("stand", {"prop": aimed["stand"]})
		return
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
	if Input.is_action_just_pressed("stow"):
		put_away()
	if Input.is_action_just_pressed("shape"):
		if _weapon():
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
		_wield(dt, false, false)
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
	# whatever lies there with nobody's legs under it gets the boot, and not the fist: once, however long the button is held
	if _booted:
		_stop_digging()
		if Input.is_action_pressed("attack"):
			_wield(dt, false, false)
			return
		_booted = false
	if aimed.get("kick", false) and Input.is_action_just_pressed("attack") and not _weapon():
		_stop_digging()
		_wield(dt, false, false)
		_booted = true
		game.outcome(world.kick())
		_land = 0.04
		_aim_t = 0.0
		return
	# a weapon is a business of its own: both buttons belong to it, as soon as its place on the belt is chosen. (It takes a
	# moment to be in the hand; and the one before it a moment to be out of it, which is nobody else's business)
	var arm := _weapon()
	_load_t = _load_t + dt if Input.is_action_pressed("shape") else 0.0
	var thing: bool = kind in ["block", "prop", "wheels"]
	_wield(dt, arm and Input.is_action_pressed("attack"), arm and Input.is_action_pressed("alt"), arm and _load_t > 0.45 and _load_t - dt <= 0.45)
	if arm:
		# (a blow that has met a wall or a thing has done as much to it as its weight is worth: whoever goes on has it in pieces)
		var worth: float = _trig.get("worked", 0.0)
		_blow_t -= dt
		if worth > 0.0 and thing:
			_blow_t = 1.6
			_work(kind, worth, false)
		elif _blow_t <= 0.0 or not thing:
			_stop_digging()
		return
	_blow_t = 0.0
	# left hand: break or strike. Everything there is gives in the end to whoever keeps at it, with nothing but their fists if need be
	if kind in ["person", "beast"] and Input.is_action_pressed("attack"):
		_stop_digging()
		world.attack()
	elif Input.is_action_pressed("attack"):
		var fresh := Input.is_action_just_pressed("attack")
		if thing:
			_down_t = 0.0 if fresh else _down_t + dt
			if fresh:
				# (a cup is gone with one blow, a cone goes down the street, and some lamps bleed)
				var did: Dictionary = world.knock() if kind == "prop" else {}
				_taken = did.get("taken", false)
				game.outcome(did)
			# blow by blow, or with the button held down: it comes to the same. But a punchbag is there to be hit: whoever wants it in
			# pieces has to keep the button down
			if not _taken or _down_t > 0.6:
				_work(kind, dt + (0.2 if fresh else 0.0), true)
		else:
			_stop_digging()
			if fresh:
				world.attack()
	else:
		_stop_digging()
	# right hand: put, sow, eat
	if collar:
		if Input.is_action_just_pressed("alt"):
			_collar(kind)
	elif Input.is_action_just_pressed("alt") and _opens(kind):
		_use_t = -9.0
		made_of(aimed["id"])
	else:
		_use_t -= dt
		# (blocks and seed go on being laid for as long as the button is held, and the hoe goes on hoeing. Everything else is done
		# once, however long somebody leaves their finger on it: a cup lifted, a line cast, a coat put on, a bandage used, a head put down)
		var it := _held()
		var on: bool = it.get("kind", "") in ["block", "seed"] or it.get("name", "") in ["flower seed", "hoe"]
		if Input.is_action_just_pressed("alt") or (on and Input.is_action_pressed("alt") and _use_t <= 0.0 and _use_t > -5.0):
			_use_t = 0.24 if on else -9.0
			var d: Dictionary = world.place(yaw + _turn)
			if d.has("up"):
				_use_t = -9.0
				game.sound("servo", 0.3)
			game.outcome(d)
			_aim_t = 0.0
		elif Input.is_action_just_released("alt"):
			_use_t = -9.0


# ------------------------------------------------------------- a weapon

## One frame of the weapon in the hand, if there is one: is the finger on it, is the other button down, is it to be looked
## `over`? What comes of that at once, the light and the noise of it, does not wait for the world.
func _wield(dt: float, pull: bool, alt: bool, over := false) -> void:
	if not hold.get("arm", false) and not _trig.has("weapon"):
		_trig = {}
		_load = false
		return
	# (somebody who asks for more in the middle of a shot gets it as soon as their hands are free)
	var free: bool = not hold.get("busy", false)
	_trig = world.trigger(dt, pull, alt, _load and free and not over, over)
	_load = _load and not free and not over and not hold.get("loading", false)
	for i in int(_trig.get("shots", 0)):
		game.fx.flash(_trig["weapon"], muzzle(), way())
		_land = minf(_land + 0.01, 0.03)
	# (cups go to pieces under a sword as well, and some lamps bleed)
	game.outcome(_trig.get("then", {}))


## Put into the weapon what it is fed with, or free it if it has jammed. (Its own works say how long that takes.)
func reload() -> void:
	_load = hold.get("arm", false)


## The weapon goes back to where it hangs, and the hand to the nearest place on the belt with nothing in it that frightens
## anybody (or to `to`, for whoever knows of one); or, with none in the hand, the one that was put away comes out again.
func put_away(to := -1) -> void:
	var b: Array = game.hud.me.get("belt", [])
	if b.size() < 9:
		return
	var at := int(game.hud.me.get("slot", 0))
	var armed := func(i: int) -> bool: return b[i] is Dictionary and b[i].has("tone")
	if armed.call(at):
		_stowed = at
		var free := range(9).filter(func(i): return not armed.call(i))
		if to < 0 and free.is_empty():
			game.hud.toast("Every place on your belt has a weapon in it.", "warn", "pistol")
			return
		# (an empty place sooner than one with something in it, and a near one sooner than one far off)
		free.sort_custom(func(i, j): return absi(i - at) + (9 if b[i] != null else 0) < absi(j - at) + (9 if b[j] != null else 0))
		to = to if to >= 0 else free[0]
	elif to < 0:
		var some := range(9).filter(armed)
		if some.is_empty():
			game.hud.toast("There is no weapon on your belt.", "warn", "pistol")
			return
		to = _stowed if _stowed in some else some[0]
	world.belt(to)
	game.hud.me["slot"] = to
	game.sound("tick", 0.3)


## Where the end of one's weapon is, as one sees it, and which way it looks; the place of anything else on it is
## found in the same way.
func muzzle() -> Vector3:
	return seen(hold.get("muzzle", Vector3(0.12, -0.12, -0.9)))


func seen(p: Vector3) -> Vector3:
	if third > 0 or hovering:
		return p
	var q := hand.transform * p
	return cam.global_transform * Vector3(q.x * LENS, q.y * LENS, q.z)


func way() -> Vector3:
	if third > 0 or hovering:
		return hold.get("way", look_dir())
	return (cam.global_basis * (hand.basis * Vector3(hold.get("way", Vector3.FORWARD)))).normalized()


# ------------------------------------------------------------- everything else one can hold

## Who is between one's own hands: somebody who is nothing but a head, or a head on a trunk. Nobody, mostly.
func bears() -> int:
	return hold.get("bears", 0)


## An empty hand and the right button open whoever was put together, wherever they are and however little there is of them: what they are
## made of, what they carry, and a key to pick them up with. (Shift does without the page, and takes a head straight into both hands.)
## (Not of whoever hangs in a scrap works, or rides through it in a cup: there the same button takes them down, or out.)
func _opens(kind: String) -> bool:
	return kind == "person" and not (aimed.get("works", false) and aimed.get("lift", false)) and aimed.get("droid", false) and aimed.get("dist", 9.0) < 3.4 and _held().is_empty() and not Input.is_key_pressed(KEY_SHIFT)


## That is what one is about to do, and to what (`black_box.gd`).
func _does(verb: String) -> void:
	BlackBox.note("does: %s, to %s %s" % [verb, aimed.get("kind", "none"), aimed.get("id", aimed.get("key", ""))])


## What somebody is put together out of.
func made_of(id: int) -> void:
	game.open("droid" if game.SCREENS.has("droid") else "person", {"id": id})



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


## So many seconds of work at whatever is in front of one: further along with it, or through. `loud`: with a blow to be heard now and
## then. (A weapon makes a noise of its own.)
func _work(kind: String, secs: float, loud: bool) -> void:
	var d: float = world.dig(secs)
	game.hud.dig = d if d >= 0.0 else -1.0
	if d >= 1.0 or d < 0.0:
		_digging = false
		_again = 0.0
		game.hud.dig = -1.0
		_aim_t = 0.0
		return
	_digging = true
	_crack_mat.set_shader_parameter("done", d)
	_again -= secs
	if loud and _again <= 0.0:
		_again = 0.27
		var s: String = "dig" if kind == "block" else world.rings()
		game.sound("knock" if s == "glass" else s, 0.5)


func _stop_digging() -> void:
	if _digging:
		_digging = false
		world.dig_stop()
	game.hud.dig = -1.0


func _mark() -> void:
	var free: bool = not game.busy() and not hold.get("raised", false) and not hold.get("gun", false) and third < 2
	var key: int = aimed.get("key", 0)
	# masonry has its edges drawn, just as it is cut. Whatever hangs on it or stands on it, and whatever can be used, has corners of
	# light round it instead (`hud.gd`), and nothing has both
	_outline.visible = free and aimed.get("frame", false) and not Hud.framed(aimed)
	if _outline.visible and key != _framed:
		_framed = key
		_outline.mesh = world.aim_frame()
		_outline.global_position = Vector3(aimed["cell"])
	if _digging and key != _cracked:
		_cracked = key
		var s: Dictionary = world.aim_shell()
		_crack.mesh = s.get("mesh")
		_crack.global_position = s.get("at", Vector3.ZERO)
	_crack.visible = free and _digging and key == _cracked
