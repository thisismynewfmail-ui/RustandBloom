// Anything carried, dropped or worn on a belt.
shader_type spatial;
render_mode cull_disabled, specular_disabled, ambient_light_disabled;
#define LOOSE
#include "res://shaders/voxel.gdshaderinc"

const float SCREEN[16] = {0.03, 0.53, 0.16, 0.66, 0.78, 0.28, 0.91, 0.41, 0.22, 0.72, 0.09, 0.59, 0.97, 0.47, 0.84, 0.34};

void fragment() {
	if (cut_off(wpos, true)) discard;
	float shine;
	vec4 t = look(UV, wnrm, shine);
	// glass and liquid thin out texel by texel
	ivec2 q = ivec2(FRAGCOORD.xy) % 4;
	if (t.a < 0.78 && t.a <= SCREEN[q.y * 4 + q.x]) discard;
	vec3 c = t.rgb * dye;
	if ((flags & (GRASS | LEAF)) != 0 && t.a < 0.90) c *= leaf_tint;
	sunny = ground_now.w * under_clouds(wpos);
	// what has fallen on it, by texels that stay with it
	if (weathered.x + weathered.y + weathered.z > 0.01) lie_on(c, wnrm, floor(UV * 32.0) + float(layer) * 7.0, weathered.xyz);
	ALBEDO = c;
	EMISSION = c * (lit + fires(wnrm) + shine * 2.0);
}

void light() {
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * max(dot(NORMAL, LIGHT), 0.0) * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? sunny : 1.0);
}
