// Puffs from a stack: square, tumbling, thinning as they rise and lean with the wind.
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, depth_draw_never;

uniform vec3 wind = vec3(1.0, 0.0, 0.3);
uniform float clock = 0.0;
global uniform vec3 sky_ambient;

varying float a;
varying vec3 tone;

void vertex() {
	// custom: phase, seed, strength, soot
	float t = fract(INSTANCE_CUSTOM.x + clock * (0.10 + 0.05 * INSTANCE_CUSTOM.y));
	float s = INSTANCE_CUSTOM.y * 40.0;
	float size = mix(0.22, 1.35, pow(t, 0.7)) * (0.8 + 0.4 * fract(s * 3.7)) * (0.6 + 0.6 * INSTANCE_CUSTOM.z);
	float turn = s + t * (2.0 + fract(s) * 2.0);
	mat2 r = mat2(vec2(cos(turn), sin(turn)), vec2(-sin(turn), cos(turn)));
	vec3 v = VERTEX * size;
	v.xz = r * v.xz;
	v.xy = mat2(vec2(cos(turn * 0.6), sin(turn * 0.6)), vec2(-sin(turn * 0.6), cos(turn * 0.6))) * v.xy;
	float up = t * (5.5 + 2.0 * fract(s * 1.3));
	v += vec3(0.0, up, 0.0) + wind * up * up * 0.035 + vec3(sin(s + t * 5.0), 0.0, cos(s * 1.7 + t * 4.0)) * 0.22 * t;
	VERTEX = v;
	a = INSTANCE_CUSTOM.z * smoothstep(0.0, 0.10, t) * pow(1.0 - t, 1.4) * 0.62;
	float shade = 0.80 + 0.20 * NORMAL.y;
	tone = mix(vec3(0.86, 0.85, 0.84), vec3(0.20, 0.18, 0.18), INSTANCE_CUSTOM.w) * shade;
}

void fragment() {
	ALBEDO = tone * (sky_ambient * 1.55 + 0.06);
	ALPHA = a;
}
