extends RefCounted
## Motion strips: the same person at successive instants, side by side.

const STEP := 1.0 / 60.0


## `spec`: puppet options plus speed, yaw (view), warm (seconds), span (seconds).
static func fill(rigs: Array, spec: Dictionary, spacing: float, z: float) -> void:
	var n := rigs.size()
	for i in n:
		var r: NpcRig = rigs[i]
		var view := deg_to_rad(float(spec.get("view", 90.0)))
		var speed := float(spec.get("speed", 0.0))
		var t_end := float(spec.get("warm", 1.6)) + float(spec.get("span", 1.0)) * i / n
		var pos := Vector3.ZERO
		var fwd := Vector3(0, 0, -1)
		var o := spec.duplicate()
		var t := 0.0
		var struck := false
		while t < t_end:
			o["vel"] = fwd * speed
			if spec.get("stance", "") == "climb":
				pos.y += 0.5 * STEP
			pos += fwd * speed * STEP
			o["pos"] = pos
			if spec.has("look"):
				o["gaze"] = pos + spec["look"]
			if spec.has("reach"):
				o["tgt"] = pos + spec["reach"]
			if spec.has("strike") and not struck and t > float(spec.get("warm", 1.6)) - 0.02:
				r.strike(spec["strike"], spec.get("dir", Vector3(0, 0, 1)), float(spec.get("force", 30.0)))
				struck = true
			r.puppet(STEP, o)
			t += STEP
		r.position = Vector3((i - (n - 1) * 0.5) * spacing, float(spec.get("lift", 0.0)), z)
		r.rotation.y = view
