// Anything carried, dropped or worn on a belt.
shader_type spatial;
render_mode cull_disabled, specular_disabled, ambient_light_disabled;
#define LOOSE
#include "res://shaders/voxel.gdshaderinc"

const float SCREEN[16] = {0.03, 0.53, 0.16, 0.66, 0.78, 0.28, 0.91, 0.41, 0.22, 0.72, 0.09, 0.59, 0.97, 0.47, 0.84, 0.34};

void fragment() {
	if (cut_off(wpos, true)) discard;
	vec3 n = normalize(wnrm);
	Skin k = skin(UV, n, VERTEX, mat3(INV_VIEW_MATRIX));
	vec4 t = k.tex;
	// glass and liquid thin out texel by texel
	ivec2 q = ivec2(FRAGCOORD.xy) % 4;
	if (t.a < 0.78 && t.a <= SCREEN[q.y * 4 + q.x]) discard;
	vec3 c = t.rgb * dye;
	if ((flags & (GRASS | LEAF)) != 0 && t.a < 0.90) c *= leaf_tint * 1.35;
	cloud_now = under_clouds(wpos, air.x);
	// what has fallen on it, by texels that stay with it
	lie_on(c, n, floor(UV * 32.0) + float(layer) * 7.0, weathered.xyz);
	k.rough = mix(k.rough, 0.45, weathered.x * 0.6);
	metal_now = k.metal;
	ALBEDO = c;
	ROUGHNESS = k.rough;
	NORMAL = normalize((VIEW_MATRIX * vec4(k.n, 0.0)).xyz) * (FRONT_FACING ? 1.0 : -1.0);
	EMISSION = c * light_around(k.n, n, k.lamp_dir) * (1.0 - 0.45 * k.metal) + sheen(k.n, mat3(INV_VIEW_MATRIX) * VIEW, k.rough, k.metal, c, k.lamp_dir) + c * k.shine * 2.1;
}

void light() {
	float d = max(dot(NORMAL, LIGHT), 0.0);
	float s = ATTENUATION * (LIGHT_IS_DIRECTIONAL ? cloud_now : 1.0);
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * d * s * (1.0 - 0.55 * metal_now);
	if (ROUGHNESS < 0.90) {
		vec3 h = normalize(LIGHT + VIEW);
		float a = max(ROUGHNESS * ROUGHNESS, 0.004);
		float nh = max(dot(NORMAL, h), 0.0);
		float q = nh * nh * (a * a - 1.0) + 1.0;
		float g = min(a * a / (PI * q * q), 60.0);
		SPECULAR_LIGHT += LIGHT_COLOR * g * d * s * mix(vec3(0.045), ALBEDO, metal_now) * 0.8;
	}
}
