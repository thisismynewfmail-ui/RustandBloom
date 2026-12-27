// The horizon: coarse blocks standing in for land that is not loaded.
shader_type spatial;
render_mode cull_disabled, specular_disabled, ambient_light_disabled, shadows_disabled;
#include "res://shaders/light.gdshaderinc"

uniform sampler2D climate : filter_linear, repeat_disable;
uniform sampler2D ground_state : filter_linear, repeat_disable; // snow, wet, cloud, rain
// r: loaded columns (wraps every 128), g: fine far tiles, b: middle far tiles
uniform sampler2D loaded : filter_nearest, repeat_enable;
uniform int level = 0;
uniform float map_size = 32768.0;
uniform float night = 0.0;
uniform float hour = 12.0;

varying vec3 wpos;
varying flat int kind;
varying vec3 wn;
varying float cloud;

vec3 foliage(vec4 c, bool grass, float season) {
	float t = c.r, r = grass ? c.g : max(c.g, 0.36);
	vec3 lush = mix(vec3(0.18, 0.36, 0.19), vec3(0.215, 0.40, 0.10), smoothstep(0.12, 0.62, t));
	vec3 dry = mix(vec3(0.29, 0.43, 0.13), vec3(0.62, 0.48, 0.15), smoothstep(0.38, 0.78, t));
	vec3 g = mix(dry, lush, smoothstep(0.18, 0.50, r));
	float spring = max(0.0, 1.0 - min(abs(season), abs(season - 4.0)));
	float autumn = max(0.0, 1.0 - abs(season - 2.0));
	float winter = max(0.0, 1.0 - abs(season - 3.0));
	float mild = 1.0 - smoothstep(0.62, 0.86, t);
	g = mix(g, g * vec3(0.98, 1.12, 0.86), spring * mild);
	g = mix(g, grass ? vec3(0.56, 0.47, 0.16) : vec3(0.76, 0.33, 0.07), autumn * mild * (grass ? 0.55 : 0.78));
	g = mix(g, grass ? vec3(0.44, 0.42, 0.26) : vec3(0.42, 0.34, 0.21), winter * mild * 0.62);
	return mix(g, vec3(0.42, 0.13, 0.12), c.a);
}

void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wn = NORMAL;
	kind = int(COLOR.a * 255.0 / 16.0 + 0.5);
}

void fragment() {
	ivec2 col = ivec2(mod(floor(wpos.xz / 32.0), 128.0));
	vec4 m = texelFetch(loaded, col, 0);
	vec3 cam = CAMERA_POSITION_WORLD;
	if (m.r > 0.5 && length(wpos.xz - cam.xz) < 900.0) discard;
	if (level > 0) {
		vec4 f = texelFetch(loaded, ivec2(clamp(floor(wpos.xz / 256.0), 0.0, 127.0)), 0);
		if (f.g > 0.5) discard;
		if (level > 1 && f.b > 0.5) discard;
	}
	vec3 c = pow(COLOR.rgb, vec3(2.2));
	vec3 n = normalize(wn);
	float glow = 0.0;
	if (kind == 1 || kind == 2) {
		vec4 k = texture(climate, wpos.xz / map_size);
		c *= foliage(k, kind == 1, weather.z) * (kind == 1 ? 0.95 : 1.12);
	}
	float away = length(wpos - cam);
	// where one is on this face, in metres
	vec2 q = abs(n.y) > 0.5 ? wpos.xz : vec2(abs(n.x) > 0.5 ? wpos.z : wpos.x, wpos.y);
	if (kind == 2) {
		// a crown is leaves and holes between them, as far as one can tell them apart
		float leaf = hash12(floor(q) + 0.5) * 0.6 + hash12(floor(q / 3.0) + 9.0) * 0.4;
		c *= mix(0.72 + 0.52 * leaf, 1.0, smoothstep(180.0, 560.0, away));
	}
	vec4 g = texture(ground_state, wpos.xz / map_size);
	cloud = under_clouds(wpos, g.b);
	if (kind == 4 && abs(n.y) < 0.5) {
		// windows: a grid on the wall, some of them lit after dark
		float u = abs(n.x) > abs(n.z) ? wpos.z : wpos.x;
		vec2 q = vec2(u / 3.0, wpos.y / 4.0);
		vec2 pane = floor(q), f = fract(q);
		if (f.x > 0.30 && f.x < 0.78 && f.y > 0.30 && f.y < 0.76) {
			float r = hash12(pane + floor(wpos.xz / 48.0) * 7.0 + n.xz * 31.0);
			float awake = hour > 6.0 && hour < 22.5 ? 0.62 : 0.16;
			float on = step(1.0 - awake, r) * night;
			c = mix(mix(c * 0.35, sky_zenith * 0.6 + 0.08, 0.5), mix(vec3(1.0, 0.72, 0.36), vec3(0.75, 0.88, 1.0), step(0.86, fract(r * 91.0))), on);
			glow = on;
		}
	} else if (kind == 6) {
		glow = 0.35 + 0.65 * night;
	}
	if (kind != 3 && g.r > 0.01) {
		// Snow comes on in patches of a few metres, on a crown twig by twig. Farther off than one could tell
		// a patch it is only paler, or whole hillsides would be salt and pepper.
		float lies = clamp(g.r * 1.45, 0.0, 1.0) * (n.y > 0.5 ? 1.0 : kind == 2 ? 0.34 : 0.10);
		float grain = hash12(floor(q / (kind == 2 ? 1.0 : 4.0))) * 0.55 + soft_noise(q / 23.0) * 0.45;
		float patchy = smoothstep(grain - 0.10, grain + 0.10, lies * 1.15);
		c = mix(c, vec3(0.80, 0.85, 0.92), mix(patchy, lies * 0.92, smoothstep(kind == 2 ? 160.0 : 260.0, kind == 2 ? 560.0 : 900.0, away)));
	}
	c *= 1.0 - 0.22 * g.g;
	vec4 open_sky = vec4(0.0, 0.0, 0.0, 1.0);
	ALBEDO = c;
	ROUGHNESS = 1.0;
	EMISSION = c * light_on(open_sky, n, n, n, 1.0, cloud) + c * glow * 1.5;
	if (kind == 3) {
		float f = pow(1.0 - max(dot(normalize(VIEW), NORMAL), 0.0), 3.0);
		EMISSION = mix(c * sky_ambient, mix(sky_horizon, sky_zenith, 0.3), 0.25 + f * 0.6);
		ALBEDO = c * 0.5;
	}
}

void light() {
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * max(dot(NORMAL, LIGHT), 0.0) * ATTENUATION * cloud;
}
