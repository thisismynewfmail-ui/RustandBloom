// One's breath when it is cold (`bloom_godot/src/frost.rs`): a few cubes of hardly anything.
shader_type spatial;
render_mode unshaded, cull_back, depth_draw_never, shadows_disabled;

void fragment() {
	float rim = clamp(dot(NORMAL, VIEW), 0.0, 1.0);
	ALBEDO = COLOR.rgb;
	ALPHA = COLOR.a * (0.35 + 0.65 * rim);
}
