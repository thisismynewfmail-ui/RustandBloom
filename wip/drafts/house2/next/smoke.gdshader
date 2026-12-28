// Puffs from a stack: square, tumbling, thinning as they rise and lean with the wind.
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, depth_draw_never;

uniform vec3 wind = vec3(1.0, 0.0, 0.3);
uniform float clock = 0.0;
global uniform vec3 sky_ambient;
global uniform vec4 sun_state;
global uniform vec3 sun_colour;

varying float a;
varying vec3 tone;

void vertex() {
	// custom: phase, seed, strength, soot. (Where the strength is over one and a half it is the chimney of a works: a brown column that goes up as high again as the chimney, and lies down over the town)
	float great = step(1.5, INSTANCE_CUSTOM.z), fire = INSTANCE_CUSTOM.z - great;
	float t = fract(INSTANCE_CUSTOM.x + clock * (0.10 + 0.05 * INSTANCE_CUSTOM.y) * mix(1.0, 0.30, great));
	float s = INSTANCE_CUSTOM.y * 40.0;
	float size = mix(0.22, 1.35, pow(t, 0.7)) * (0.8 + 0.4 * fract(s * 3.7)) * (0.6 + 0.6 * fire) * mix(1.0, 5.2, great);
	float turn = s + t * (2.0 + fract(s) * 2.0);
	mat2 r = mat2(vec2(cos(turn), sin(turn)), vec2(-sin(turn), cos(turn)));
	vec3 v = VERTEX * size;
	v.xz = r * v.xz;
	v.xy = mat2(vec2(cos(turn * 0.6), sin(turn * 0.6)), vec2(-sin(turn * 0.6), cos(turn * 0.6))) * v.xy;
	float up = t * (5.5 + 2.0 * fract(s * 1.3)) * mix(1.0, 3.6, great);
	v += vec3(0.0, up, 0.0) + wind * up * up * mix(0.035, 0.016, great) + vec3(sin(s + t * 5.0), 0.0, cos(s * 1.7 + t * 4.0)) * mix(0.22, 1.5, great) * t;
	VERTEX = v;
	a = fire * smoothstep(0.0, mix(0.10, 0.04, great), t) * pow(1.0 - t, mix(1.4, 0.9, great)) * mix(0.62, 0.80, great);
	// the side the sun is on
	vec3 n = NORMAL;
	n.xz = r * n.xz;
	float facing = 0.35 + 0.65 * max(dot(normalize(n), sun_state.xyz), 0.0);
	vec3 light = sky_ambient * (1.20 + 0.20 * NORMAL.y) + sun_colour * sun_state.w * 0.42 * facing * smoothstep(-0.02, 0.15, sun_state.y);
	// near the pot it still has some of the fire in it
	light += vec3(0.30, 0.12, 0.03) * smoothstep(0.10, 0.0, t) * fire * mix(1.0, 3.0, great);
	tone = mix(mix(vec3(0.80, 0.79, 0.78), vec3(0.16, 0.145, 0.145), INSTANCE_CUSTOM.w), vec3(0.150, 0.098, 0.060), great) * (light + 0.02);
}

void fragment() {
	ALBEDO = tone;
	ALPHA = a;
}
