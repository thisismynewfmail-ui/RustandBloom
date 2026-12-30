// The glasses in the cabin of a great works: one picture for ten of them (`bloom_godot/src/works_tubes.rs`). Of each it is known what it is: a tube, lamps in the holes of a board, or ink on paper; whether it is round; and where on itself one is.
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, depth_draw_never;
#include "res://shaders/lid.gdshaderinc"

uniform sampler2D sheet : filter_linear, repeat_disable;
uniform vec3 glow = vec3(0.34, 1.0, 0.56);
uniform float lit = 1.0; // 0: there is no current in it

varying vec3 at;
varying vec4 sort;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	sort = COLOR;
	if (cut_off(at, false)) VERTEX = vec3(0.0);
}

void fragment() {
	float v = texture(sheet, UV).r;
	vec2 p = UV2 * 2.0 - 1.0;
	if (sort.r > 0.75) {
		// ink
		ALBEDO = vec3(0.10, 0.08, 0.09);
		ALPHA = v * 0.9;
	} else if (sort.r > 0.25) {
		// a lamp in a hole
		ALBEDO = mix(glow, vec3(1.0), v * v * 0.5) * (0.5 + 1.8 * v);
		ALPHA = v * lit;
	} else {
		if (sort.g > 0.5 && dot(p, p) > 1.0) discard;
		if (sort.g < 0.5 && pow(abs(p.x), 8.0) + pow(abs(p.y), 8.0) > 1.0) discard;
		// (what stood there a moment ago is still there, faintly: the light of a tube is never quite sharp)
		float soft = 0.25 * (texture(sheet, UV + vec2(0.0016, 0.0)).r + texture(sheet, UV - vec2(0.0016, 0.0)).r + texture(sheet, UV + vec2(0.0, 0.0032)).r + texture(sheet, UV - vec2(0.0, 0.0032)).r);
		float line = 0.82 + 0.18 * sin(UV.y * 512.0 * 3.14159);
		float band = 0.05 * exp(-pow((fract(UV2.y - TIME * 0.13) - 0.5) * 8.0, 2.0));
		float edge = 1.0 - 0.45 * dot(p, p) * 0.5;
		float k = (max(v, soft * 0.8) * line + band + 0.030) * edge * lit;
		ALBEDO = mix(glow, vec3(1.0), clamp(v * v * 0.55, 0.0, 1.0)) * k * 1.7 + vec3(0.012, 0.014, 0.012);
		ALPHA = 1.0;
	}
}
