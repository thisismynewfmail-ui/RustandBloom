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
	// the shaft, from the roof of the hall under it up to its lid
	vec2 up = vec2(1.0, 0.0);
	if (works_shaft.w > 0.0) {
		up = inside(eye, inv, vec3(hearth_shaft.x, hearth_slab.x - 7.0, hearth_shaft.y), vec3(hearth_shaft.z, works_shaft.z, hearth_shaft.w), far);
		up.x = max(up.x, 0.5);
	}
	if (ab.y <= ab.x && up.y <= up.x) discard;
	float to_metre = hearth_hi.w * air.w;
	vec3 sum = vec3(0.0);
	float left = 1.0;
	if (ab.y > ab.x) {
		// it is never quite even: it drifts, slowly, and lies in folds
		vec3 mid = eye + d * min(ab.x + 7.0, ab.y);
		float folds = 0.72 + 0.56 * (soft(mid.xz * 0.21 + vec2(works_clock * 0.06, -works_clock * 0.04)) * 0.6 + soft(vec2(mid.x + mid.z, mid.y * 1.7 - works_clock * 0.22) * 0.33) * 0.4);
		float thick = to_metre * (ab.y - ab.x) * folds;
		if (air.x > 0.0) {
			vec2 over = inside(eye, inv, vec3(hearth_lo.x, hearth_hi.y - air.y, hearth_lo.z), hearth_hi.xyz, far);
			vec3 at = eye + d * over.x;
			thick += air.x * air.w * max(over.y - max(over.x, CLEAR), 0.0) * (0.6 + 0.8 * soft(at.xz * 0.16 + works_clock * 0.05));
		}
		left = exp(-thick);
		// (over the foundry only what is near the shaft has anything to glow with)
		vec3 there = eye + d * mix(ab.x, min(ab.y, ab.x + 16.0), 0.5);
		vec2 off = max(max(hearth_shaft.xy - there.xz, there.xz - hearth_shaft.zw), vec2(0.0));
		sum = hue * (1.0 - left) * (works_shaft.w > 0.0 && there.y > hearth_slab.x ? 0.16 + 0.55 * exp(-length(off) / 3.5) * exp(-max(there.y - hearth_slab.x, 0.0) / works_shaft.y) : 1.0);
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
			sum += much * fire_hue(min(near / hearth_far[i] * 2.4, 1.0));
		}
	}
	// the smoke over them, as it stands in the shaft: brightest at the bottom, in rolls that climb; what hangs in it is black before it
	if (up.y > up.x) {
		float high = works_shaft.y * 1.25;
		float a = max((eye.y + d.y * up.x - hearth_slab.x) / high, -0.35), b = max((eye.y + d.y * up.y - hearth_slab.x) / high, -0.35);
		float many = (abs(b - a) < 0.02 ? exp(-0.5 * (a + b)) : (exp(-min(a, b)) - exp(-max(a, b))) / abs(b - a)) * (up.y - up.x);
		// (where along the line most of it is: at its lower end)
		vec3 at = eye + d * mix(up.x, up.y, b < a ? 0.62 : 0.38);
		vec2 q = vec2(at.x * 0.8 + at.z * 1.1, at.y * 0.55 - works_clock * 0.62);
		float rolls = 0.42 + 0.85 * soft(q * 0.30) + 0.38 * soft(q * 0.83 + 11.0) - 0.10 * soft(q * 2.1 + 5.0);
		// (it stands thicker in the middle than at the rims)
		vec2 rim = abs(at.xz - (hearth_shaft.xy + hearth_shaft.zw) * 0.5) / ((hearth_shaft.zw - hearth_shaft.xy) * 0.5);
		rolls *= 1.0 - 0.45 * pow(clamp(max(rim.x, rim.y), 0.0, 1.0), 3.0);
		many *= rolls;
		// (smoke throws light on the way it was going: whoever looks down into it looks into the fire, and whoever looks up from the pit sees how black it is)
		many *= mix(0.14, 1.30, smoothstep(-0.65, 0.85, -d.y));
		float behind = exp(-to_metre * max(up.x - CLEAR, 0.0) * 1.2);
		float hides = exp(-many * 0.034);
		sum = mix(sum, sum * hides, behind) + works_shaft.w * works_shaft.x * many * behind * fire_hue(clamp(0.22 + 0.62 * min(a, b) + 0.25 * max(d.y, 0.0), 0.0, 1.0));
		left *= mix(1.0, hides, behind);
	}
	ALBEDO = sum;
	ALPHA = 1.0 - left;
}
