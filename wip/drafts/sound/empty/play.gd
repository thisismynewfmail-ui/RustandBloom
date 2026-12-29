extends Node3D
## The real player (`mill_noise.gd`), fed with what the machines said (dump/<make>.txt, thirty lines a second), written down by the engine's own film writer, so that nothing depends on
## how busy the computer is. `said=` a file, `wavs=` a folder with `<name>~<take>.wav`, `ear=x,y,z`, `in=0|1`, `stop=a,b`, `talk=1`, `street=60`, `secs=`

var a := {}
var mill: Node3D
var shelf: Shelf
var said := []
var t := 0.0
var step := 0
var secs := 20.0
var most := [0, 0]
var cost := 0
var frames := 0
var says := 0.4
var syl := []
var mouth: AudioStreamPlayer3D
var stop := [-1.0, -1.0]
var log_ := []


class Shelf:
	extends Node3D
	var _made := {}
	var _instead := {}
	var _open := 1.0
	var dir := ""
	var last := {}
	var missed := {}
	func _order(_n: PackedStringArray) -> void:
		pass
	func _take(n: String) -> AudioStream:
		if not _made.has(n):
			var v := []
			var on := n.begins_with("arm.on.")
			for k in ([0] if on else [0, 1, 2]):
				var s := read(dir + "/" + n + "~" + str(k) + ".wav", on)
				if s:
					v.append(s)
			_made[n] = v
		var v: Array = _made[n]
		if v.is_empty():
			missed[n] = true
			return null
		last[n] = (int(last.get(n, -1)) + 1) % v.size()
		return v[last[n]]
	static func read(p: String, on: bool) -> AudioStreamWAV:
		var b := FileAccess.get_file_as_bytes(p)
		if b.size() < 60:
			return null
		var s := AudioStreamWAV.new()
		s.format = AudioStreamWAV.FORMAT_16_BITS
		s.mix_rate = b.decode_u32(24)
		s.data = b.slice(44)
		if on:
			s.loop_mode = AudioStreamWAV.LOOP_FORWARD
			s.loop_begin = 0
			s.loop_end = (b.size() - 44) / 2
		return s


func _ready() -> void:
	for w in OS.get_cmdline_user_args():
		var i := w.find("=")
		if i > 0:
			a[w.left(i)] = w.substr(i + 1)
	for n in ["World", "Voices", "Rooms"]:
		AudioServer.add_bus()
		AudioServer.set_bus_name(AudioServer.bus_count - 1, n)
	# (as in the game: whatever is louder than the tape can bear is held back)
	AudioServer.add_bus_effect(0, AudioEffectHardLimiter.new())
	shelf = Shelf.new()
	shelf.dir = a.get("wavs", "")
	add_child(shelf)
	mill = load("res://mill_noise.gd").new()
	mill.arms = shelf
	mill.game = null
	add_child(mill)
	secs = float(a.get("secs", "20"))
	stop = Array(str(a.get("stop", "-1,-1")).split(",")).map(func(v: String) -> float: return float(v))
	for l in FileAccess.get_file_as_string(a["said"]).split("\n", false):
		said.append(JSON.parse_string(l))
	var e: Array = Array(str(a.get("ear", "0,1.7,-5")).split(",")).map(func(v: String) -> float: return float(v))
	var ear := Vector3(e[0], e[1], e[2])
	if a.has("street"):
		ear = Vector3(0, 1.7, -float(a["street"]))
	var cam := Camera3D.new()
	add_child(cam)
	cam.look_at_from_position(ear, Vector3(0, 1.7, 40))
	cam.current = true
	var inside := 0.0 if a.has("street") else float(a.get("in", "1"))
	mill.place({"in": inside, "at": Vector3(0, 0, 6), "far": Vector3(0, 0, 6).distance_to(ear), "deep": float(a.get("deep", "14")), "run": 1.0, "hour": 5.0})
	mill._in = inside
	mouth = AudioStreamPlayer3D.new()
	mouth.bus = "Voices"
	mouth.unit_size = 5.0
	add_child(mouth)
	mouth.global_position = ear + Vector3(0.8, 0, 1.5)
	if a.has("talk"):
		for k in 20:
			var s := Shelf.read(a["syl"] + "/syl." + str(k % 5) + "~" + str(k / 5) + ".wav", false)
			if s:
				syl.append(s)
	seed(7)


func _process(dt: float) -> void:
	t += dt
	var on: bool = not (t > stop[0] and t < stop[1])
	var cues := []
	var hums := []
	while on and step < said.size() and step < int(t * 30.0) and not a.has("street"):
		for c: Array in said[step][0]:
			cues.append([c[0], Vector3(c[1], c[2], c[3]), c[4], c[5]])
		step += 1
	if on and step > 0 and step <= said.size() and not a.has("street"):
		for h: Array in said[step - 1][1]:
			hums.append([int(h[0]), h[1], Vector3(h[2], h[3], h[4]), h[5], h[6]])
	var u := Time.get_ticks_usec()
	mill.hear(cues, hums)
	cost += Time.get_ticks_usec() - u
	frames += 1
	var c: Array = mill.count()
	most = [maxi(most[0], c[0]), maxi(most[1], c[1])]
	if a.has("log") and frames % 15 == 0:
		log_.append("%5.1f  %2d %2d  %s" % [t, c[0], c[1], " ".join(mill._on.filter(func(v): return v.goes).map(func(v): return "%s%s:%.2f/%.2f" % [v.sort, "-" if v.leaving else "", v.now, v.node.pitch_scale]))])
	says -= dt
	if not syl.is_empty() and says <= 0.0:
		says = 0.135 if randf() < 0.86 else 0.5
		mouth.stream = syl[randi() % syl.size()]
		mouth.pitch_scale = randf_range(0.95, 1.12)
		mouth.play()
	if t >= secs:
		print("at most %d once and %d going on; `hear` takes %.0f us a frame; not there: %s" % [most[0], most[1], float(cost) / maxi(frames, 1), " ".join(shelf.missed.keys())])
		if a.has("log"):
			print("\n".join(log_))
		set_process(false)
		get_tree().quit()
