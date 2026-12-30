extends Node3D
## The band of the great works: ten voices from everywhere, and the four who sing nearest from where they are. What it plays is written in `sound/great` in the core; who tells it how things stand, and keeps the tapes
## full, is `MillBand` (`bloom_godot/src/mill_band.rs`). Here are only the players, the halls they are heard in, and how loud each of them is.
##
## Words on the command line: `band=1` it plays in the works of a town as well, and before the game; `band=0` nowhere. `band=drill` walks through a works and says which voices sound where (`drill_band.gd`).

const RATE := 32000.0
## So many seconds go on to a tape.
const TAPE := 2.0
## What each of the ten is heard in: a hall as large as the house, or only the room one is in (what is small, what beats, and what hums).
const FAR := [false, false, true, false, true, true, true, true, true, false]
## So much louder it is than it was written, so that it lies beside the machines as it was meant to, decibels: by its own voices the band has -20 where it is quiet, and -25 beside a machine.
const LIFT := 5.0

var game: Node
## who plays. (Whoever goes on with a library from before there was a band has none, and nothing else is wrong)
var _band: RefCounted = ClassDB.instantiate("MillBand") if ClassDB.class_exists("MillBand") else null
var _tunes := _band != null and _band.has_method("tuned")
## for whoever tries it out: what is to be taken for true instead of what is known of one (`foes`, `seen`, `crouch`)
var instead := {}
var _flat: Array[AudioStreamPlayer] = []
var _mouths: Array[AudioStreamPlayer3D] = []
var _tapes: Array[AudioStreamGeneratorPlayback] = []
var _turns := false
var _held := false
var _gone := 0.0
var _loud := 0.0
## what the engine has been told last of each of the fourteen; and seconds until it is told anything again
var _told := PackedFloat32Array()
var _next := 0.0
var _dull: AudioEffectLowPassFilter
var _house := 0


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	if _band == null:
		set_process(false)
		return
	_told.resize(14)
	_told.fill(0.0)
	_house = randi() % 2 + 2 * (randi() % 1000)
	var word := _word()
	_band.towns = word != "" and word != "0"
	_hall("Band", 0.62, 0.45, 18.0, 0.16)
	_hall("Band hall", 0.88, 0.32, 45.0, 0.30)
	for i in 10:
		var p := AudioStreamPlayer.new()
		p.stream = _tape()
		p.bus = "Band hall" if FAR[i] else "Band"
		p.volume_db = -80.0
		add_child(p)
		_flat.append(p)
	for i in 4:
		var p := AudioStreamPlayer3D.new()
		p.stream = _tape()
		p.bus = "Band hall"
		p.unit_size = 3.0
		p.max_distance = 60.0
		p.attenuation_model = AudioStreamPlayer3D.ATTENUATION_INVERSE_DISTANCE
		p.doppler_tracking = AudioStreamPlayer3D.DOPPLER_TRACKING_DISABLED
		p.panning_strength = 0.8
		p.process_physics_priority = 10000  # (`Sounds.TURN`)
		p.volume_db = -80.0
		add_child(p)
		_mouths.append(p)
	if word.begins_with("drill"):
		add_child(load("res://scripts/drill_band.gd").new(self))


func _word() -> String:
	return String(game.args.get("band", "")) if game and "args" in game else ""


func _tape() -> AudioStreamGenerator:
	var g := AudioStreamGenerator.new()
	g.mix_rate = RATE
	g.buffer_length = TAPE
	return g


## Two halls that belong to the music, and go with its slider. Whoever speaks is heard: as long as they do, the band draws back.
func _hall(n: String, size: float, damp: float, late: float, wet: float) -> void:
	if AudioServer.get_bus_index(n) >= 0:
		return
	AudioServer.add_bus()
	var i := AudioServer.bus_count - 1
	AudioServer.set_bus_name(i, n)
	AudioServer.set_bus_send(i, "Music" if AudioServer.get_bus_index("Music") >= 0 else "Master")
	var hall := AudioEffectReverb.new()
	hall.room_size = size
	hall.damping = damp
	hall.spread = 1.0
	hall.predelay_msec = late
	hall.predelay_feedback = 0.1
	hall.hipass = 0.10
	hall.wet = wet
	hall.dry = 1.0
	AudioServer.add_bus_effect(i, hall)
	if AudioServer.get_bus_index("Voices") >= 0:
		var step := AudioEffectCompressor.new()
		step.threshold = -36.0
		step.ratio = 2.6
		step.attack_us = 15000.0
		step.release_ms = 500.0
		step.sidechain = "Voices"
		AudioServer.add_bus_effect(i, step)
	# (from the street one hears it through its walls)
	if n == "Band hall":
		_dull = AudioEffectLowPassFilter.new()
		_dull.cutoff_hz = 16000.0
		AudioServer.add_bus_effect(i, _dull)
	AudioServer.set_bus_volume_db(i, LIFT)


