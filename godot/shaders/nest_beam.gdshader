// The light that a craft lets down on somebody (`bloom_godot/src/nest_show.rs`): a cone of it, open at both ends, and in it everything that is loose on the ground there goes up, in squares.
shader_type spatial;
render_mode blend_add, cull_disabled, unshaded, depth_draw_never, shadows_disabled;

instance uniform float burns = 0.0;
instance uniform float long = 12.0; // metres from end to end

float hash(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

void fragment() {
	float rim = pow(clamp(abs(dot(NORMAL, VIEW)), 0.0, 1.0), 1.4);
	// (UV.y is nought above)
	float up = TIME * 2.6;
	vec2 q = floor(vec2(UV.x * 96.0, UV.y * long * 8.0 + up * 8.0));
	float mote = step(0.978, hash(q));
	float bar = 0.5 + 0.5 * sin((UV.y * long + up) * 3.1);
	float foot = smoothstep(1.0, 0.82, UV.y) * 0.5 + 0.5;
	vec3 c = mix(vec3(0.10, 0.62, 0.52), vec3(0.62, 0.42, 1.0), UV.y * 0.55);
	ALBEDO = (c * (0.10 + 0.10 * bar) * rim * foot + vec3(0.75, 1.0, 0.92) * mote * 0.55 * rim) * burns;
	ALPHA = 1.0;
}
