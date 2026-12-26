class_name Mirror
extends SubViewport
## A small live window onto one body.

var cam := Camera3D.new()
var _at := Vector3.INF
var _yaw := 0.0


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


## Stand `d` metres in front of whoever faces `yaw` at `at`, looking at height `h`. Whoever walks
## stays in the middle of the glass; only their turning and their bobbing are followed at leisure.
func face(at: Vector3, yaw: float, d: float, h: float, turn := 0.0, fov := 30.0, dt := 0.016) -> void:
	var k := 1.0 - exp(-dt * 7.0)
	var fresh := not _at.is_finite() or _at.distance_to(at) > 4.0
	_yaw = yaw if fresh else lerp_angle(_yaw, yaw, k)
	_at = at if fresh else Vector3(at.x, lerpf(_at.y, at.y, k), at.z)
	cam.fov = fov
	var a := _yaw + turn
	var mid := _at + Vector3(0, h, 0)
	cam.global_transform = Transform3D(Basis.IDENTITY, mid + Vector3(-sin(a) * d, 0.06 * d, -cos(a) * d)).looking_at(mid, Vector3.UP)
