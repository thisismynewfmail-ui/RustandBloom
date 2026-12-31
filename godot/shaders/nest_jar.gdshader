// What stands in the vessels of a nest (`bloom_godot/src/nest_show.rs`): warm, teal, and full of something finer than bubbles. It is brightest at its edge, for there one looks through the most of it.
shader_type spatial;
render_mode blend_mix, cull_back, unshaded, depth_draw_never, shadows_disabled;

instance uniform float lives = 0.0; // is there somebody in it?

float hash(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

void fragment() {
	float rim = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 1.7);
	// (in squares, like everything here)
	vec2 q = floor(vec2(UV.x * 72.0, UV.y * 44.0 + TIME * (0.6 + 1.6 * lives)));
	float mote = step(0.985, hash(q)) * (0.4 + 0.6 * lives);
	float slow = 0.5 + 0.5 * sin(TIME * 0.7 + floor(UV.y * 22.0) * 0.45);
	vec3 deep = vec3(0.02, 0.20, 0.17), light = vec3(0.16, 0.78, 0.62);
	ALBEDO = mix(deep, light, rim * 0.8 + mote * 0.7 + 0.06 * slow);
	// (whoever is in there is what one is to see)
	ALPHA = clamp(0.13 + rim * 0.34 + mote * 0.45, 0.0, 0.80);
}
