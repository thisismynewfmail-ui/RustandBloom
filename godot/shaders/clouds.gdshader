// A lattice of boxes riding on the wind. How tall each box is comes from the weather
// over that spot, so a front is something you can watch arriving: fair-weather heaps, a closed
// ceiling, thunderheads that stand up out of it. Every box asks the ones between it and the sun
// how thick they are, and is lit accordingly.
shader_type spatial;
render_mode cull_back, unshaded, shadows_disabled, fog_disabled, world_vertex_coords;

uniform sampler2D ground_state : filter_linear, repeat_disable; // snow, wet, cloud, rain
uniform int side = 96;
uniform float cell = 24.0;
uniform float hole = 0.0;     // half-width left empty for the finer lattice
uniform float deck = 272.0;
uniform vec2 drift = vec2(0.0);
uniform float evolve = 0.0;
uniform vec3 lit : source_color = vec3(1.0);
uniform vec3 dim : source_color = vec3(0.70, 0.77, 0.88);
uniform vec3 haze : source_color = vec3(0.70, 0.84, 0.97);
uniform vec3 sun_dir = vec3(0.0, 1.0, 0.0);
uniform vec3 rim : source_color = vec3(1.0, 0.9, 0.7);
uniform float flash = 0.0;

varying vec3 at;           // place within the box, metres up from its foot in y
varying flat vec4 own;     // light from above, light on the flanks, storm, random
varying flat vec2 far_off; // haze, thickness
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
// (the first two sums are repeated in voxel.gdshaderinc, for the shadows on the ground)
float field(vec2 q, float cover) {
	float d = noise(q + evolve * 0.10) * 0.52 + noise(q * 2.3 - evolve * 0.16 + 9.0) * 0.30 + noise(q * 5.1 + evolve * 0.22) * 0.18;
	return d - mix(0.74, 0.18, smoothstep(0.0, 0.95, cover));
}
float heap(vec2 id, float t, float cover, float storm) {
	if (t <= 0.0) return 0.0;
	vec2 q = id * cell / 210.0;
	// turrets: here and there a column of warm air pushes through the top
	float up = pow(noise(q * 3.7 + 21.0 - evolve * 0.3), 2.2);
	float h = clamp(t * 3.4, 0.0, 1.0) * mix(13.0, 30.0, cover) * (0.55 + 1.25 * up);
	h += storm * clamp(t * 2.4 - 0.25, 0.0, 1.0) * (34.0 + 120.0 * up);
	return floor(h / 4.0 + 0.5) * 4.0;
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
	vec4 w = textureLod(ground_state, mid / 32768.0, 0.0);
	vec2 q = id * cell / 210.0;
	float cover = clamp(w.b, 0.0, 1.0);
	float storm = clamp(w.a * 1.4 - 0.1, 0.0, 1.0);
	float t = field(q, cover);
	float thick = heap(id, t, cover, storm);
	// at the rim of the lattice they thin out
	thick *= smoothstep(edge, edge * 0.86, r);
	if (thick < 2.0 || (hole > 0.0 && max(off.x, off.y) < hole)) {
		VERTEX = vec3(0.0);
		own = vec4(0.0);
		far_off = vec2(0.0);
	} else {
		float base = deck - w.a * 30.0 - floor(noise(q * 1.7 + 40.0) * 3.0) * 4.0 - min(t * 18.0, 6.0);
		vec3 v = VERTEX + 0.5; // unit box 0..1
		vec3 p = vec3(corner.x + v.x * cell, base + v.y * thick, corner.y + v.z * cell);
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
		far_off = vec2(smoothstep(600.0, 2600.0, r), thick);
	}
}

void fragment() {
	vec3 n = normalize((INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz);
	float cover_shade = clamp(far_off.y / 60.0, 0.0, 1.0);
	// painted in steps of four metres, like everything else here
	float up = floor(at.y / 4.0) * 4.0 / max(far_off.y, 1.0);
	float bright;
	if (n.y > 0.5) {
		bright = own.x;
	} else if (n.y < -0.5) {
		// the belly: grey, greyer under a thick one; a low sun reaches in underneath and sets it alight
		bright = 0.34 - 0.30 * cover_shade + 0.75 * smoothstep(0.22, 0.0, sun_dir.y) * (1.0 - 0.6 * cover_shade) * own.y;
	} else {
		float face = max(dot(n.xz, sun_dir.xz), 0.0);
		bright = (0.34 + 0.36 * up + 0.55 * face * own.y) * mix(1.0, 0.8, cover_shade * (1.0 - up));
		// the lip that catches the light
		bright += 0.22 * step(far_off.y - 4.0, at.y) * own.x;
	}
	bright += (own.w - 0.5) * 0.045;
	vec3 c = mix(dim, lit, clamp(bright, 0.0, 1.15));
	// from below one sees into their shade, the deeper the thicker they stand
	if (n.y < -0.5) c *= mix(0.94, 0.70, cover_shade) * (0.96 + 0.08 * own.w);
	c *= mix(1.0, 0.40 + 0.35 * clamp(bright, 0.0, 1.0), own.z);
	vec3 e = normalize(wp - CAMERA_POSITION_WORLD);
	float into = max(dot(e, sun_dir), 0.0);
	// thin edges glow when the sun is behind them
	c += rim * (pow(into, 10.0) * 0.55 + pow(into, 80.0) * 0.9) * (1.0 - own.z) * (1.0 - 0.75 * cover_shade);
	c += flash * vec3(0.7, 0.8, 1.0) * (0.25 + 0.75 * own.w) * (0.3 + 0.7 * own.z);
	ALBEDO = mix(c, haze, far_off.x * 0.88);
}
