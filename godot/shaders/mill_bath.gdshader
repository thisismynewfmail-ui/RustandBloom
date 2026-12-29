// A bath of running metal, seen from above: a sheet a finger's breadth over whatever holds it. Where something is poured into it, it is white, and rings go out.
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, fog_disabled;
#include "res://shaders/light.gdshaderinc"
#include "res://shaders/lid.gdshaderinc"
#include "res://shaders/mill_melt.gdshaderinc"

instance uniform vec4 pours = vec4(0.0); // where something goes into it (x, z), how much, and how hot it is as a whole
varying vec3 at;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	POSITION = cut_off(at, false) ? vec4(2.0, 2.0, 2.0, 1.0) : PROJECTION_MATRIX * VIEW_MATRIX * vec4(at, 1.0);
}

void fragment() {
	vec2 t = floor(at.xz * 32.0);
	float r = distance((t + 0.5) / 32.0, pours.xy);
	float near = pours.z * exp(-r * r * 1.6);
	float ring = pours.z * 0.10 * sin(r * 13.0 - works_clock * 9.0) * exp(-r * 0.9);
	vec3 c = molten(t, clamp(pours.w + near * 0.6 + ring, 0.0, 1.0), works_clock);
	ALBEDO = near > 0.55 ? glow_of(0.72 + 0.28 * near) : c;
}
