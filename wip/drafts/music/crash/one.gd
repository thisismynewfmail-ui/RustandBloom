extends SceneTree
# how=0: every player is told in every picture how loud it is; how=1: thirty times a second at most; how=2: in every picture, but while the hand of whoever mixes is held
var ps: Array[AudioStreamPlayer] = []
var how := 0
var many := 14
var secs := 60.0
var t := 0.0
var next := 0.0
var pictures := 0
var words := 0

func _initialize() -> void:
	for a in OS.get_cmdline_user_args():
		if a.begins_with("how="): how = int(a.substr(4))
		if a.begins_with("secs="): secs = float(a.substr(5))
		if a.begins_with("many="): many = int(a.substr(5))
	AudioServer.add_bus()
	AudioServer.set_bus_name(1, "Band")
	for i in many:
		var p := AudioStreamPlayer.new()
		# (nobody plays on it, so that whoever mixes is hardly occupied with anything but the words)
		var g := AudioStreamPolyphonic.new()
		g.polyphony = 1
		p.stream = g
		p.bus = "Band"
		root.add_child(p)
		ps.append(p)

func _process(dt: float) -> bool:
	if t == 0.0:
		for p in ps: p.play()
	t += dt
	pictures += 1
	next -= dt
	if how != 1 or next <= 0.0:
		next = 0.03
		if how == 2: AudioServer.lock()
		for i in many:
			ps[i].volume_db = -20.0 + 10.0 * sin(t * (1.0 + i * 0.1))
			words += 1
		if how == 2: AudioServer.unlock()
	if t > secs:
		print("how=%d: %d s, %d pictures, %d words, whole" % [how, int(t), pictures, words])
		return true
	return false
