// A lattice of boxes riding on the wind. How tall each box is comes from the weather
// over that spot, so a front is something you can watch arriving.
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

varying vec3 col;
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

void vertex() {
	vec2 k = vec2(float(INSTANCE_ID % side), float(INSTANCE_ID / side)) - float(side) * 0.5;
	vec2 cam = CAMERA_POSITION_WORLD.xz;
	vec2 id = floor((cam - drift) / cell) + k;
	vec2 corner = id * cell + drift;
	vec2 mid = corner + cell * 0.5;
	vec2 off = abs(mid - cam);
	float edge = float(side) * cell * 0.5;
	float r = length(mid - cam);
	vec4 w = textureLod(ground_state, mid / 16384.0, 0.0);
	vec2 q = id * cell / 210.0;
	float d = noise(q + evolve * 0.10) * 0.52 + noise(q * 2.3 - evolve * 0.16 + 9.0) * 0.30 + noise(q * 5.1 + evolve * 0.22) * 0.18;
	float cover = clamp(w.b, 0.0, 1.0);
	float t = d - mix(0.74, 0.18, smoothstep(0.0, 0.95, cover));
	float thick = clamp(t * 3.2, 0.0, 1.0) * mix(16.0, 46.0, clamp(w.a * 1.6 + cover * 0.25, 0.0, 1.0));
	thick = floor(thick / 3.0) * 3.0;
	thick *= smoothstep(edge, edge * 0.86, r);
	if (thick < 0.5 || (hole > 0.0 && max(off.x, off.y) < hole)) {
		VERTEX = vec3(0.0);
		col = vec3(0.0);
	} else {
		float base = deck - w.a * 26.0 - floor(noise(q * 1.7 + 40.0) * 3.0) * 4.0;
		vec3 v = VERTEX + 0.5; // unit box 0..1
		vec3 p = vec3(corner.x + v.x * cell, base + v.y * thick, corner.y + v.z * cell);
		wp = p;
		VERTEX = p;
		float up = NORMAL.y > 0.5 ? 1.0 : NORMAL.y < -0.5 ? 0.0 : 0.38 + 0.30 * v.y + 0.18 * max(dot(NORMAL.xz, sun_dir.xz), 0.0);
		float storm = clamp(w.a * 1.3, 0.0, 1.0);
		// under a closed deck little light finds the flanks
		up *= NORMAL.y > 0.5 ? 1.0 : 1.0 - 0.75 * smoothstep(0.55, 0.95, cover);
		col = mix(dim, lit, up) * mix(1.0, 0.46, storm * (1.0 - 0.45 * up));
		vec3 e = normalize(p - CAMERA_POSITION_WORLD);
		col += rim * pow(max(dot(e, sun_dir), 0.0), 14.0) * 0.55 * (1.0 - storm);
		col += flash * 0.5 * (0.4 + 0.6 * hash21(id));
		float fogged = smoothstep(500.0, 2500.0, r);
		col = mix(col, haze, fogged * 0.86);
	}
}

void fragment() {
	ALBEDO = col;
}
