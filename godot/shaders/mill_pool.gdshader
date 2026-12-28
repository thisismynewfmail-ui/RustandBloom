// What has run out and lies on the floor: oil, coolant, water. It spreads as long as there is any, in squares; it has the glow of the hall in it, the more the
// flatter one looks; and in the end it dries. (`mill_air.gdshaderinc`; here [2].x says what it is, 0 oil 1 coolant 2 water, and [2].y how long it grows)
shader_type spatial;
render_mode skip_vertex_transform, cull_disabled, ambient_light_disabled, shadows_disabled, depth_draw_never;
#include "res://shaders/mill_air.gdshaderinc"

varying flat vec4 own; // how wide, which, what, how long it has left
varying vec3 at;
varying flat vec3 mid;
varying vec3 lit;

void vertex() {
	Born b = born(MODEL_MATRIX, INSTANCE_CUSTOM);
	float a = b.age;
	float grown = sqrt(clamp(a / max(b.drag, 0.1), 0.0, 1.0)), dries = clamp((b.life - a) / 14.0, 0.0, 1.0);
	float wide = mix(b.size.x, b.size.y, grown) * (0.35 + 0.65 * dries);
	own = vec4(wide, b.seed, b.fall, dries);
	mid = b.at;
	at = b.at + vec3(VERTEX.x, 0.0, VERTEX.y) * b.size.y * 2.8 + vec3(0.0, 0.006 + 0.006 * b.seed, 0.0);
	vec4 cell = cell_of(INSTANCE_CUSTOM.z);
	lit = light_on(vec4(kindle(cell.rgb, at), cell.a), vec3(0.0, 1.0, 0.0), 1.0) + fire_on(at, vec3(0.0, 1.0, 0.0));
	VERTEX = (VIEW_MATRIX * vec4(at, 1.0)).xyz;
	NORMAL = (VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz;
	POSITION = a < 0.0 || a >= b.life || cut_off(b.at, false) ? vec4(2.0, 2.0, 2.0, 1.0) : PROJECTION_MATRIX * vec4(VERTEX, 1.0);
}

void fragment() {
	vec2 q = (floor((at.xz - mid.xz) * 32.0) + 0.5) / 32.0;
	float s = own.y * 90.0;
	float r = length(q) + (soft_noise(q * 7.0 + s) - 0.5) * 0.55 * own.x + (soft_noise(q * 19.0 + s * 3.0) - 0.5) * 0.25 * own.x;
	if (r > own.x) discard;
	float deep = smoothstep(own.x, own.x * 0.55, r);
	vec3 c = own.z < 0.5 ? vec3(0.016, 0.013, 0.014) : (own.z < 1.5 ? vec3(0.10, 0.17, 0.15) : vec3(0.030, 0.033, 0.036));
	vec3 look = normalize(at - CAMERA_POSITION_WORLD);
	vec3 n = normalize(vec3(soft_noise(at.xz * 5.0) - 0.5, 9.0, soft_noise(at.xz * 5.0 + 9.0) - 0.5));
	// the hall in it: what glows over there, and the fires themselves
	float f = 0.05 + 0.80 * pow(clamp(1.0 + look.y, 0.0, 1.0), 4.0);
	vec3 back = reflect(look, n);
	vec3 over = vec3(0.0);
	if (by_the_fire(at)) {
		vec3 h = hearth_a.xyz - at;
		float t0 = dot(h, back), near = sqrt(max(dot(h, h) - t0 * t0, 0.0) + 0.5 + 0.5 * hearth_power.x);
		over = vec3(0.020, 0.0066, 0.0007) + fire_hue(0.0) * hearth_a.w * hearth_power.x * 10.0 * hearth_hi.w * max(atan((24.0 - t0) / near) - atan(-t0 / near), 0.0) / near;
	}
	ALBEDO = c;
	ROUGHNESS = 1.0;
	EMISSION = c * lit + (over + glint(at, n, look, 1.0, hash12(floor(at.xz * 32.0))) * 0.5) * f * (0.5 + 0.5 * deep);
	ALPHA = (own.z < 0.5 ? 0.97 : 0.55 + 0.25 * deep) * own.w;
}

void light() {
	// (it has no colour of its own to speak of, but every lamp stands in it)
	vec3 h = normalize(LIGHT + VIEW);
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * max(dot(NORMAL, LIGHT), 0.0) * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? 0.0 : 1.0);
	SPECULAR_LIGHT += LIGHT_COLOR * floor(pow(max(dot(NORMAL, h), 0.0), 60.0) * 3.0 + 0.5) / 3.0 * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? 0.0 : 0.35);
}
