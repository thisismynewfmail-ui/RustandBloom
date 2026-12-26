// Blood where it fell: hard-edged texels that dry from bright to brown.
shader_type spatial;
render_mode cull_disabled, specular_disabled, ambient_light_disabled, shadows_disabled, depth_draw_never;

instance uniform float seed = 0.0;
instance uniform float age = 0.0;
instance uniform vec4 cell_light = vec4(0.0, 0.0, 0.0, 1.0);
global uniform vec3 sky_ambient;

float hash(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}
float lump(vec2 p) {
	vec2 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}

void fragment() {
	vec2 t = floor(UV * 24.0);
	vec2 q = (t + 0.5) / 24.0 - 0.5;
	float s = seed * 91.0;
	float r = length(q) + (lump(t * 0.22 + s) - 0.5) * 0.34;
	float spot = step(0.90, hash(t * 0.7 + s)) * step(length(q), 0.48);
	if (r > 0.27 && spot < 0.5) discard;
	float wet = 1.0 - clamp(age / 60.0, 0.0, 1.0);
	vec3 c = mix(vec3(0.16, 0.035, 0.025), vec3(0.50, 0.015, 0.02), wet) * (0.75 + 0.35 * hash(t + s));
	ALBEDO = c;
	EMISSION = c * (sky_ambient * cell_light.a + cell_light.rgb);
	ALPHA = 0.94 * (1.0 - smoothstep(300.0, 420.0, age));
}
