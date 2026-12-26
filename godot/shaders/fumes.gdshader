// What comes out of an exhaust and off a wheel: square puffs, each with a colour of its own.
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, depth_draw_never;

global uniform vec3 sky_ambient;

varying float shade;

void vertex() {
	shade = 0.80 + 0.20 * normalize(MODEL_NORMAL_MATRIX * NORMAL).y;
}

void fragment() {
	ALBEDO = COLOR.rgb * shade * (sky_ambient * 1.55 + 0.05);
	ALPHA = COLOR.a;
}
