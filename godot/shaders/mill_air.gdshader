// Sparks, slag, drops, chips, a stream of iron, small lightning: boxes, each drawn out along its way. (`mill_air.gdshaderinc`)
shader_type spatial;
render_mode cull_back, skip_vertex_transform, ambient_light_disabled, specular_disabled, shadows_disabled;
#include "res://shaders/mill_air.gdshaderinc"

varying flat vec3 own_light; // what it shines by itself
varying flat vec3 paint;
varying vec3 lit;
varying vec3 side;

void vertex() {
	Born b = born(MODEL_MATRIX, INSTANCE_CUSTOM);
	int what = int(b.look.x + 0.5);
	float a = b.age, u = a / max(b.life, 1e-3);
	vec3 p, q, n = NORMAL;
	float r = mix(b.size.x, b.size.y, u), flat_ = 1.0, h = mix(b.heat.x, b.heat.y, u);
	bool gone_ = a < 0.0 || u >= 1.0;
	mat3 m = mat3(1.0);
	if (what == THREAD) {
		// from where it is to where the next one is: a row of them is one stream, and it grows thin as it falls faster
		float step_ = b.size.y;
		gone_ = gone_ || a > b.hit + step_;
		p = place(b, min(a, b.hit)).xyz;
		q = place(b, max(a - step_, 0.0)).xyz;
		r = b.size.x * sqrt(max(length(b.vel), 0.2) / max(length(speed(b, min(a, b.hit))), 0.1));
		h = mix(b.heat.x, b.heat.y, min(a / max(b.hit, 0.1) + fract(b.seed * 7.0) * 0.3, 1.0));
	} else if (what == ROD) {
		p = b.at;
		q = b.at + b.vel;
	} else {
		vec4 w = place(b, max(a, 0.0));
		p = w.xyz;
		q = b.heat.z > 0.0 && w.w < 0.5 ? place(b, max(a - b.heat.z, 0.0)).xyz : p;
		r *= min((1.0 - u) * 5.0, 1.0);
		if (w.w > 0.5) {
			flat_ = what == DROP ? 0.18 : 0.7;
			if (what == DROP) r *= 2.1;
		}
		if (what == CHIP) m = tumbled(b.seed * 40.0 + min(a, b.hit + 0.4) * 9.0 * (b.seed > 0.5 ? 1.0 : -1.0));
	}
	vec3 d = p - q;
	float far = length(d);
	if (far > 1e-4) m = across(d / far);
	// (never thinner than a third of a dot: what is far off is seen as long as there is any of it)
	float away = distance((p + q) * 0.5, CAMERA_POSITION_WORLD);
	float least = away * 0.33 / (VIEWPORT_SIZE.y * 0.5 * PROJECTION_MATRIX[1][1]);
	float thin = min(r / max(least, 1e-6), 1.0);
	r = max(r, least);
	vec3 w = (p + q) * 0.5 + m * (VERTEX * vec3(r * 2.0, r * 2.0 * flat_, far + r * 2.0));
	n = m * n;
	bool shines = b.heat.x > 0.0;
	own_light = shines ? (what == ROD ? vec3(2.0, 3.0, 5.2) * (1.0 - 0.5 * u) : glow_of(h)) * mix(0.45, 1.0, thin) : vec3(0.0);
	paint = shines ? vec3(0.0) : mix(kinds[b.kind * 4 + 2].rgb, kinds[b.kind * 4 + 3].rgb, u);
	// (one drop in three has the fire in it)
	if (what == DROP && fract(b.seed * 13.0) > 0.7) paint += 0.14;
	if (shines && h < 0.125) { paint = own_light; own_light = vec3(0.0); }
	if (!shines || h < 0.125) {
		vec4 cell = cell_of(INSTANCE_CUSTOM.z);
		lit = light_on(vec4(kindle(cell.rgb, w), cell.a), n, 1.0) + fire_on(w, n);
	}
	side = n;
	VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz;
	NORMAL = (VIEW_MATRIX * vec4(n, 0.0)).xyz;
	POSITION = gone_ || cut_off(p, false) ? vec4(2.0, 2.0, 2.0, 1.0) : PROJECTION_MATRIX * vec4(VERTEX, 1.0);
}

void fragment() {
	ALBEDO = paint;
	ROUGHNESS = 1.0;
	EMISSION = paint * lit + own_light;
}

void light() {
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * clamp((dot(NORMAL, LIGHT) + 0.15) / 1.15, 0.0, 1.0) * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? 0.0 : 1.0);
}
