// Over a bath the air trembles: what is behind it is seen a little beside where it is.
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, depth_draw_never, fog_disabled;

global uniform float works_clock;
uniform sampler2D seen : hint_screen_texture, filter_linear, repeat_disable;
instance uniform vec4 bath = vec4(1.0, 2.0, 0.0, 1.0); // half as wide, how high it reaches, which one, how hot
varying vec3 at;
varying vec2 spot;

float hash12(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}
float soft(vec2 p) {
	vec2 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash12(i), hash12(i + vec2(1.0, 0.0)), f.x), mix(hash12(i + vec2(0.0, 1.0)), hash12(i + vec2(1.0, 1.0)), f.x), f.y);
}

void vertex() {
	// it always stands broadside to whoever looks
	vec3 mid = MODEL_MATRIX[3].xyz, look = CAMERA_POSITION_WORLD - mid;
	vec3 r = normalize(vec3(look.z, 0.0, -look.x) + vec3(1e-4, 0.0, 0.0));
	spot = VERTEX.xy + 0.5;
	at = mid + r * VERTEX.x * 2.0 * bath.x + vec3(0.0, spot.y * bath.y, 0.0);
	POSITION = PROJECTION_MATRIX * VIEW_MATRIX * vec4(at, 1.0);
}

void fragment() {
	float edge = smoothstep(0.0, 0.25, spot.x) * smoothstep(1.0, 0.75, spot.x) * smoothstep(1.0, 0.45, spot.y) * smoothstep(0.0, 0.06, spot.y);
	vec2 q = vec2(spot.x * bath.x * 5.0, spot.y * bath.y * 2.2 - works_clock * 1.7) + bath.z * 13.0;
	vec2 off = vec2(soft(q) - 0.5, soft(q * 1.3 + 7.0) - 0.5);
	float far = -(VIEW_MATRIX * vec4(at, 1.0)).z;
	ALBEDO = textureLod(seen, SCREEN_UV + off * edge * bath.w * 0.050 / max(far * 0.35, 1.0), 0.0).rgb;
	ALPHA = step(0.01, edge);
}
