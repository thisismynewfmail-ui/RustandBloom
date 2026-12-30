extends Node
## Through a scrap works on foot, for whoever wants to know what is played where: from the street down to the bottom, a dozen seconds in every place, and which of the ten voices sound there and how loud; whether the beat one hears
## is the beat of the house; and all of it as a file, if one says where that is to go.
##   godot --headless --path godot -- play band=drill seed=5 culture=2 hour=14 [secs=12] [only=undoer,furnace] [tape=/abs/out.wav]
## `culture=2` is the municipal house, `culture=3` the black one.
##   godot --headless --path godot -- title band=drill [secs=30] [tape=/abs/out.wav]
## is the page before the game: for that nobody has to open a world, so it is the quickest way to see whether the band plays at all, keeps step, and never runs out of tape.

## Before which machines one stands, from above. (One of each sort is enough.) The second row is only in a great house.
const BEFORE := ["tally", "porter", "locks", "strip", "interview", "undoer", "header", "exam", "drain", "lamps", "unwind", "graft", "copyist", "cuber", "jaws", "furnace", "ladle",
	"pickup", "round", "saddler", "husk", "parlour", "harp", "crossing", "last", "rasp", "two", "control", "hat"]

var band: Node  # `works_band.gd`
var game: Node
var _tape: AudioEffectRecord


func _init(b: Node) -> void:
	band = b
	game = b.game


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	if DisplayServer.get_name() == "headless":
		# (as many pictures as anybody sees, and not as many as there can be)
		Engine.max_fps = 60
	_walk()


func _wait(secs: float) -> void:
	await get_tree().create_timer(secs).timeout


func _until(f: Callable, secs: float, how := Callable()) -> bool:
	var t := Time.get_ticks_msec()
	var said := t
	while Time.get_ticks_msec() - t < secs * 1000.0:
		if f.call():
			return true
		# (whoever waits for a slow machine wants to know what for)
		if how.is_valid() and Time.get_ticks_msec() - said > 20000:
			said = Time.get_ticks_msec()
			print("band: %d s, %s" % [(said - t) / 1000, how.call()])
		await get_tree().process_frame
	return false


## Whatever is heard from here on is to be on a tape, if one has been asked for.
func _records() -> void:
	if game.args.has("tape"):
		# (without a window nobody has made the sliders their buses: then it is all there is to be heard)
		_tape = AudioEffectRecord.new()
		AudioServer.add_bus_effect(maxi(AudioServer.get_bus_index("Music"), 0), _tape)
		_tape.set_recording_active(true)


func _ends() -> void:
	if _tape:
		_tape.set_recording_active(false)
		var wav := _tape.get_recording()
		if wav:
			wav.save_to_wav(String(game.args["tape"]))
			print("band: %.1f s are in %s" % [wav.get_length(), game.args["tape"]])
	var t: Dictionary = band.tells()
	print("band: it has had to break off %d times, and a tape has run empty in %d pictures" % [t.get("broke", 0), t.get("empty", 0)])
	get_tree().quit()


func _walk() -> void:
	if game.args.has("title"):
		_records()
		for i in maxi(int(float(game.args.get("secs", "30")) / 5.0), 1):
			await _says("before the game", 5.0)
		_ends()
		return
	var t0 := Time.get_ticks_msec()
	var patience := float(game.args.get("patience", "900"))
	if not await _until(func(): return game.playing and game.world != null, patience):
		print("band: nobody plays")
		get_tree().quit(1)
		return
	var w: BloomWorld = game.world
	print("band: the world is open after %d s" % ((Time.get_ticks_msec() - t0) / 1000))
	var l := {}
	for n in ["great reclamation works", "great reclamation yard", "recycling centre", "reclamation yard"]:
		if l.is_empty():
			l = w.lot_near(n, int(game.args.get("culture", "-1")))
	if l.is_empty():
		print("band: there is no works")
		get_tree().quit(1)
		return
	w.garden(false)
	w.god(true)
	var door: Vector3 = l["entry"] + Vector3(0, 0.6, 0)
	w.player_at(door)
	await _until(func(): w.player_at(door); return w.exhibits().size() > 1 and w.frame(0.0, game.player.cam.global_position) == 0, patience, func(): return "%d things to be seen of it, %d pieces of ground are still to come, %d pictures a second" % [w.exhibits().size(), w.frame(0.0, game.player.cam.global_position), Engine.get_frames_per_second()])
	print("band: before %s in %s, after %d s" % [l["name"], l["place"], (Time.get_ticks_msec() - t0) / 1000])
	_records()
	var secs := float(game.args.get("secs", "12"))
	var only := String(game.args.get("only", ""))
	# ---- from the street: three streets away, one, and before the door
	var out: Vector3 = (l["entry"] - l["mid"]) * Vector3(1, 0, 1)
	out = out.normalized() if out.length() > 0.1 else Vector3.FORWARD
	if only == "":
		for far in [110.0, 45.0, 6.0]:
			var at: Vector3 = l["entry"] + out * far
			await _is_at("%d m off" % int(far), w.settle(at), secs)
		await _is_at("within", l["entry"] - out * 5.0 + Vector3(0, 0.2, 0), secs)
	# ---- and before one machine after another
	var had := {}
	for q in w.exhibits():
		var name := String(q["name"])
		var make := name.get_slice("/", 1)
		if had.has(make) or not (make in BEFORE if only == "" else make in only.split(",")):
			continue
		had[make] = true
		await _is_at(name, Vector3(q["at"]) + Vector3(q["size"]).normalized() * 2.4 + Vector3(0, 0.1, 0), secs)
	# ---- somebody looks for one; somebody is after one; and nobody is any more. And what is heard once
	if only == "":
		for q in [["looked for", {"seen": 0.8, "crouch": true}], ["hunted", {"foes": 2}], ["left alone", {}]]:
			band.instead = q[1]
			await _says(q[0], secs)
		for what in ["ended", "bought", "fetched", "out"]:
			band.hears(what, 77)
			await _says(what, 6.0)
	_ends()


func _is_at(what: String, at: Vector3, secs: float) -> void:
	var w: BloomWorld = game.world
	w.player_at(at)
	await _until(func(): return w.frame(0.0, game.player.cam.global_position) == 0, 60.0)
	w.player_at(at)
	await _says(what, secs)


func _says(what: String, secs: float) -> void:
	await _wait(secs)
	var t: Dictionary = band.tells()
	if t.is_empty():
		print("band: %-22s nothing is played there" % what)
		return
	print("band: %-22s %-8s phrase %4d beat %8.1f, %+.3f s beside it, %d pictures a second; %2d hang near, %d blows to come | %s" % [what, t["hall"], t["phrase"], t["beat"], t["off"], Engine.get_frames_per_second(), t["sings"], t["blows"], t["voices"]])
