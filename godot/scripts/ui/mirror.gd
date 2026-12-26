class_name Mirror
extends SubViewport
## A small live window onto one body.

var cam := Camera3D.new()
var _first := true


func _init(px := Vector2i(300, 460), own := true) -> void:
	size = px
	msaa_3d = Viewport.MSAA_4X
	render_target_update_mode = SubViewport.UPDATE_ALWAYS
	transparent_bg = true
	add_child(cam)
	cam.near = 0.05
	cam.far = 7.0
	# one body alone, on nothing: one's own, or whoever is sitting for the picture
	cam.cull_mask = 2 if own else 8
	var env := Environment.new()
	env.background_mode = Environment.BG_CLEAR_COLOR
	env.tonemap_mode = Environment.TONE_MAPPER_LINEAR
	cam.environment = env


## Stand `d` metres in front of whoever faces `yaw` at `at`, looking at height `h`.
func face(at: Vector3, yaw: float, d: float, h: float, turn := 0.0, fov := 30.0, dt := 0.016) -> void:
	cam.fov = fov
	var a := yaw + turn
	var mid := at + Vector3(0, h, 0)
	var eye := mid + Vector3(-sin(a) * d, 0.06 * d, -cos(a) * d)
	var t := Transform3D(Basis.IDENTITY, eye).looking_at(mid, Vector3.UP)
	cam.global_transform = t if _first else cam.global_transform.interpolate_with(t, 1.0 - exp(-dt * 8.0))
	_first = false
