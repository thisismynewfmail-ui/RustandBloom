#!/bin/bash
# part.sh <name of the open game> <parts, with commas> <seconds> [key=value ..]: the parts of drill_desks.gd as it is in my copy just now, with the pages as they are there
S=/tmp/claude-0/s/988394540130/scratchpad; n=$1; p=$2; t=$3; shift 3
kv=""; for a in "$@"; do kv="$kv	game.args[\"${a%%=*}\"] = \"${a#*=}\"
"; done
{ cat <<G
func go() -> void:
	var from := "$S/copy/screens/godot/scripts/"
	for n in ["ui/works_iron", "ui/works_page", "ui/works_house", "ui/works_desk", "ui/works_intake", "ui/works_store", "ui/works_tally"]:
		var s: GDScript = load("res://scripts/%s.gd" % n)
		var t := FileAccess.get_file_as_string(from + n + ".gd")
		if t != s.source_code:
			s.source_code = t
			if s.reload() != OK:
				print("== ", n, " does not compile")
$kv
	var c := GDScript.new()
	c.source_code = FileAccess.get_file_as_string("$S/mill/screens/src/drill_desks.gd")
	if c.reload() != OK:
		print("== the drill does not compile")
		return
	var m = c.new(d)
	for q in "$p".split(","):
		d.bad = 0
		var t := Time.get_ticks_msec()
		await m.call("_" + q)
		game.shut_all()
		print("== %s: %d failed, %.0f s" % [q, d.bad, (Time.get_ticks_msec() - t) * 0.001])
G
} | $S/mill/screens/ask.sh $n $t
