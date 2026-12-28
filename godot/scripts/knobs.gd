extends Node
## Numbers of the light that can be turned while one plays: `godot --path godot -- play seed=5 culture=2 knobs=/tmp/knobs.txt`, and that file open beside it in whatever one writes with. It is looked at twice a
## second; as soon as it has been saved the picture has the new numbers. If there is none it is made, with every name in it and nothing turned yet. A line that begins with `#` says nothing.

const NAMES := {
	"dusk.flood": "how much there is where a lamp's light runs round the corners (.50)",
	"dusk.steep": "how fast that falls off (1.5)",
	"dusk.own": "how much of its own colour that has, and not the house's (.80)",
	"dusk.feet": "what there is where no lamp is: enough to see one's feet by (.045)",
	"dusk.shaft": "the light that stands in the shaft and comes up from the pit (.95)",
	"dusk.climbs": "how far up it still has a third of its strength, metres (18)",
	"dusk.column": "how much the smoke in the shaft glows with it (.030)",
	"dusk.fire": "the fires themselves (1)",
	"dusk.lamp": "a lamp that hangs there: how strongly it lights what it shines on (4.4)",
	"dusk.cone": "and how much of its cone one sees in the smoke (1)",
	"dusk.halo": "the glare round a lamp (1)",
	"dusk.small": "the lamps the machines have themselves (1)",
	"dusk.flash": "sparks and arcs (1)",
	"dusk.soot": "how thick the air is (1)",
	"dusk.upstairs": "how much of that there still is at the top of the house (.62)",
	"dusk.eye": "how far one's eye is open in there; it does not get used to it (1.2)",
	"dusk.embers": "how many embers go up the shaft in a second (5)",
	"laps.own": "1: what a frame costs is measured by how long this thread has been at work, and not by the clock on the wall",
}
var game: Node
var path := ""
var _when := 0
var _t := 0.0


func _ready() -> void:
	if path in ["", "1"]:
		path = "user://knobs.txt"
	if not FileAccess.file_exists(path):
		var f := FileAccess.open(path, FileAccess.WRITE)
		if f == null:
			return
		for n: String in NAMES:
			f.store_line("# %-14s 1.0   %s" % [n, NAMES[n]])
	print("numbers are read from ", ProjectSettings.globalize_path(path))


func _process(dt: float) -> void:
	_t -= dt
	if _t > 0.0 or game.world == null or not game.playing:
		return
	_t = 0.5
	var when := FileAccess.get_modified_time(path)
	if when == _when:
		return
	_when = when
	for line in FileAccess.get_file_as_string(path).split("\n", false):
		var w := line.strip_edges().split(" ", false)
		if w.size() >= 2 and not w[0].begins_with("#") and w[1].is_valid_float():
			game.world.sky.tune(w[0], float(w[1]))
