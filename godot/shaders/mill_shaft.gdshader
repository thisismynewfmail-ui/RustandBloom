// Light that comes in slanting through a high window and stands in the air of a hall. One long box to each: from the window along the way the light goes, as wide as the window; drawn from the inside, so that one may
// stand in it. No light of the engine and no steps through the air: how long a line is within a box can be worked out, and between the panes there are bars, which one sees all along it as dark edges.
// (An instance: the window, across it X and up it Z, and Y the way the light goes, as far as it is seen; its data: how many panes across and up, how bright, and which one it is. A hundred more: it is the sun
// that comes in there, or the moon, and goes its own way; a window on which it does not stand lets nothing in. Two hundred: a lamp out there, that one only sees by night.)
shader_type spatial;
render_mode unshaded, blend_add, cull_front, depth_test_disabled, depth_draw_never, shadows_disabled, fog_disabled, skip_vertex_transform;
#include "res://shaders/light.gdshaderinc"
#include "res://shaders/lid.gdshaderinc"

uniform sampler2D depth_tex : hint_depth_texture, filter_nearest, repeat_disable;
// what goes by through them: the middle of a frame, and how far round it nothing gets through (`Works::shafts`; nought: nobody)
uniform vec4 passes[16];

varying flat mat4 back; // from the world into the box: x and z -.5 to .5, y 0 at the window to 1 at its end
varying flat vec4 data;
varying flat vec3 hue;
varying flat vec3 way;
varying flat vec2 wide; // the window in metres
varying vec3 at;

float rnd(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}
float soft(vec2 p) {
	vec2 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(rnd(i), rnd(i + vec2(1.0, 0.0)), f.x), mix(rnd(i + vec2(0.0, 1.0)), rnd(i + vec2(1.0, 1.0)), f.x), f.y);
}

void vertex() {
	data = INSTANCE_CUSTOM;
	hue = COLOR.rgb;
	mat4 box = MODEL_MATRIX;
	if (data.w > 200.0) data.z *= 1.0 - smoothstep(0.05, 0.22, dot(sky_ambient, vec3(0.3, 0.5, 0.2)));
	else if (data.w > 100.0) {
		vec3 in_ = normalize(box[1].xyz), down = -sun_state.xyz;
		float into = dot(down, in_);
		// (it comes in where it stands before the window, and high enough for it; and under a thick sky there is none)
		data.z *= smoothstep(0.10, 0.35, into) * smoothstep(0.04, 0.20, sun_state.y) * sun_state.w;
		box[1].xyz = down * length(box[1].xyz);
		hue *= sun_colour.rgb;
	}
	way = normalize(box[1].xyz);
	wide = vec2(length(box[0].xyz), length(box[2].xyz));
	back = inverse(box);
	at = (box * vec4(VERTEX + vec3(0.0, 0.5, 0.0), 1.0)).xyz;
	VERTEX = (VIEW_MATRIX * vec4(at, 1.0)).xyz;
	POSITION = data.z <= 0.001 || cut_off(at, false) ? vec4(2.0, 2.0, 2.0, 1.0) : PROJECTION_MATRIX * vec4(VERTEX, 1.0);
}

// how much gets through the window here (across it and up it, 0 .. 1): bars between the panes, and one pane in five is blind with dirt
float panes(vec2 q, float blur) {
	vec2 n = q * data.xy, f = abs(fract(n) - 0.5) * 2.0;
	vec2 bar = 1.0 - smoothstep(vec2(0.80 - blur), vec2(0.90 + blur), f);
	float dirt = 0.35 + 0.65 * step(0.2, rnd(floor(n) + mod(data.w, 100.0) * 13.0));
	return mix(bar.x * bar.y * dirt, 0.62, clamp(blur * 2.0, 0.0, 1.0));
}

void fragment() {
	vec3 eye = CAMERA_POSITION_WORLD, d = normalize(at - eye);
	vec4 v = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, textureLod(depth_tex, SCREEN_UV, 0.0).r, 1.0);
	float far = v.w <= 1e-6 ? 1e4 : length(v.xyz / v.w);
	vec3 p = (back * vec4(eye, 1.0)).xyz, w = mat3(back) * d;
	vec3 inv = 1.0 / (abs(w) + 1e-6) * (step(vec3(0.0), w) * 2.0 - 1.0);
	vec3 a = (vec3(-0.5, 0.0, -0.5) - p) * inv, b = (vec3(0.5, 1.0, 0.5) - p) * inv;
	vec3 n = min(a, b), f = max(a, b);
	float from = max(max(max(n.x, n.y), n.z), 0.15), to = min(min(min(f.x, f.y), f.z), far);
	if (to <= from) discard;
	float long_ = to - from, sum = 0.0;
	// (looked at in a few places along the line, each picture dot a little farther on than the next, and in such an order that no two neighbours are nearly the same: so the bars do not stand in steps, and there is no
	// grain in it either)
	float jitter = fract(52.9829189 * fract(dot(floor(FRAGCOORD.xy), vec2(0.06711056, 0.00583715))));
	int steps = finery > 2.5 ? 9 : 6;
	for (int i = 0; i < steps; i++) {
		float on = mix(from, to, (float(i) + jitter) / float(steps));
		vec3 q = p + w * on;
		// the farther from the window the less of it is left, and the softer its edges are
		float gone = exp(-q.y * 1.7) * smoothstep(1.0, 0.72, q.y);
		vec2 rim = smoothstep(vec2(0.5), vec2(0.5 - 0.02 - 0.10 * q.y), abs(q.xz));
		float open_ = panes(q.xz + 0.5, 0.05 + 0.42 * q.y);
		vec3 there = eye + d * on;
		// whoever hangs in it, or goes through it, keeps the light from everything behind them: a dark streak down the rest of the way
		for (int k = 0; k < 16; k++) {
			if (passes[k].w <= 0.0) break;
			vec3 o = (back * vec4(passes[k].xyz, 1.0)).xyz;
			if (o.y > q.y || o.y < 0.0) continue;
			vec2 off = (q.xz - o.xz) * wide;
			open_ *= smoothstep(0.55, 1.15, length(off * vec2(1.0, 0.55)) / passes[k].w + (q.y - o.y) * 0.7);
		}
		// slow dust, that comes down through it
		vec2 s = vec2(there.x + there.z * 0.7, there.y * 0.8 + works_clock * 0.10);
		float dust = 0.55 + 0.60 * soft(s * 0.55 + mod(data.w, 100.0) * 5.0) + 0.35 * soft(s * 2.3 + works_clock * 0.05);
		sum += open_ * gone * rim.x * rim.y * dust;
	}
	sum *= long_ / float(steps);
	// (what lies before it takes a part of it away, as of everything)
	float before = exp(-hearth_hi.w * max(from - 3.0, 0.0));
	ALBEDO = hue * data.z * sum * before * (0.75 + 0.45 * pow(max(dot(d, -way), 0.0), 3.0));
}
