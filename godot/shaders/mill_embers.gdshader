// Embers all through a great hall: some hundreds of them, and nobody flies them. Where one of them is follows from its number and the clock: it has got away from one of the fires, goes up as the air goes up there,
// to and fro and round about, and is out when it has got so far. (Near a fire there are others besides, that somebody has sent out: `mill_air.gdshader`.)
shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, shadows_disabled, fog_disabled, depth_draw_never;
#include "res://shaders/light.gdshaderinc"
#include "res://shaders/lid.gdshaderinc"

varying flat vec3 glows;

float rnd(float n, float k) {
	return fract(sin(n * 12.9898 + k * 78.233) * 43758.5453);
}
// Where it is, so much of its time gone by (0 .. 1), `long` seconds in all.
vec3 way(float n, float u, float long_, vec3 from) {
	float t = u * long_, turn = rnd(n, 3.0) * 6.283;
	float up = 44.0 * u * (0.55 + 0.45 * rnd(n, 4.0));
	// (the farther up the wider: a column of warm air opens like a hand)
	float wide = 1.2 + 15.0 * pow(u, 0.7) * (0.35 + 0.65 * rnd(n, 5.0));
	vec2 round_ = vec2(cos(turn + t * 0.33 * (rnd(n, 6.0) - 0.35)), sin(turn + t * 0.33 * (rnd(n, 6.0) - 0.35))) * wide;
	round_ += vec2(sin(t * 1.7 + turn * 2.0), sin(t * 1.3 + turn * 3.0)) * 0.55 + vec2(sin(t * 4.1 + turn), cos(t * 3.7 + turn)) * 0.16;
	// (and all of it leans toward the street, for the wind for the fires comes from there and goes home over their heads)
	return from + vec3(round_.x, up + 0.4 * sin(t * 2.3 + turn), round_.y * 0.9 - 13.0 * u * u);
}
void vertex() {
	float n = float(INSTANCE_ID) + 1.0;
	float long_ = 9.0 + 12.0 * rnd(n, 1.0);
	float c = works_clock / long_ + rnd(n, 2.0), u = fract(c);
	n += floor(c) * 17.0;
	// which fire it is from: more of them from the first ones
	int f = int(pow(rnd(n, 7.0), 1.6) * 6.0);
	vec4 h = f == 0 ? hearth_a : (f == 1 ? hearth_d : (f == 2 ? hearth_b : (f == 3 ? hearth_c : (f == 4 ? hearth_e : hearth_f))));
	vec3 from = h.xyz + vec3(rnd(n, 8.0) - 0.5, rnd(n, 9.0) * 0.8, rnd(n, 10.0) - 0.5) * 2.6;
	float d = 0.022 / long_;
	vec3 p = way(n, u, long_, from), q = way(n, max(u - d, 0.0), long_, from);
	// (when something heavy falls the floor throws them all up at once: `hearth_slab.w`, that dies away)
	p.y += hearth_slab.w * (0.5 + 0.9 * rnd(n, 11.0)) * (1.0 - u);
	bool in_ = p.y < works_shaft.z - 0.5 && all(greaterThan(p.xz, hearth_shaft.xy - 5.0)) && all(lessThan(p.xz, hearth_shaft.zw + 5.0));
	float away = distance(p, CAMERA_POSITION_WORLD);
	float least = away * 0.42 / (VIEWPORT_SIZE.y * 0.5 * PROJECTION_MATRIX[1][1]);
	float r = mix(0.013, 0.006, u) * (0.7 + 0.8 * rnd(n, 12.0));
	float thin = min(r / max(least, 1e-6), 1.0);
	r = max(r, least);
	vec3 e = normalize(CAMERA_POSITION_WORLD - p), l = p - q;
	vec3 side = normalize(cross(l + vec3(0.0, 1e-4, 0.0), e)), along = normalize(l + vec3(0.0, 1e-4, 0.0));
	vec3 w = p + side * VERTEX.x * 2.0 * r + along * VERTEX.y * (2.0 * r + length(l));
	// (it flickers as it turns over, and gets redder the longer it has been under way)
	float hot_ = mix(0.92, 0.26, pow(u, 0.8)) - 0.12 * step(0.72, rnd(n + floor(works_clock * 9.0), 13.0));
	glows = glow_of(clamp(hot_, 0.13, 1.0)) * mix(0.35, 1.0, thin) * h.w;
	// (and the smoke before it takes some of it away)
	glows *= exp(-hearth_hi.w * max(away - 3.0, 0.0));
	VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz;
	POSITION = !in_ || h.w <= 0.0 || away < 0.4 || cut_off(p, false) ? vec4(2.0, 2.0, 2.0, 1.0) : PROJECTION_MATRIX * vec4(VERTEX, 1.0);
}

void fragment() {
	ALBEDO = glows;
}
