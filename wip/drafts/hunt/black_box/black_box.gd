class_name BlackBox
extends RefCounted
## What the game was doing last. Every page that is opened, every key pressed on one and every deed is written down at once, a line for each, in `user://logs/doings.txt`; so whoever's game has
## ended in the middle of something can say in the middle of what. If the last one did (there is no word of farewell in it) it is put aside as `ended_early.txt` when the game is started again, with
## what the engine had to say of it, and the title page says where that is. Nothing of it leaves the computer, and there are no names, addresses or words of anybody's in it.

const DIR := "user://logs"
const NOW := DIR + "/doings.txt"
const LOST := DIR + "/ended_early.txt"
const FAREWELL := "farewell"
const MOST := 6000  # so many lines, then it begins again: what counts is the end
const BEAT := 20.0  # seconds between two lines that only say how things stand

static var _f: FileAccess
static var _lines := 0
static var _t := 0.0
static var _head := ""
## did the last game end in the middle of something, so that somebody should be told?
static var lost := false


## Begin a new one; and see to the old one, if it was never finished.
static func begin() -> void:
	if _f != null:
		return
	DirAccess.make_dir_recursive_absolute(DIR)
	if FileAccess.file_exists(NOW):
		var was := FileAccess.get_file_as_string(NOW)
		if was != "" and not was.strip_edges().ends_with(FAREWELL):
			_put_aside(was)
			lost = true
	_head = "\n".join(_who_and_where())
	_open()


## What stands at the top: the program, the machine, and how the picture is set. (No name of anybody, no folder, no address.)
static func _who_and_where() -> PackedStringArray:
	var v := PackedStringArray()
	v.append("%s, %s, engine %s%s" % [Time.get_datetime_string_from_system(true, true), BloomWorld.edition(), Engine.get_version_info()["string"], ", out of the editor" if EngineDebugger.is_active() else ""])
	var m := OS.get_memory_info()
	v.append("%s %s, %s, %d threads, %d MB of memory, %d free" % [OS.get_name(), OS.get_version(), OS.get_processor_name(), OS.get_processor_count(), int(m.get("physical", 0)) / 1048576, int(m.get("available", 0)) / 1048576])
	if DisplayServer.get_name() != "headless":
		v.append("%s (%s), %s %s, driver %s" % [RenderingServer.get_video_adapter_name(), RenderingServer.get_video_adapter_vendor(), RenderingServer.get_current_rendering_driver_name(), RenderingServer.get_video_adapter_api_version(), ", ".join(OS.get_video_adapter_driver_info())])
		v.append("screen %s, window %s, sound %s" % [DisplayServer.screen_get_size(), DisplayServer.window_get_size(), AudioServer.get_driver_name()])
	var p := Prefs.v
	v.append("view %s, folk %s, finery %s, shadows %s, scale %s, interface %s, vsync %s, fullscreen %s, smooth %s, thoughts %s" % [p["view"], p["folk"], p["finery"], p["shadows"], p["scale"], p["ui"], p["vsync"], p["fullscreen"], p["smooth"], p["llm_on"] or p["llm_all"]])
	return v


static func _open() -> void:
	_f = FileAccess.open(NOW, FileAccess.WRITE)
	_lines = 0
	if _f:
		_f.store_line(_head)
		_f.flush()


## The old one, and the end of what the engine wrote down of the same game: one file, that one can send to somebody.
static func _put_aside(was: String) -> void:
	var said := ""
	var newest := ""
	for n in DirAccess.get_files_at(DIR):
		# (the one that is being written now is called `godot.log`; those before it have the hour they were put away in their name)
		if n.begins_with("godot") and n.ends_with(".log") and n != "godot.log" and n > newest:
			newest = n
	if newest != "":
		var v := FileAccess.get_file_as_string(DIR + "/" + newest).split("\n")
		said = "\n".join(v.slice(maxi(v.size() - 160, 0)))
	var f := FileAccess.open(LOST, FileAccess.WRITE)
	if f:
		var v := was.split("\n")
		f.store_string("%s\n\n%s\n\n---- what the engine said last (%s)\n%s\n" % ["\n".join(v.slice(0, 5)), "\n".join(v.slice(maxi(v.size() - 400, 5))), newest, _plain(said)])


## The folders in what the engine said are called after whoever has them: that is nobody's business.
static func _plain(s: String) -> String:
	for p: Array in [[OS.get_user_data_dir(), "user:/"], [ProjectSettings.globalize_path("res://").trim_suffix("/"), "res:/"], [OS.get_environment("USERPROFILE"), "~"], [OS.get_environment("HOME"), "~"]]:
		var from := String(p[0])
		if from.length() > 3:
			s = s.replace(from, p[1]).replace(from.replace("\\", "/"), p[1])
	return s


## Something is about to be done.
static func note(s: String) -> void:
	if _f == null:
		return
	if _lines > MOST:
		_f.close()
		_open()
		if _f == null:
			return
	_lines += 1
	_f.store_line("%8.2f  %s" % [Time.get_ticks_msec() * 0.001, s.left(300)])
	_f.flush()


## Once a frame: now and then a line that says how things stand.
static func beat(dt: float, where: Callable) -> void:
	if _f == null:
		return
	_t -= dt
	if _t > 0.0:
		return
	_t = BEAT
	note("-- %s | %d MB, video %d MB (textures %d), %d things, %d nodes, %d a second" % [where.call(), int(OS.get_static_memory_usage()) / 1048576, int(Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED)) / 1048576, int(Performance.get_monitor(Performance.RENDER_TEXTURE_MEM_USED)) / 1048576,
		int(Performance.get_monitor(Performance.OBJECT_COUNT)), int(Performance.get_monitor(Performance.OBJECT_NODE_COUNT)), int(Performance.get_monitor(Performance.TIME_FPS))])


## It ends because somebody wanted it to.
static func farewell() -> void:
	note(FAREWELL)
	if _f:
		_f.close()
	_f = null


## Show whoever asks the folder it lies in.
static func show() -> void:
	OS.shell_show_in_file_manager(ProjectSettings.globalize_path(LOST), true)
