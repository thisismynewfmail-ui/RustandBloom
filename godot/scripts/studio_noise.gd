extends RefCounted
## What the works sounds like, with nothing to be seen: machines at work round one, through the player that the game has (`mill_noise.gd`), onto a tape.
## godot --headless --audio-driver Dummy --path godot res://scenes/studio.tscn -- mode=noise make=undoer,cuber [option=0,1] [seed=3] [secs=30] [from=0] [at=0,1.7,-5] [far=8]
## [halls=1] [deep=20] [stop=12,16] [talk=1] [street=60] out=/tmp/x.wav
##
## `stop`: somebody pulls the red lever at one second and pushes it back at the other. `talk`: somebody speaks beside one all the while. `street`: one stands so many metres
## off, and hears it from there.


static func run(st: Node3D, a: Dictionary) -> void:
	for i in [["Voices", 0.0], ["World", 0.0], ["Music", 0.0]]:
		if AudioServer.get_bus_index(i[0]) < 0:
			AudioServer.add_bus()
			AudioServer.set_bus_name(AudioServer.bus_count - 1, i[0])
	var arms: Node3D = preload("res://scripts/arms_noise.gd").new()
	arms.game = Nobody.new()
	st.add_child(arms)
	var mill: Node3D = arms.mill
	mill.game = null
	var tape := AudioEffectRecord.new()
	AudioServer.add_bus_effect(0, tape)
	var cam := Camera3D.new()
	st.add_child(cam)
	var at: Array = Array(str(a.get("at", "0,1.7,-5")).split(",")).map(func(v: String) -> float: return float(v))
	var ear := Vector3(at[0], at[1], at[2])
	if a.has("street"):
		ear = Vector3(0, 1.7, -float(a["street"]))
	cam.look_at_from_position(ear, Vector3(0, 1.7, 40))
	cam.current = true
	# ---- the machines, side by side
	var makes: PackedStringArray = str(a.get("make", "undoer")).split(",")
	var options: PackedStringArray = str(a.get("option", "0")).split(",")
	var all := []
	var names := {}
	for i in makes.size():
		var m := MillEar.new()
		var o := {"option": float(options[mini(i, options.size() - 1)]), "seed": float(a.get("seed", "3")) + i, "cruel": float(a.get("cruel", "0.6"))}
		var long: float = m.set_up(makes[i], o)
		if long <= 0.0:
			continue
		print("%s: %.1f s" % [makes[i], long])
		all.append([m, long, Transform3D(Basis.IDENTITY, Vector3((i - (makes.size() - 1) * 0.5) * float(a.get("far", "8")), 0, 0))])
		for n in MillEar.names(makes[i]):
			names[n] = true
	for n in ["arm.on.mill.choir", "arm.on.mill.heart", "arm.on.mill.hum", "arm.mill.far.thud", "arm.mill.far.fall", "arm.mill.far.chain", "arm.mill.far.groan", "arm.mill.far.door", "arm.mill.far.vent", "arm.mill.far.saw"]:
		names[n] = true
	# ---- and all that they are going to want, before anybody listens
	mill.wanted(PackedStringArray(names.keys()))
	var t0 := Time.get_ticks_msec()
	while not arms._owed.is_empty() and Time.get_ticks_msec() - t0 < 120000:
		arms._fetch(200)
		await st.get_tree().process_frame
	print("%d sounds in %.1f s" % [names.size(), (Time.get_ticks_msec() - t0) * 0.001])
	var secs := float(a.get("secs", "30"))
	var t := float(a.get("from", "0"))
	var stop: Array = Array(str(a.get("stop", "-1,-1")).split(",")).map(func(v: String) -> float: return float(v))
	var rate := 1.0
	var ran := t
	var syl := []
	for v in 5:
		syl.append(BloomArt.syllable(v, v))
	var mouth := AudioStreamPlayer3D.new()
	mouth.bus = "Voices"
	mouth.unit_size = 5.0
	st.add_child(mouth)
	mouth.global_position = ear + Vector3(0.8, 0, 1.5)
	var says := 0.0
	var most := [0, 0]
	mill.place({"in": 0.0 if a.has("street") else float(a.get("halls", "1")), "at": Vector3(0, 0, 6), "far": Vector3(0, 0, 6).distance_to(ear), "deep": float(a.get("deep", "14")), "run": 1.0, "hour": 5.0})
	mill._in = 0.0 if a.has("street") else float(a.get("halls", "1"))
	tape.set_recording_active(true)
	var began := Time.get_ticks_usec()
	var cost := 0
	var frames := 0
	while t < secs + float(a.get("from", "0")):
		await st.get_tree().process_frame
		var dt := minf(st.get_process_delta_time(), 0.1)
		t += dt
		rate = move_toward(rate, 0.0 if t > stop[0] and t < stop[1] else 1.0, dt * 2.0)
		var was := ran
		ran += dt * rate
		var cues := []
		var hums := []
		for i in all.size():
			var q: Array = all[i]
			if a.has("street"):
				break
			var long: float = q[1] + 2.0
			var x := fmod(ran, long)
			var y := fmod(was, long)
			var told: Array = q[0].listen(y if y <= x else -1.0, x, dt, rate, q[2], i + 1)
			cues.append_array(told[0])
			hums.append_array(told[1])
		var u := Time.get_ticks_usec()
		mill.hear(cues, hums)
		cost += Time.get_ticks_usec() - u
		frames += 1
		var c: Array = mill.count()
		most = [maxi(most[0], c[0]), maxi(most[1], c[1])]
		says -= dt
		if a.has("talk") and says <= 0.0:
			says = 0.135 if randf() < 0.86 else 0.5
			mouth.stream = syl[randi() % 5]
			mouth.pitch_scale = randf_range(0.95, 1.12)
			mouth.play()
	tape.set_recording_active(false)
	var rec := tape.get_recording()
	if rec:
		rec.save_to_wav(str(a.get("out", "/tmp/noise.wav")))
	print("%.1f s on the tape in %.1f s; at most %d once and %d going on; `hear` takes %.0f us" % [secs, (Time.get_ticks_usec() - began) * 1e-6, most[0], most[1], float(cost) / maxi(frames, 1)])
	st.get_tree().quit()


## Nobody is playing.
class Nobody:
	extends Node
	var making := false
	var playing := false
	var player = null
	var world = null
	var newborn := {}
	func busy() -> bool:
		return false
