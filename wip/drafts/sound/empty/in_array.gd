extends SceneTree
func _init() -> void:
	var p := AudioStreamPlayer3D.new()
	AudioServer.add_bus()
	AudioServer.set_bus_name(1, "Hall")
	p.bus = "Hall"
	print("in array of strings: ", p.bus in ["Hall", "Deep"], "; as a string: ", String(p.bus) in ["Hall", "Deep"], "; equal: ", p.bus == "Hall")
	p.free()
	quit()