## Something is struck, and is to be played so much faster than it was made: while the band plays, in the chord that stands just now.
func tuned(s: AudioStream, pitch: float) -> float:
	return _band.tuned(s, pitch) if _tunes and s is AudioStreamWAV and plays() else pitch



## Is it to be heard just now? (Then nobody else plays. But three streets away there is only a beat in the ground, and whoever plays in that street plays on.)
func plays() -> bool:
	return _loud > 0.02 and _band.far() < 50.0


## Something has happened that it has to say once: `out`, `bought`, `four`, `fetched` .. (`MillBand::hears`), and whose it is.
func hears(what: String, who := 0) -> void:
	if _band:
		_band.hears(what, who)


func tells() -> Dictionary:
	return _band.tells() if _band else {}


func _process(dt: float) -> void:
	var word := _word()
	if word == "0":
		return
	var world: Node = game.world if game and game.playing else null
	var me: Dictionary = instead if not instead.is_empty() else game.hud.me if world else {}
	# (whoever goes about as anybody does is not looked for)
	var sure: float = me.get("seen", 0.0) if me.get("crouch", false) else 0.0
	var does: int = _band.goes_on(dt, world, _tapes, int(me.get("foes", 0)), sure, _house if world == null and _band.towns else -1)
	if does == 0:
		if _turns:
			_stop()
		_loud = 0.0
		return
	# (a player that has found its tape empty has taken that for the end: then all of them begin anew)
	_gone = _gone + dt if _turns and not _held and not _flat[0].playing else 0.0
	if does == 1 or _gone > 0.25:
		_begin()
	if _held != (does == 3):
		_held = does == 3
		for p in _flat:
			p.stream_paused = _held
		for p in _mouths:
			p.stream_paused = _held
	var v: PackedFloat32Array = _band.levels()
	_loud = 0.0
	for i in 10:
		_loud = maxf(_loud, v[i])
	# (as the engine is written it lays aside the word it had about how loud a player is whenever it is told another, and throws that away two pictures later, whether whoever mixes has read it to the end or not; and if they
	# are held up in the middle of it, that is the end of the game. So it is told while nobody mixes, only what has changed, and thirty times a second)
	_next -= dt
	if _next <= 0.0:
		_next = 0.03
		AudioServer.lock()
		for i in 10:
			if _changes(i, v[i]):
				_flat[i].volume_db = linear_to_db(maxf(v[i], 0.0001))
		for i in 4:
			var k := 10 + i * 4
			var at := Vector3(v[k], v[k + 1], v[k + 2])
			if _mouths[i].global_position.distance_squared_to(at) > 0.0025:
				_mouths[i].global_position = at
			if _changes(10 + i, v[k + 3]):
				_mouths[i].volume_db = linear_to_db(maxf(v[k + 3], 0.0001))
				_mouths[i].max_db = _mouths[i].volume_db
		AudioServer.unlock()
	if _dull:
		var far: float = _band.far()
		_dull.cutoff_hz = lerpf(_dull.cutoff_hz, 16000.0 if far <= 0.0 else clampf(9000.0 * exp(-far / 32.0), 320.0, 9000.0), 1.0 - exp(-dt * 1.5))


## Is it worth telling the engine that this one is so loud now?
func _changes(i: int, loud: float) -> bool:
	if absf(loud - _told[i]) < maxf(_told[i] * 0.02, 0.0005) and (loud > 0.0) == (_told[i] > 0.0):
		return false
	_told[i] = loud
	return true


## All of them at the same moment: whoever began later would be behind the others for ever.
func _begin() -> void:
	_tapes.clear()
	AudioServer.lock()
	for p in _flat:
		p.stop()
		p.play()
		_tapes.append(p.get_stream_playback())
	for p in _mouths:
		p.stop()
		p.play()
		_tapes.append(p.get_stream_playback())
	_band.fills(_tapes)
	AudioServer.unlock()
	_turns = true


func _stop() -> void:
	for p in _flat:
		p.stop()
	for p in _mouths:
		p.stop()
	_tapes.clear()
	_turns = false
