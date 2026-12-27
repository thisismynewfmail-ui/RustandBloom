// Flashes, rings, tongues of fire, petals, signs: each a plate with a picture of a few large squares, drawn here and
// not painted. It goes square by square.
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled;

// colour: its own, and how strongly it shines. Custom: how much of its time is over, which one it is, nothing, and
// what (`PICTURES` in `blaze.rs`). 64 more: it belongs to one's own hands
#include "res://shaders/lid.gdshaderinc"

varying flat vec4 own;    // time gone, which, what, strength
varying flat vec2 squares;
varying vec3 dye;

float hash12(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

void vertex() {
	int w = int(INSTANCE_CUSTOM.w + 0.5);
	own = vec4(INSTANCE_CUSTOM.xy, float(w & 63), COLOR.a);
	dye = COLOR.rgb;
	// as large as those of the weapons, until there would be too many
	vec2 size = vec2(length(MODEL_MATRIX[0].xyz), length(MODEL_MATRIX[1].xyz));
	squares = clamp(floor(size * 52.0), vec2(5.0), vec2(26.0));
	POSITION = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	if (w >= 64) POSITION.z = mix(POSITION.z, POSITION.w, 0.92);
	if (cut_off(MODEL_MATRIX[3].xyz, false)) POSITION = vec4(2.0, 2.0, 2.0, 1.0); // (above the cut, with the roofs off)
}

void fragment() {
	vec2 cell = floor(UV * squares);
	vec2 p = (cell + 0.5) / squares, q = p * 2.0 - 1.0;
	float t = own.x, s = own.y * 61.0, r = length(q), y = abs(q.y), grain = hash12(cell + s);
	float a = atan(q.y, q.x);
	int what = int(own.z + 0.5);
	float in_ = -1.0; // how far inside, 0 at the edge .. 1 in the middle
	if (what == 0 || what == 15) {
		// a star with uneven points
		float n = 4.0 + floor(own.y * 3.99);
		float turn = a / TAU * n + own.y * 7.0;
		float point = pow(abs(cos(fract(turn) * PI)), 4.0) * (0.55 + 0.45 * hash12(vec2(floor(turn + 0.5), s)));
		float lim = (0.30 + 0.72 * point) * (1.0 - 0.45 * t);
		in_ = 1.0 - r / lim;
	} else if (what == 1) {
		// a tongue: narrow at the root, broad, and torn at the end
		float w = p.x < 0.28 ? mix(0.40, 1.0, p.x / 0.28) : mix(1.0, 0.0, pow((p.x - 0.28) / 0.72, 0.8));
		w *= 0.72 + 0.45 * hash12(vec2(cell.x, s));
		in_ = (1.0 - y / max(w * (1.0 - 0.4 * t), 0.01)) * (1.0 - 0.55 * p.x);
	} else if (what == 2 || what == 7) {
		float w = mix(0.46, 0.13, t);
		in_ = min(1.0 - r, r - (1.0 - w)) / w;
		// it comes apart
		if (hash12(vec2(floor((a / TAU + 0.5) * 18.0), s)) < t * 0.9 - 0.15) in_ = -1.0;
		if (what == 7 && abs(a) > 1.15) in_ = -1.0;
	} else if (what == 3) {
		float w = pow(sin(clamp(p.x, 0.0, 1.0) * PI), 0.75) * 0.92;
		in_ = 1.0 - y / max(w, 0.01);
		// hollowed out from the root
		if (r < t * 0.8 && p.x < 0.9 - t * 0.3 && in_ > 0.35) in_ = -1.0;
	} else if (what == 4) {
		// a round face, and rays that take turns
		float k = floor((a / TAU + 0.5) * 16.0);
		float ray = (int(k) % 2 == 0 ? 1.0 : 0.72) * step(abs(fract((a / TAU + 0.5) * 16.0) - 0.5), 0.30);
		in_ = r < 0.46 ? 1.0 - r : (r > 0.56 && r < ray ? 0.32 : -1.0);
	} else if (what == 5) {
		// two bars, square at the ends
		float arm = max(abs(q.x), y), thin = min(abs(q.x), y);
		in_ = arm < 0.98 - 0.4 * t ? 1.0 - thin / mix(0.34, 0.12, arm) : -1.0;
	} else if (what == 6) {
		// a sign of theirs, the same on both sides
		vec2 g = floor(UV * 5.0);
		g.x = abs(g.x - 2.0);
		in_ = hash12(g + s) > 0.45 && max(abs(q.x), y) < 1.0 ? 0.30 + 0.5 * hash12(g + s + 3.0) : -1.0;
	} else if (what == 8) {
		// a splinter of ice, one side of it in the light
		float w = p.x < 0.35 ? p.x / 0.35 : (1.0 - p.x) / 0.65;
		in_ = y < w ? (q.y > 0.0 ? 0.75 : 0.25) : -1.0;
	} else if (what == 9) {
		float lean = (hash12(vec2(floor(t * 9.0), s)) - 0.5) * 0.7 * p.x;
		float w = p.x < 0.22 ? 0.35 + p.x * 2.6 : (1.0 - p.x) * 1.18;
		in_ = (1.0 - abs(q.y - lean) / max(w * (0.8 + 0.4 * hash12(vec2(cell.x, s + floor(t * 9.0)))), 0.01)) * (1.0 - 0.5 * p.x);
	} else if (what == 10) {
		float lim = 0.50 + 0.45 * hash12(vec2(floor((a / TAU + 0.5) * 9.0), s));
		in_ = 1.0 - r / lim;
	} else if (what == 11) {
		float k = fract(r * 3.0 - t * 2.0);
		in_ = r < 1.0 && k < 0.42 && hash12(vec2(floor(r * 3.0 - t * 2.0), floor((a / TAU + 0.5) * 14.0)) + s) > t * 0.8 ? 0.4 * (1.0 - r) + 0.15 : -1.0;
	} else if (what == 13) {
		float bend = q.x * q.x * 0.55 - 0.25;
		in_ = 1.0 - abs(q.y - bend) / max((1.0 - abs(q.x)) * 0.42, 0.01);
	} else {
		in_ = 0.6;
	}
	if (in_ < 0.0) discard;
	// what is left goes a square at a time
	if (grain < smoothstep(0.45, 1.0, t) * (1.1 - 0.5 * in_)) discard;
	float step_ = floor(clamp(in_ + (grain - 0.5) * 0.16 - 0.35 * t, 0.0, 0.999) * 4.0) / 3.0;
	// its colour is deepest at the edge
	vec3 c = step_ < 0.2 ? dye * dye : (step_ < 0.5 ? dye * mix(dye, vec3(1.0), 0.55) : mix(dye, vec3(1.0), step_ < 0.9 ? 0.45 : 0.88));
	float k = own.w * (0.62 + 0.38 * step_) * (1.0 - 0.35 * t);
	if (what == 9) {
		// red at the tips, and never quite white
		c = step_ < 0.2 ? vec3(0.95, 0.10, 0.006) : (step_ < 0.5 ? vec3(1.0, 0.33, 0.02) : (step_ < 0.9 ? vec3(1.0, 0.62, 0.10) : vec3(1.0, 0.86, 0.42)));
	}
	if (what == 15) {
		// theirs swallow light instead
		c = step_ < 0.2 ? dye : vec3(0.002);
	}
	ALBEDO = c * k;
}
