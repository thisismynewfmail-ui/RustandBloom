// The round window of a great house as the street sees it, and the slit of the black one: milk glass between iron bars, lit from within; and on it whoever goes by in there, on the wheels, between the glass and the
// great lamp. Nobody has to be there for that: the window is told where sixteen of them are (`bloom_godot/src/great_window.rs`), and draws their shadows itself, so one sees them from any distance.
// In squares, as everything here is painted: four to a hand's breadth would be too fine for glass that is seen from over the road.
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled;
#include "res://shaders/light.gdshaderinc"
#include "res://shaders/lid.gdshaderinc"

// half as wide and as high as it is, metres; round (1) or a slit (0); and how many metres from bar to bar (nought: it stands behind panes and bars that are there; less: there is no glass, and only whoever goes by is seen)
uniform vec4 size = vec4(7.0, 7.0, 1.0, 3.0);
// whoever goes by: where the middle of them falls on it, metres from its own middle, how many times as large as they are, and how dark (nought: nobody)
uniform vec4 shades[16];
// the light behind it: its colour, and how strong it is just now; and how strongly the fires come up from below
uniform vec4 lamp = vec4(1.0, 0.74, 0.42, 1.0);
uniform float fires = 0.6;

varying vec3 at;
varying vec2 on;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	on = VERTEX.xy;
	if (cut_off(at, false)) VERTEX = vec3(0.0);
}
float box(vec2 p, vec2 mid, vec2 half_) {
	vec2 d = abs(p - mid) - half_;
	return max(d.x, d.y);
}
// Somebody in a suspension frame, seen from the front or from behind, in metres from the middle of them: how far it is to the edge of them.
float somebody(vec2 p) {
	float q = length((p - vec2(0.0, 0.93)) * vec2(1.0, 0.86)) - 0.115; // the head
	q = min(q, box(p, vec2(0.0, 0.50), vec2(0.17, 0.27)));             // the trunk
	q = min(q, box(p, vec2(0.0, 0.10), vec2(0.155, 0.16)));
	q = min(q, box(p, vec2(0.0, -0.45), vec2(0.115, 0.46)));           // the legs, together
	vec2 s = vec2(abs(p.x), p.y);
	q = min(q, box(s, vec2(0.27, 0.52), vec2(0.045, 0.24)));           // the arms, down to the cuffs
	q = min(q, box(s, vec2(0.43, 0.55), vec2(0.022, 0.80)));           // the frame: two bars, the yoke over them, the plate
	q = min(q, box(p, vec2(0.0, 1.36), vec2(0.45, 0.035)));
	q = min(q, box(p, vec2(0.0, 1.62), vec2(0.03, 0.28)));
	return min(q, box(p, vec2(0.0, -0.95), vec2(0.17, 0.03)));
}

void fragment() {
	vec2 p = (floor(on * 16.0) + 0.5) / 16.0;
	float r = size.z > 0.5 ? length(p) / size.x : 0.0;
	if (r > 1.0 || abs(p.x) > size.x || abs(p.y) > size.y) discard;
	// ---- the glass: one pane lets through more than the next, and in the corners there is dirt
	vec2 n = p / (size.w > 0.0 ? size.w : 3.0) + 0.5, cell = floor(n), f = abs(fract(n) - 0.5) * 2.0;
	float pane = 0.72 + 0.28 * hash12(cell + 7.0) - 0.30 * pow(max(f.x, f.y), 6.0) - 0.10 * hash12(floor(p * 16.0));
	// (the lamp stands behind it as a round light, and the fires come up from under it)
	float glow = 0.42 + 0.58 * exp(-dot(p, p) / (size.x * size.x * 0.9));
	vec3 c = lamp.rgb * lamp.a * glow * pane;
	float up = clamp(0.5 - p.y / (2.0 * size.y), 0.0, 1.0);
	c += vec3(1.0, 0.36, 0.10) * fires * up * up * pane * (0.85 + 0.15 * sin(works_clock * 3.1 + cell.x));
	// ---- whoever goes by
	float dark = 0.0;
	for (int i = 0; i < 16; i++) {
		if (shades[i].w <= 0.0) break;
		float k = shades[i].z;
		// (the nearer they are to the lamp the larger they are, and the softer)
		float soft = 0.012 + 0.010 * k;
		float d = somebody((p - shades[i].xy) / k);
		dark = max(dark, shades[i].w * (1.0 - smoothstep(-soft, soft, d)));
	}
	if (size.w < 0.0) {
		if (dark < 0.5) discard;
		c = vec3(0.006, 0.003, 0.002);
	}
	c *= 1.0 - 0.94 * dark;
	// ---- and the bars before it
	float bar = size.w > 0.0 ? step(1.0 - 0.17 / size.w * 2.0, max(f.x, f.y)) : 0.0;
	if (size.z > 0.5 && size.w > 0.0) bar = max(bar, step(0.955, r));
	vec3 iron = vec3(0.030, 0.022, 0.020) * (0.6 + 0.8 * hash12(floor(p * 16.0) + 3.0));
	ALBEDO = mix(c, iron, bar);
}
