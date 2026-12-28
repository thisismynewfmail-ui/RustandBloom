// What is left on a wall or a floor: a hole and what broke off round it, a scorch, frost, something eaten away, a cut.
// Hard squares in line with those of the blocks, half as large. One instance covers one block's share of a mark.
shader_type spatial;
render_mode cull_disabled, skip_vertex_transform, specular_disabled, ambient_light_disabled, shadows_disabled, depth_draw_never;

// the matrix is not a matrix: [0] and [1] the two sides of this piece, [2] where the middle of the whole mark is from
// the middle of this piece, and how large that is, [3] where. Custom: born, which one, the light of its cell (sky, red,
// green, blue, four bits each), what (`LEFT` in `blaze.rs`). Colour: that of the block, and seconds until it is gone
uniform float clock = 0.0;
#include "res://shaders/light.gdshaderinc"
#include "res://shaders/lid.gdshaderinc"

varying flat vec4 lit;
varying flat vec4 own; // age, which, what, how long it lasts
varying flat vec3 mid; // the middle of the mark along both sides, and half its size
varying vec2 spot;     // in the world, along both sides
varying vec3 here;     // and altogether
varying vec3 dye;
varying vec3 amb;

float lump(vec2 p) {
	vec2 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash12(i), hash12(i + vec2(1, 0)), f.x), mix(hash12(i + vec2(0, 1)), hash12(i + vec2(1, 1)), f.x), f.y);
}
// cracks: they run straight for a little, and then a little to one side. How many squares away the nearest is
float cracks(vec2 q, float n, float s, float px) {
	float r = length(q), a = atan(q.y, q.x) / TAU + 0.5, best = 99.0;
	float hop = floor(r * 7.0);
	for (float i = 0.0; i < n; i++) {
		float own_ = (i + 0.35 + 0.5 * hash12(vec2(i, s))) / n;
		if (r > 0.35 + 0.62 * hash12(vec2(i, s + 9.0))) continue;
		float bend = 0.0;
		for (float k = 0.0; k <= hop; k++) bend += (hash12(vec2(i * 7.0 + k, s)) - 0.5) * 0.075;
		float off = abs(fract(a - own_ - bend + 0.5) - 0.5) * TAU * r;
		best = min(best, off / px);
	}
	return best;
}
// thin lines out from the middle, `n` of them, each with a will of its own
float rays(vec2 q, float n, float s, float bend) {
	float a = atan(q.y, q.x) / TAU + 0.5 + bend * (lump(q * 9.0 + s) - 0.5);
	float k = floor(a * n + s);
	float off = abs(fract(a * n + s) - 0.5 + (hash12(vec2(k, s)) - 0.5) * 0.6) / n * TAU * length(q);
	return off + step(0.35 + 0.65 * hash12(vec2(k, s + 5.0)), length(q));
}

void vertex() {
	vec3 u = MODEL_MATRIX[0].xyz, v = MODEL_MATRIX[1].xyz, at = MODEL_MATRIX[3].xyz;
	vec3 w = at + u * VERTEX.x + v * VERTEX.y;
	vec3 a = normalize(u), b = normalize(v), n = cross(a, b);
	if (dot(n, CAMERA_POSITION_WORLD - w) < 0.0) n = -n;
	int l = int(INSTANCE_CUSTOM.z + 0.5);
	lit = vec4(float(l >> 8 & 15), float(l >> 4 & 15), float(l & 15), float(l >> 12 & 15)) / 15.0;
	own = vec4(clock - INSTANCE_CUSTOM.x, INSTANCE_CUSTOM.y * 83.0, INSTANCE_CUSTOM.w, COLOR.a);
	mid = vec3(vec2(dot(at, a), dot(at, b)) + MODEL_MATRIX[2].xy, MODEL_MATRIX[2].z * 0.5);
	spot = vec2(dot(w, a), dot(w, b));
	here = w;
	dye = COLOR.rgb;
	amb = light_on(vec4(kindle(lit.rgb, w), lit.a), n, 1.0) + fire_on(w, n);
	VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz;
	NORMAL = (VIEW_MATRIX * vec4(n, 0.0)).xyz;
}

