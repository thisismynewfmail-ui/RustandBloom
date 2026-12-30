extends SceneTree
# Seven that are heard from somewhere, and go about: the engine itself writes how loud each of them is, in every step of the world. how=3: as they are; how=4: between two doors, as in the game
const TURN := 10000

class Door extends Node:
	var _opens := false

	func _init(opens: bool) -> void:
		_opens = opens
		process_mode = Node.PROCESS_MODE_ALWAYS
		process_physics_priority = TURN + 1 if opens else TURN - 1

	func _physics_process(_dt: float) -> void:
		if _opens:
			AudioServer.unlock()
		else:
			AudioServer.lock()

var ps: Array[AudioStreamPlayer3D] = []
var how := 3
var secs := 60.0
var many := 7
var t := 0.0
var pictures := 0

func _initialize() -> void:
	for a in OS.get_cmdline_user_args():
		if a.begins_with("how="): how = int(a.substr(4))
		if a.begins_with("secs="): secs = float(a.substr(5))
		if a.begins_with("many="): many = int(a.substr(5))
	AudioServer.add_bus()
	AudioServer.set_bus_name(1, "World")
	var c := Camera3D.new()
	root.add_child(c)
	c.current = true
	for i in many:
		var p := AudioStreamPlayer3D.new()
		var g := AudioStreamPolyphonic.new()
		g.polyphony = 1
		p.stream = g
		p.bus = "World"
		if how == 4: p.process_physics_priority = TURN
		root.add_child(p)
		ps.append(p)
	if how == 4:
		root.add_child(Door.new(false))
		root.add_child(Door.new(true))

func _process(dt: float) -> bool:
	if t == 0.0:
		for p in ps: p.play()
	t += dt
	pictures += 1
	for i in many:
		ps[i].position = Vector3(sin(t + i) * 5.0, 0.0, -3.0 - i)
	if t > secs:
		print("how=%d: %d s, %d pictures, whole" % [how, int(t), pictures])
		return true
	return false
