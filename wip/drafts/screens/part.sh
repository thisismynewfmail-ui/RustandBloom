#!/bin/bash
# part.sh <name of the open game> <parts, with commas> <seconds> [key=value ..]: the parts of drill_desks.gd as it is in my copy just now, with the pages as they are there
S=/tmp/claude-0/s/988394540130/scratchpad; n=$1; p=$2; t=$3; shift 3
kv=""; for a in "$@"; do kv="$kv	game.args[\"${a%%=*}\"] = \"${a#*=}\"
"; done
{ cat <<G
func go() -> void:
	d._late = 300.0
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
	# (whatever is at it yet from the last time stops at the next desk)
	var of := int(game.get_meta("of", 0)) + 1
	game.set_meta("of", of)
	var code := FileAccess.get_file_as_string("$S/mill/screens/src/drill_desks.gd")
	for f in ["func _before(st: String) -> bool:\\n", "func _lever(s: Screen, st: String, o: String, n: int) -> bool:\\n", "func _on(secs: float, until := Callable()) -> float:\\n"]:
		if not f in code:
			print("== there is no ", f)
		code = code.replace(f, f + "\\tif int(game.get_meta(\"of\")) != %d:\\n\\t\\tawait d._wait(99999.0)\\n" % of)
	c.source_code = code
	if c.reload() != OK:
		print("== the drill does not compile")
		return
	var m = c.new(d)
	# (kept, whatever comes: whoever still waits in it is not to lose it while they end)
	game.set_meta("kept%d" % of, [c, m])
	for q in "$p".split(","):
		d.bad = 0
		var t := Time.get_ticks_msec()
		await m.call("_" + q)
		game.shut_all()
		print("== %s: %d failed, %.0f s" % [q, d.bad, (Time.get_ticks_msec() - t) * 0.001])
G
} | $S/mill/screens/ask.sh $n $t