void fragment() {
	// (where the wall has been taken away, what was on it goes too)
	if (cut_off(here, false)) discard;
	const float FINE = 64.0;
	vec2 cell = floor(spot * FINE);
	vec2 q = ((cell + 0.5) / FINE - mid.xy) / mid.z;
	float px = 1.0 / FINE / mid.z; // one square, as a share of half the size
	float age = own.x, s = own.y, r = length(q), grain = hash12(cell + floor(s) * 7.0), rough = lump(cell * 0.21 + s);
	int what = int(own.z + 0.5);
	vec3 c = dye, hot = vec3(0.0);
	float a = -1.0;
	if (what <= 2) {
		// a hole, and round it what has broken off (0 stone, 1 wood, 2 iron)
		float hole = what == 2 ? 0.26 : 0.30, e = r + (rough - 0.5) * (what == 2 ? 0.08 : 0.30);
		if (e < hole) { c = vec3(0.012); a = 1.0; }
		else if (what == 1) {
			// along the grain
			float along = abs(q.x), off = abs(q.y + (hash12(vec2(floor(q.x * 4.0), s)) - 0.5) * 0.12);
			if (off < (0.34 - 0.30 * along) && grain > 0.25) { c = dye * (grain > 0.6 ? 1.75 : 1.3) + 0.01; a = 0.95; }
			else if (off < px && along < 0.95) { c = dye * 0.35; a = 0.9; }
		} else if (what == 2) {
			if (e < hole + 0.17) { c = vec3(0.62, 0.64, 0.68) * (0.7 + 0.5 * grain); a = 1.0; }
			else if (e < 0.72 && grain > 0.5) { c = dye * 0.45; a = 0.7; }
		} else if (e < 0.62 && grain > (e - hole) * 1.6) { c = dye * mix(1.55, 1.15, step(0.5, grain)) + 0.02; a = 0.95; }
		else if (cracks(q, 5.0, s, px) < 0.7) { c = dye * 0.42; a = 0.85; }
		if (e < hole + 0.12) hot = vec3(1.0, 0.36, 0.06) * 3.0 * exp(-age * 7.0) * step(0.4, grain);
	} else if (what == 3) {
		// glass: a hole, and cracks that run into one another
		if (r < 0.13) { c = vec3(0.015, 0.02, 0.025); a = 0.9; }
		else if (cracks(q, 9.0, s, px) < 0.8 || abs(r - 0.30 - 0.10 * rough) < px * 0.5 && grain > 0.3 || abs(r - 0.62 - 0.1 * rough) < px * 0.5 && grain > 0.55) { c = vec3(0.75, 0.88, 0.95); a = 0.85; }
	} else if (what == 4) {
		float e = r + (rough - 0.5) * 0.5;
		if (e < 0.30) { c = dye * 0.30; a = 0.92; } else if (e < 0.72 && grain > e * 0.9) { c = dye * (grain > 0.8 ? 1.35 : 0.55); a = 0.85; }
	} else if (what == 5) {
		// burnt: black in the middle, brown and gone toward the edge, and for a while the edge glows
		float e = r + (rough - 0.5) * 0.55 + (lump(cell * 0.55 + s * 3.0) - 0.5) * 0.22;
		if (e < 0.92 && grain > smoothstep(0.55, 0.95, e) * 0.9) {
			c = mix(vec3(0.010, 0.009, 0.010), dye * 0.24, smoothstep(0.35, 0.85, e)) * (0.7 + 0.6 * grain);
			a = mix(0.96, 0.62, smoothstep(0.35, 0.9, e));
			float rim = smoothstep(0.40, 0.72, e) * (1.0 - smoothstep(0.80, 0.92, e));
			hot = mix(vec3(1.0, 0.14, 0.01), vec3(1.0, 0.55, 0.12), exp(-age * 1.8)) * 3.4 * rim * step(0.52, grain) * exp(-age * (0.7 + grain * 0.9));
		}
	} else if (what == 6) {
		// it grows out along needles, and goes the way it came
		float grown = smoothstep(0.0, 0.7, age + 0.12) * (1.0 - 0.8 * smoothstep(own.w * 0.55, own.w, age));
		float needle = abs(sin((atan(q.y, q.x) + s) * 3.0)) * 0.55 + abs(sin((atan(q.y, q.x) + s) * 9.0)) * 0.16;
		float e = r / max(grown, 0.01) + 0.55 * needle * r + (grain - 0.5) * 0.24;
		if (e < 0.86) { c = e < 0.40 ? vec3(0.90, 0.96, 1.0) : (grain > 0.5 ? vec3(0.62, 0.80, 0.95) : vec3(0.76, 0.90, 1.0)); a = e < 0.55 ? 0.92 : 0.70; hot = c * 0.05; }
	} else if (what == 7) {
		// first it fizzes, then there is a hollow
		float fresh = 1.0 - smoothstep(3.0, 9.0, age), e = r / smoothstep(-0.25, 0.5, age) + (rough - 0.5) * 0.6;
		if (e < 0.78) {
			float bubble = hash12(cell + floor(age * 9.0 + grain * 5.0));
			vec3 sour = bubble > 0.72 ? vec3(0.62, 0.86, 0.16) : vec3(0.24, 0.40, 0.03);
			vec3 eaten = dye * (e < 0.45 ? 0.16 : 0.38) + vec3(0.01, 0.016, 0.0);
			c = mix(eaten, sour, fresh);
			hot = sour * fresh * (bubble > 0.72 ? 0.55 : 0.12);
			a = 0.94;
		} else if (e < 0.92 && grain > 0.5) { c = dye * 0.5; a = 0.6; }
	} else if (what == 8 || what == 12) {
		// drawn across it in one go
		float t = s * 2.7;
		vec2 d = vec2(cos(t), sin(t));
		float along = dot(q, d), off = abs(dot(q, vec2(-d.y, d.x)) + (what == 12 ? along * along * 0.4 - 0.15 : 0.0));
		float w = px * (1.0 - abs(along)) * (what == 12 ? 1.0 : 1.5);
		if (off < w && abs(along) < 0.96) { c = what == 12 ? dye * 0.5 : dye * 1.9 + 0.05; a = 0.95; }
		else if (off < w + px && abs(along) < 0.8) { c = dye * 0.38; a = 0.8; }
	} else if (what == 9) {
		// two black points side by side, and out of them something like a fern
		vec2 p = vec2(abs(q.x) - 0.17, q.y);
		if (length(p) < 0.085) { c = vec3(0.01); a = 1.0; hot = vec3(1.0, 0.45, 0.12) * 4.0 * exp(-age * 2.2); }
		else {
			float w = min(rays(p * 1.25, 7.0, s, 0.9), rays(p * 1.9 + 0.03, 11.0, s + 4.0, 1.3));
			if (w < px * 0.75 && r < 0.95) { c = dye * 0.30 + vec3(0.03, 0.012, 0.0); a = 0.85 * (1.0 - 0.5 * r); hot = vec3(0.35, 0.62, 1.0) * 5.0 * exp(-age * 6.0 - r * 1.5); }
		}
	} else if (what == 10) {
		float e = r + (grain - 0.5) * 0.10;
		if (e < 0.34) { c = vec3(0.008); a = 1.0; hot = vec3(1.0, 0.30, 0.05) * 2.4 * exp(-age * 1.4); }
		else if (e < 0.52) { c = vec3(0.03, 0.022, 0.02); a = 1.0; hot = mix(vec3(1.0, 0.16, 0.02), vec3(1.0, 0.72, 0.3), exp(-age * 2.0)) * 5.0 * exp(-age * 0.75) * step(0.3, grain); }
		else if (e < 0.95 && grain > e * 0.85) { c = dye * 0.22; a = 0.8 * (1.1 - e); }
	} else if (what == 11) {
		float near = cracks(q, 7.0, s, px);
		if (near < 0.75) { c = dye * 0.22; a = 0.95; }
		else if (near < 1.75 && r < 0.75 && grain > 0.45) { c = dye * 1.45 + 0.015; a = 0.85; }
		else if (r < 0.20 + 0.10 * rough) { c = dye * (grain > 0.5 ? 0.45 : 0.62); a = 0.92; }
	} else if (what == 13) {
		// pressed in, one ring round another, and what stood up between them has come off here and there
		float e = max(max(abs(q.x), abs(q.y)), (abs(q.x) + abs(q.y)) * 0.7072), near = fract(e * 2.6 + 0.2);
		if (e < 0.97 && lump(cell * 0.17 + s * 5.0) + grain * 0.4 > 0.30 + 0.34 * e) {
			if (near < px * 2.6) { c = dye * 0.26; a = 0.94; }
			else if (near < px * 5.2) { c = dye * 1.5 + 0.02; a = 0.85; }
			else if (e < 0.30 && grain > 0.3) { c = dye * 0.55; a = 0.85; }
			else if (cracks(q, 5.0, s, px) < 0.7) { c = dye * 0.36; a = 0.88; }
		}
	} else {
		float e = r + (rough - 0.5) * 0.62;
		if (e < 0.75) { c = what == 14 ? mix(vec3(0.22, 0.07, 0.24), vec3(0.20, 0.26, 0.05), step(0.55, grain)) : dye * 0.5; a = 0.75 * (1.0 - smoothstep(0.3, 0.8, e) * 0.5); }
	}
	// and in the end a square at a time
	if (a < 0.0 || hash12(cell + s + 3.0) < smoothstep(own.w * 0.8, own.w, age)) discard;
	ALBEDO = c;
	EMISSION = c * amb + hot;
	ALPHA = a;
}

void light() {
	// (nothing throws a shadow on it: it goes by how much of the sky there is over it)
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * max(dot(NORMAL, LIGHT), 0.0) * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? smoothstep(0.80, 0.93, lit.a) : 1.0);
}
