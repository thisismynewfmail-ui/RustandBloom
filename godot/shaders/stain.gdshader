// Blood where it fell: hard-edged texels that dry from bright to brown. With a `tint` it is something else, out of somebody who has no
// blood: that does not dry, it only loses its shine.
shader_type spatial;
render_mode cull_disabled, specular_disabled, ambient_light_disabled, shadows_disabled, depth_draw_never;

instance uniform float seed = 0.0;
instance uniform float age = 0.0;
instance uniform vec4 tint : source_color = vec4(0.0);
instance uniform vec4 cell_light = vec4(0.0, 0.0, 0.0, 1.0);
#include "res://shaders/light.gdshaderinc"

varying vec3 wn;
varying vec3 at;

void vertex() {
	wn = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec2 t = floor(UV * 24.0);
	vec2 q = (t + 0.5) / 24.0 - 0.5;
	float s = seed * 91.0;
	float r = length(q) + (soft_noise(t * 0.22 + s) - 0.5) * 0.34;
	float spot = step(0.90, hash12(t * 0.7 + s)) * step(length(q), 0.48);
	if (r > 0.27 && spot < 0.5) discard;
	float wet = 1.0 - clamp(age / 60.0, 0.0, 1.0);
	// (dark where it is deep; bright only at the rim of it, and only for as long as it is wet)
	float pool = 1.0 - smoothstep(0.08, 0.27, r);
	vec3 c = mix(mix(vec3(0.115, 0.026, 0.018), vec3(0.062, 0.014, 0.011), pool), mix(vec3(0.300, 0.012, 0.014), vec3(0.135, 0.004, 0.006), pool), wet) * (0.82 + 0.30 * hash12(t + s));
	// and here and there the sky lies in it
	float shine = wet * (0.10 + 1.5 * step(0.90, hash12(floor(t * 0.5) + s * 3.0)) * pool);
	if (tint.a > 0.5) {
		shine = 1.0 - 0.65 * clamp(age / 240.0, 0.0, 1.0);
		// thin at the edge, so that the ground is seen through it; and where it is deep it is darker
		float deep = 1.0 - smoothstep(0.10, 0.27, r);
		c = tint.rgb * mix(0.62, 0.34, deep) * (0.88 + 0.16 * hash12(t + s));
		shine *= 0.6 + 1.6 * deep;
	}
	// rain takes it away
	float left = 1.0 - smoothstep(300.0, 420.0, age * (1.0 + 6.0 * weather.w * step(0.95, cell_light.a)));
	ALBEDO = c;
	EMISSION = c * light_by(cell_light, wn, vec3(0.0), at) + vec3(0.05, 0.05, 0.06) * shine * cell_light.a * sky_ambient;
	ALPHA = 0.94 * left;
}

void light() {
	// (nothing throws a shadow on it: it goes by how much of the sky there is over it)
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * max(dot(NORMAL, LIGHT), 0.0) * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? smoothstep(0.80, 0.93, cell_light.a) : 1.0);
}
