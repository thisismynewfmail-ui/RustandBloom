// A lattice of boxes riding on the wind. How tall each box is comes from the weather
// over that spot, so a front is something you can watch arriving: fair-weather heaps, a closed
// ceiling, thunderheads that stand up out of it. Every box asks the ones between it and the sun
// how thick they are, and is lit accordingly.
shader_type spatial;
render_mode cull_back, unshaded, shadows_disabled, fog_disabled, world_vertex_coords;

uniform sampler2D ground_state : filter_linear, repeat_disable; // snow, wet, cloud, rain
uniform float map_size = 32768.0;
uniform int side = 96;
uniform float cell = 24.0;
uniform float hole = 0.0;     // half-width left empty for the finer lattice
uniform float deck = 272.0;
uniform vec2 drift = vec2(0.0);
uniform float evolve = 0.0;
uniform vec3 lit : source_color = vec3(1.0);              // the side the sun is on
uniform vec3 dim : source_color = vec3(0.70, 0.77, 0.88); // the side it is not
uniform vec3 belly : source_color = vec3(0.66, 0.72, 0.82); // what comes up from the land and the low sun
uniform vec3 haze : source_color = vec3(0.70, 0.84, 0.97);
uniform float murk = 0.0;     // how much of them fog and dust take, per metre
uniform vec3 sun_dir = vec3(0.0, 1.0, 0.0);
uniform vec3 rim : source_color = vec3(1.0, 0.9, 0.7);
uniform vec3 bolt = vec3(0.0); // where it struck, and how bright that still is

varying vec3 at;           // place within the box, metres up from its foot in y
varying flat vec4 own;     // light from above, light on the flanks, storm, random
varying flat vec3 far_off; // haze, thickness, foot of the box next to this side
varying vec3 wp;

float hash21(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}
float noise(vec2 p) {
	vec2 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash21(i), hash21(i + vec2(1, 0)), f.x), mix(hash21(i + vec2(0, 1)), hash21(i + vec2(1, 1)), f.x), f.y);
}
// Whole steps, but gone up and down in a few seconds rather than at a blow.
float steps(float x) {
	float f = floor(x);
	return f + smoothstep(0.80, 1.0, x - f);
}
// (the first two sums are repeated in light.gdshaderinc, for the shadows on the ground)
float field(vec2 q, float cover) {
	float d = noise(q + evolve * 0.10) * 0.52 + noise(q * 2.3 - evolve * 0.16 + 9.0) * 0.30 + noise(q * 5.1 + evolve * 0.22) * 0.18;
	return d - mix(0.74, 0.18, smoothstep(0.0, 0.95, cover));
}
float heap(vec2 id, float t, float cover, float storm) {
	if (t <= 0.0) return 0.0;
	vec2 q = id * cell / 210.0;
	// turrets: here and there a column of warm air pushes through the top
	float up = pow(noise(q * 3.7 + 21.0 - evolve * 0.3), 2.2);
	// steep at the rim, so that even a small cloud has some depth to it
	float body = 1.0 - pow(1.0 - clamp(t * 4.4, 0.0, 1.0), 2.0);
	float h = 6.0 + body * mix(17.0, 26.0, cover) * (0.50 + 1.60 * up);
	h += storm * clamp(t * 2.4 - 0.25, 0.0, 1.0) * (34.0 + 120.0 * up);
	return steps(h / 4.0) * 4.0;
}
// Its foot. Alike over wide patches, and lower where the cloud is thick or heavy with rain.
float foot(vec2 id, float t, float rain) {
	vec2 q = id * cell / 210.0;
	return deck - steps(rain * 8.0) * 4.0 - steps(noise(q * 0.9 + 40.0) * 2.6) * 4.0 - steps(clamp(t * 9.0, 0.0, 2.2)) * 4.0;
}

