extends Control
## Under the skin of the simulation (F7).

var game: Node
var world: BloomWorld


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func _process(_dt: float) -> void:
	queue_redraw()


func _draw() -> void:
	UI.text(self, Vector2(20, 40), "%d fps" % Engine.get_frames_per_second(), 18)
