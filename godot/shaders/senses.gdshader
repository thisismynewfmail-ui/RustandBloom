// The world as an unwell person sees it.
shader_type canvas_item;

uniform sampler2D screen : hint_screen_texture, repeat_disable, filter_linear_mipmap;
uniform float pale = 0.0;    // blood gone from the head
uniform float pain = 0.0;
uniform float drunk = 0.0;
uniform float faint = 0.0;   // 1 out cold
uniform float shock = 0.0;
uniform float cold = 0.0;
uniform float sleepy = 0.0;
uniform float fear = 0.0;
uniform float left_eye = 1.0;
uniform float right_eye = 1.0;

float hash(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

void fragment() {
	vec2 uv = SCREEN_UV;
	vec2 c = uv - 0.5;
	float r = length(c * vec2(1.0, 0.85));
	// the floor will not keep still
	if (drunk > 0.02) {
		uv += vec2(sin(TIME * 1.3 + uv.y * 6.0), cos(TIME * 1.1 + uv.x * 5.0)) * 0.006 * drunk;
	}
	if (shock > 0.02) {
		uv.x += (hash(vec2(floor(uv.y * 90.0), floor(TIME * 40.0))) - 0.5) * 0.03 * shock;
	}
	float blur = max(max(drunk * 2.2 * smoothstep(0.1, 0.6, r), pale * 1.8), faint * 4.0);
	vec3 col = textureLod(screen, uv, blur).rgb;
	if (drunk > 0.25) {
		vec2 two = vec2(sin(TIME * 0.7), cos(TIME * 0.9)) * 0.012 * drunk;
		col = mix(col, textureLod(screen, uv + two, blur).rgb, 0.45 * drunk);
	}
	float g = dot(col, vec3(0.30, 0.59, 0.11));
	col = mix(col, vec3(g), clamp(pale * 0.75 + faint * 0.6, 0.0, 1.0));
	// pain closes in and beats
	float beat = 0.6 + 0.4 * pow(abs(sin(TIME * 3.4)), 3.0);
	col = mix(col, vec3(0.45, 0.02, 0.04), clamp(smoothstep(0.32, 0.78, r) * pain * beat, 0.0, 0.85));
	col *= 1.0 - smoothstep(0.30, 0.75, r) * clamp(fear * 0.5 + pale * 0.7, 0.0, 0.9);
	// frost grows from the corners
	if (cold > 0.02) {
		float ice = smoothstep(0.75 - cold * 0.3, 0.95, r + (hash(floor(SCREEN_UV * vec2(240.0, 135.0))) - 0.5) * 0.16);
		col = mix(col, vec3(0.80, 0.90, 1.0), ice * 0.7);
	}
	col += shock * 0.25 * hash(SCREEN_UV * 900.0 + TIME);
	// an eye that is gone takes its half of the world with it
	float side = SCREEN_UV.x;
	col *= mix(1.0, smoothstep(0.30, 0.62, side), 1.0 - clamp(left_eye, 0.0, 1.0));
	col *= mix(1.0, smoothstep(0.70, 0.38, side), 1.0 - clamp(right_eye, 0.0, 1.0));
	// eyelids
	float lid = max(faint, sleepy * (0.35 + 0.65 * smoothstep(0.55, 1.0, sin(TIME * 0.6))));
	float open = 1.0 - lid;
	col *= smoothstep(open * 0.62 + 0.001, open * 0.62 - 0.14, abs(c.y) + c.x * c.x * 0.35) * step(0.001, open) + step(0.999, open) * (1.0 - smoothstep(open * 0.62 + 0.001, open * 0.62 - 0.14, abs(c.y) + c.x * c.x * 0.35));
	COLOR = vec4(col, 1.0);
}