void vertex() {
	vec2 k = vec2(float(INSTANCE_ID % side), float(INSTANCE_ID / side)) - float(side) * 0.5;
	vec2 cam = CAMERA_POSITION_WORLD.xz;
	vec2 id = floor((cam - drift) / cell) + k;
	vec2 corner = id * cell + drift;
	vec2 mid = corner + cell * 0.5;
	vec2 off = abs(mid - cam);
	float edge = float(side) * cell * 0.5;
	float r = length(mid - cam);
	vec4 w = textureLod(ground_state, mid / map_size, 0.0);
	float cover = clamp(w.b, 0.0, 1.0);
	float storm = clamp(w.a * 1.4 - 0.1, 0.0, 1.0);
	float t = field(id * cell / 210.0, cover);
	float thick = heap(id, t, cover, storm);
	// at the rim of the lattice they thin out
	thick *= smoothstep(edge, edge * 0.86, r);
	if (thick < 2.0 || (hole > 0.0 && max(off.x, off.y) < hole)) {
		VERTEX = vec3(0.0);
		own = vec4(0.0);
		far_off = vec3(0.0);
	} else {
		float base = foot(id, t, w.a);
		vec3 v = VERTEX + 0.5; // unit box 0..1
		// it gathers out of nothing, and goes the same way: a box at the very edge is not a whole one
		float grown = clamp(t * 55.0, 0.0, 1.0);
		vec2 flat_ = mid + (v.xz - 0.5) * cell * grown;
		vec3 p = vec3(flat_.x, base + v.y * thick, flat_.y);
		at = vec3(v.x * cell, v.y * thick, v.z * cell);
		wp = p;
		VERTEX = p;
		// what stands between this box and the sun
		vec2 toward = sun_dir.xz / max(length(sun_dir.xz), 0.05);
		float climb = max(sun_dir.y, 0.12) / max(length(sun_dir.xz), 0.12) * cell;
		float veil = 0.0;
		for (int i = 1; i <= 3; i++) {
			vec2 n = id + round(toward * float(i) * 1.4);
			float h = heap(n, field(n * cell / 210.0, cover), cover, storm);
			veil += clamp((h - thick - climb * float(i) * 1.2) / 24.0 + 0.10 * step(1.0, h), 0.0, 0.45);
		}
		own = vec4(clamp(1.0 - veil * 0.55, 0.25, 1.0), clamp(1.0 - veil, 0.0, 1.0), storm, hash21(id));
		// and what stands beside it: below the neighbour's foot one looks at the underside of the whole
		float beside = -1e5;
		if (abs(NORMAL.y) < 0.5) {
			vec2 n = id + round(NORMAL.xz);
			float tn = field(n * cell / 210.0, cover);
			if (tn > 0.012) beside = foot(n, tn, w.a);
		}
		far_off = vec3(smoothstep(500.0, 2100.0, r), thick, beside);
	}
}

void fragment() {
	vec3 n = normalize((INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz);
	float deep = clamp(far_off.y / 60.0, 0.0, 1.0);
	// painted in steps of four metres, like everything else here
	float up = floor(at.y / 4.0) * 4.0 / max(far_off.y, 1.0);
	float under = 1.0 - 0.42 * deep;
	// a low sun reaches in underneath and sets it alight
	float below = smoothstep(0.30, 0.02, sun_dir.y) * smoothstep(-0.16, -0.02, sun_dir.y) * (0.35 + 0.65 * own.y);
	vec3 c;
	if (n.y > 0.5) {
		c = mix(dim, lit, own.x);
	} else if (n.y < -0.5 || wp.y < far_off.z + 0.2) {
		// the belly: greyer under a thick one; and the steps in it, which are the same belly a little lower
		// (each step down a shade darker, or a closed ceiling would have no shape at all)
		c = mix(belly, dim, 0.35 + 0.35 * deep) * under * (1.08 - 0.032 * clamp((deck - wp.y) / 4.0, 0.0, 11.0));
		c = mix(c, belly * 1.12, below * (1.0 - 0.5 * deep));
		if (n.y > -0.5) c *= 1.045 + 0.05 * max(dot(n.xz, sun_dir.xz), 0.0);
	} else {
		float face = max(dot(n.xz, sun_dir.xz), 0.0);
		float bright = 0.16 + 0.44 * up + 0.62 * face * own.y;
		// the lip that catches the light
		bright += 0.24 * step(far_off.y - 4.0, at.y) * own.x;
		c = mix(mix(dim, belly * under, 0.45 * (1.0 - up)), lit, clamp(bright, 0.0, 1.10));
	}
	// brushwork: a texel four metres wide, hardly seen
	vec2 px = floor((abs(n.y) > 0.5 ? wp.xz - drift : vec2(abs(n.x) > 0.5 ? wp.z - drift.y : wp.x - drift.x, at.y)) / 4.0);
	c *= 0.985 + 0.03 * hash21(px) + 0.02 * (noise(px * 0.21) - 0.5);
	c *= mix(1.0, 0.44 + 0.26 * up, own.z);
	vec3 e = wp - CAMERA_POSITION_WORLD;
	float away = length(e);
	float into = max(dot(e / away, sun_dir), 0.0);
	// thin edges glow when the sun is behind them
	c += rim * (pow(into, 10.0) * 0.45 + pow(into, 80.0) * 0.8) * (1.0 - own.z) * (1.0 - 0.78 * deep);
	// lightning lights them from inside, there where it is
	float near = exp(-length(wp.xz - bolt.xy) / 420.0);
	c += bolt.z * vec3(0.72, 0.80, 1.0) * (0.10 + 1.5 * near) * (0.55 + 0.45 * own.w) * (0.35 + 0.65 * own.z);
	float gone = 1.0 - exp(-murk * min(away, 900.0));
	ALBEDO = mix(c, haze, max(far_off.x * 0.88, gone));
}
