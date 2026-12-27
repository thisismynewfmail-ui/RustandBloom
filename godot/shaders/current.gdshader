// Light with two ends: current, tracers, beams. One instance is one straight piece of it: a white rod, and a sheet of
// colour through the middle of it that `blaze.rs` has turned to whoever is looking.
shader_type spatial;
render_mode unshaded, cull_disabled, blend_add, shadows_disabled, depth_draw_never, fog_disabled;

// colour: its own, and how strongly it shines. Custom: how long it is, metres, which one, how much of its time is over, and what: 0 a piece
// of current, 1 a dash on its way, 2 a beam, 3 a beam with something running along it. 64 more: it belongs to one's own hands
uniform float clock = 0.0;
#include "res://shaders/lid.gdshaderinc"

varying flat vec4 own; // length, which, what, strength
varying flat float gone;
varying vec3 dye;
varying vec2 on;       // along 0 .. 1, across -1 .. 1
varying float sheet;

float hash12(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

void vertex() {
	int w = int(INSTANCE_CUSTOM.w + 0.5);
	own = vec4(INSTANCE_CUSTOM.xy, float(w & 63), COLOR.a);
	gone = INSTANCE_CUSTOM.z;
	dye = COLOR.rgb;
	sheet = step(1.5, UV.x);
	on = vec2(UV.x - 2.0 * sheet, UV.y * 2.0 - 1.0);
	VERTEX.y *= mix(1.0, w % 64 == 1 ? 3.4 : 7.0, sheet);
	POSITION = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	if (w >= 64) POSITION.z = mix(POSITION.z, POSITION.w, 0.92);
	if (cut_off(MODEL_MATRIX[3].xyz, false)) POSITION = vec4(2.0, 2.0, 2.0, 1.0); // (above the cut, with the roofs off)
}

void fragment() {
	int what = int(own.z + 0.5);
	float k = 1.0;
	if (what == 1) {
		// bright at the head, and less and less behind it, in steps
		k = pow(ceil(on.x * 7.0) / 7.0, 2.2);
	} else if (what == 3) {
		float run = floor(on.x * own.x * 5.0 - clock * 34.0);
		k = 0.55 + 0.9 * step(0.62, hash12(vec2(run, floor(own.y * 91.0))));
	} else if (what == 2) {
		// it falls to pieces
		if (hash12(vec2(floor(on.x * own.x * 9.0), own.y * 91.0)) < gone * 1.25 - 0.25) discard;
		k = 0.88 + 0.24 * hash12(vec2(floor(clock * 40.0), own.y * 91.0));
	}
	if (sheet > 0.5) {
		// three steps of it, and then none
		float out_ = floor(abs(on.y) * 3.0);
		ALBEDO = dye * mix(dye, vec3(1.0), out_ < 0.5 ? 0.6 : 0.25) * own.w * k * (out_ < 0.5 ? 0.46 : (out_ < 1.5 ? 0.22 : 0.08));
	} else {
		ALBEDO = mix(dye, vec3(1.0), what == 1 ? 0.45 : 0.62) * own.w * k * 1.2;
	}
}
