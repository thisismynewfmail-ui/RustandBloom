// A lamp in air that is full of soot: a halo round it, and the cone it throws. One card to a lamp, only as large as there is anything to be seen on it; whatever
// stands in front of the lamp stands in the light. (The same sum as for the fires in `mill_haze.gdshader`.)
//   the matrix: [0] its colour times how strong it is, [1] which way it shines, [2] how far one sees of it, the cone (cosine; -1: all round), how thick the air is
shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, skip_vertex_transform, depth_test_disabled, depth_draw_never, shadows_disabled, fog_disabled;
#include "res://shaders/lid.gdshaderinc"

uniform sampler2D depth_tex : hint_depth_texture, filter_nearest, repeat_disable;
global uniform float works_clock;
global uniform vec4 works_bank; // (w: it is one of the great houses)
float hash12(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}
float soft(vec2 p) {
	vec2 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash12(i), hash12(i + vec2(1.0, 0.0)), f.x), mix(hash12(i + vec2(0.0, 1.0)), hash12(i + vec2(1.0, 1.0)), f.x), f.y);
}
varying flat vec3 hue;
varying flat vec3 way;
varying flat vec3 own;
varying flat vec3 mid;
varying vec3 at;

void vertex() {
	hue = MODEL_MATRIX[0].xyz;
	way = MODEL_MATRIX[1].xyz;
	own = MODEL_MATRIX[2].xyz;
	mid = MODEL_MATRIX[3].xyz;
	vec3 right = INV_VIEW_MATRIX[0].xyz, up = INV_VIEW_MATRIX[1].xyz;
	at = mid + (right * VERTEX.x + up * VERTEX.y) * 2.0 * own.x;
	POSITION = cut_off(mid, false) ? vec4(2.0, 2.0, 2.0, 1.0) : PROJECTION_MATRIX * VIEW_MATRIX * vec4(at, 1.0);
}

void fragment() {
	vec4 v = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, textureLod(depth_tex, SCREEN_UV, 0.0).r, 1.0);
	float far = v.w <= 1e-6 ? 1e4 : length(v.xyz / v.w);
	vec3 eye = CAMERA_POSITION_WORLD, d = normalize(at - eye), h = mid - eye;
	float t0 = dot(h, d), off2 = max(dot(h, h) - t0 * t0, 0.0), off = sqrt(off2);
	float near = sqrt(off2 + 0.012);
	float a = max(t0 - own.x, 0.3), b = min(t0 + own.x, far);
	if (b <= a) discard;
	float k = max(1.0 - off / own.x, 0.0);
	float round_ = atan((b - t0) / near) - atan((a - t0) / near);
	float much = round_ / near * k * k;
	// the cone: by which side of the lamp the line goes past it
	if (own.y > -0.99) {
		vec3 past = eye + d * clamp(t0, a, b) - mid;
		float c = dot(past, way) / max(length(past), 1e-3);
		// (its shade ends somewhere, and so does its light: a hard edge, and a hot middle. The glare is only round the bulb; what stands under it is a beam with smoke in it, that drifts)
		float inside = smoothstep(own.y - 0.02, own.y + 0.05, c) * (0.45 + 0.75 * smoothstep(own.y, 1.0, c));
		float smoke = 0.55 + 0.90 * soft(vec2(past.x + past.z, past.y * 1.3 + works_clock * 0.17) * 1.15 + mid.xz);
		much = much * (exp(-off * 7.0) + 0.02) + 1.5 * round_ / (0.75 + near) * k * inside * smoke;
	}
	// (in a great hall one stands under lamps that are as large as a house: whoever is in the light of one sees what it falls on, and not the light)
	if (works_bank.w > 0.0) {
		vec3 out_ = eye - mid;
		float in_it = max(1.0 - length(out_) / own.x, 0.0) * (own.y > -0.99 ? 0.35 + 0.65 * smoothstep(own.y - 0.05, own.y + 0.15, dot(out_, way) / max(length(out_), 1e-3)) : 1.0);
		much *= 1.0 - 0.9 * smoothstep(0.0, 0.5, in_it);
	}
	ALBEDO = hue * own.z * much;
}
