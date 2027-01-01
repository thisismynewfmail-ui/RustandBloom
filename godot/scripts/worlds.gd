class_name Worlds
extends RefCounted
## The shelf of saved worlds.

const ROOT := "user://worlds"
## And where everybody has a folder who has had a language model for a mind, of whatever world they are (`llm/agent/keep.rs`).
const MINDS := "user://agent_npcs"


static func all() -> Array:
	var v := []
	var d := DirAccess.open(ROOT)
	if d == null:
		return v
	for n in d.get_directories():
		var f := "%s/%s/world.json" % [ROOT, n]
		if not FileAccess.file_exists(f):
			continue
		var j = JSON.parse_string(FileAccess.get_file_as_string(f))
		if not j is Dictionary:
			continue
		j["folder"] = n
		j["saved"] = FileAccess.get_modified_time(f)
		var p := "%s/%s/picture.png" % [ROOT, n]
		if FileAccess.file_exists(p):
			var i := Image.load_from_file(ProjectSettings.globalize_path(p))
			if i:
				j["pic"] = ImageTexture.create_from_image(i)
		v.append(j)
	v.sort_custom(func(a, b): return a["saved"] > b["saved"])
	return v


## A folder name nobody else is using.
static func free_name(n: String) -> String:
	var s := n.strip_edges().validate_filename()
	if s == "":
		s = "world"
	var k := s
	var i := 2
	while DirAccess.dir_exists_absolute("%s/%s" % [ROOT, k]):
		k = "%s %d" % [s, i]
		i += 1
	return k


## A world is thrown away, and with it whatever its people remember who had a folder of their own.
static func remove(n: String) -> void:
	_clear("%s/%s" % [ROOT, n])
	BloomWorld.forget_minds(ProjectSettings.globalize_path(MINDS), n)


static func _clear(p: String) -> void:
	var d := DirAccess.open(p)
	if d == null or not p.begins_with(ROOT + "/"):
		return
	for f in d.get_files():
		d.remove(f)
	for s in d.get_directories():
		_clear("%s/%s" % [p, s])
	DirAccess.remove_absolute(p)
