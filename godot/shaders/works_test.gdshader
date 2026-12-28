// A floor and a wall for whatever is looked at in the studio as it will be in the works (`studio_mill.gd`): plate, square by square, in the light of its fires.
shader_type spatial;
render_mode ambient_light_disabled, specular_disabled;
#include "res://shaders/light.gdshaderinc"

uniform vec3 col : source_color = vec3(0.16, 0.15, 0.15);
varying vec3 at;
varying vec3 wn;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wn = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

void fragment() {
	vec2 q = abs(wn.y) > 0.5 ? at.xz : (abs(wn.x) > 0.5 ? at.zy : at.xy);
	vec2 t = floor(q * 32.0), s = mod(t, 32.0);
	// sheets of a metre with a seam, rust that begins at the seams, and a tread on what one walks on
	float seam = min(min(s.x, 31.0 - s.x), min(s.y, 31.0 - s.y));
	float rust = soft_noise(t * 0.11) * 0.6 + soft_noise(t * 0.31 + 7.0) * 0.4 + (seam < 3.0 ? 0.08 : 0.0);
	vec3 c = col * (0.72 + 0.5 * hash12(floor(t / 2.0)) + 0.35 * (hash12(floor(t / 32.0)) - 0.5));
	if (abs(wn.y) > 0.5) c *= mod(t.x + t.y, 6.0) < 1.0 || mod(t.x - t.y, 6.0) < 1.0 ? 1.35 : 0.9;
	if (rust > 0.62) c = mix(vec3(0.050, 0.018, 0.008), vec3(0.16, 0.052, 0.014), step(0.70, rust)) * (0.7 + 0.6 * hash12(t));
	if (seam < 1.0) c *= 0.35;
	ALBEDO = c;
	ROUGHNESS = 1.0;
	EMISSION = c * (vec3(0.018, 0.013, 0.012) * (0.7 + 0.3 * wn.y) + fire_on(at, wn));
}

void light() {
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * max(dot(NORMAL, LIGHT), 0.0) * ATTENUATION;
}
