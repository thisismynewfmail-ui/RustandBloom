// Anything carried, dropped or worn on a belt.
shader_type spatial;
render_mode cull_disabled, specular_disabled, ambient_light_disabled;
#define LOOSE
#include "res://shaders/voxel.gdshaderinc"

const float SCREEN[16] = {0.03, 0.53, 0.16, 0.66, 0.78, 0.28, 0.91, 0.41, 0.22, 0.72, 0.09, 0.59, 0.97, 0.47, 0.84, 0.34};

void fragment() {
	if (cut_off(wpos, true)) discard;
	vec3 n = normalize(wnrm);
	Skin k = skin(UV, n);
	vec4 t = k.tex;
	// glass and liquid thin out texel by texel
	ivec2 q = ivec2(FRAGCOORD.xy) % 4;
	if (t.a < 0.78 && t.a <= SCREEN[q.y * 4 + q.x]) discard;
	vec3 c = t.rgb * dye;
	if ((flags & (GRASS | LEAF)) != 0 && t.a < 0.90) c *= leaf_tint * 1.35;
	cloud_now = 1.0;
	metal_now = k.metal;
	float shine = max(float(flags & GLOW), lit_texel(t.a, vec3(k.at, float(layer))));
	ALBEDO = c;
	ROUGHNESS = 1.0;
	EMISSION = c * light_around(k.n, n, k.lamp_dir) + sheen(k.n, normalize(CAMERA_POSITION_WORLD - wpos), k.rough, k.metal, c, k.lamp_dir) + c * shine * 2.1;
}

void light() {
	float d = max(dot(NORMAL, LIGHT), 0.0);
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * d * ATTENUATION;
}
