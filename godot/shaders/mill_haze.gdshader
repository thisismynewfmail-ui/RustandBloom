// The air of the works: soot that shines round every fire and takes away whatever is behind it, and only within the hall. One sheet before everything that is
// solid, one look at how far off that is; no light is marched through anything: how much of a fire's light there is all along a line can be worked out
// (`bloom_mill/src/hall.rs`, `through`).
shader_type spatial;
render_mode unshaded, blend_premul_alpha, cull_disabled, depth_test_disabled, depth_draw_never, shadows_disabled, fog_disabled;
#include "res://shaders/hearth.gdshaderinc"

uniform sampler2D depth_tex : hint_depth_texture, filter_nearest, repeat_disable;
// how much more of it hangs under the roof, to the metre, and how deep it hangs; how brightly it shines round a fire; how much of all this there is just now
uniform vec4 air = vec4(0.05, 5.0, 10.0, 1.0);
uniform vec3 hue = vec3(0.020, 0.0066, 0.0007);
const float CLEAR = 3.0; // so far off it begins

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

void vertex() {
	POSITION = vec4(VERTEX.xy * 2.0, 1.0, 1.0);
}

// so much of a line lies between two corners: from where, to where
vec2 inside(vec3 p, vec3 inv, vec3 lo, vec3 hi, float far) {
	vec3 a = (lo - p) * inv, b = (hi - p) * inv;
	vec3 n = min(a, b), f = max(a, b);
	float from = max(max(max(n.x, n.y), n.z), 0.0);
	return vec2(from, max(min(min(min(f.x, f.y), f.z), far), from));
}

void fragment() {
	vec4 v = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, textureLod(depth_tex, SCREEN_UV, 0.0).r, 1.0);
	vec3 seen = v.xyz / v.w;
	float far = v.w <= 1e-6 ? 1e4 : length(seen);
	vec4 ahead = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, 0.5, 1.0);
	vec3 d = normalize(mat3(INV_VIEW_MATRIX) * (ahead.xyz / ahead.w));
	vec3 eye = CAMERA_POSITION_WORLD;
	vec3 inv = 1.0 / (abs(d) + 1e-5) * (step(vec3(0.0), d) * 2.0 - 1.0);
	vec2 ab = inside(eye, inv, hearth_lo.xyz, hearth_hi.xyz, far);
	ab.x = max(ab.x, CLEAR);
	if (ab.y <= ab.x) discard;
	float to_metre = hearth_hi.w * air.w;
	// it is never quite even: it drifts, slowly, and lies in folds
	vec3 mid = eye + d * min(ab.x + 7.0, ab.y);
	float folds = 0.72 + 0.56 * (soft(mid.xz * 0.21 + vec2(works_clock * 0.06, -works_clock * 0.04)) * 0.6 + soft(vec2(mid.x + mid.z, mid.y * 1.7 - works_clock * 0.22) * 0.33) * 0.4);
	float thick = to_metre * (ab.y - ab.x) * folds;
	if (air.x > 0.0) {
		vec2 up = inside(eye, inv, vec3(hearth_lo.x, hearth_hi.y - air.y, hearth_lo.z), hearth_hi.xyz, far);
		vec3 at = eye + d * up.x;
		thick += air.x * air.w * max(up.y - max(up.x, CLEAR), 0.0) * (0.6 + 0.8 * soft(at.xz * 0.16 + works_clock * 0.05));
	}
	float left = exp(-thick);
	vec3 sum = hue * (1.0 - left);
	// round every fire
	mat4 fires = mat4(hearth_a, hearth_b, hearth_c, hearth_d);
	for (int i = 0; i < 4; i++) {
		if (hearth_far[i] <= 0.0) break;
		vec3 h = fires[i].xyz - eye;
		float t0 = dot(h, d), off2 = max(dot(h, h) - t0 * t0, 0.0);
		float near = sqrt(off2 + 0.5 + 0.5 * hearth_power[i]);
		float k = max(1.0 - sqrt(off2) / hearth_far[i], 0.0);
		float along = (atan((ab.y - t0) / near) - atan((ab.x - t0) / near)) / near;
		vec3 at = eye + d * clamp(t0, ab.x, ab.y);
		float smoky = 0.62 + 0.76 * soft(vec2(at.x + at.z, at.y * 1.4 - works_clock * 0.55) * 0.42 + float(i) * 7.0);
		float much = air.z * to_metre * hearth_power[i] * fires[i].w * along * k * k * k * exp(-to_metre * (clamp(t0, ab.x, ab.y) - ab.x)) * smoky;
		sum += much * mix(FIRE_NEAR, FIRE_AFAR, min(near / hearth_far[i] * 2.4, 1.0));
	}
	ALBEDO = sum;
	ALPHA = 1.0 - left;
}
