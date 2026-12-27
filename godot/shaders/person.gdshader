// People. Flat pixel planes with block-style face shading: tops bright, sides a
// step darker, undersides darkest, so the silhouette reads as built from blocks.
shader_type spatial;
render_mode cull_disabled, specular_disabled, ambient_light_disabled;

uniform sampler2D atlas : source_color, filter_nearest_mipmap, repeat_disable;
// How much cast shadow is let off. Faces stay readable under a fringe or a hat.
uniform float shadow_relief : hint_range(0.0, 1.0) = 0.0;
// Light where this person stands: rgb from lamps, a from the sky.
instance uniform vec4 cell_light = vec4(0.0, 0.0, 0.0, 1.0);
instance uniform vec4 wash = vec4(0.0);  // rgb tint, a amount: wet, hurt, scanned
// One's own arms: x narrows the lens on them, y brings them in front of the world.
instance uniform vec2 inset = vec2(1.0, 0.0);
global uniform vec3 sky_ambient;
#include "res://shaders/lid.gdshaderinc"

varying vec3 world_n;
varying flat float upstairs;

void vertex() {
	// nobody is cut in half: whoever stands above the cut is not shown at all
	upstairs = float(cut_off(MODEL_MATRIX[3].xyz + vec3(0.0, 0.3, 0.0), false));
	world_n = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	POSITION = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	POSITION.xy *= inset.x;
	POSITION.z = mix(POSITION.z, POSITION.w, inset.y);
}

void fragment() {
	vec4 t = texture(atlas, UV);
	if (t.a < 0.5 || upstairs > 0.5) discard;
	vec3 c = t.rgb * COLOR.rgb;
	c = mix(c, wash.rgb, wash.a);
	vec3 n = normalize(world_n) * (FRONT_FACING ? 1.0 : -1.0);
	vec3 a = n * n;
	float face = a.x * 0.80 + a.z * 0.92 + a.y * (n.y > 0.0 ? 1.08 : 0.62);
	vec3 amb = sky_ambient * cell_light.a + cell_light.rgb * 1.25;
	ALBEDO = c;
	ROUGHNESS = 1.0;
	// what shines by itself is marked in alpha. From the picture at its full size: in a smaller
	// one any texel beside an empty one may come out at the same value, and edges light up
	float mark = textureLod(atlas, UV, 0.0).a;
	float glow = step(0.9, mark) * step(mark, 0.985);
	EMISSION = c * amb * face + c * glow * 2.6;
}

void light() {
	float shade = mix(ATTENUATION, 1.0, LIGHT_IS_DIRECTIONAL ? shadow_relief : 0.0);
	// a slight wrap keeps planes from dropping to black at grazing angles
	float d = clamp((dot(NORMAL, LIGHT) + 0.15) / 1.15, 0.0, 1.0);
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * d * shade;
}
