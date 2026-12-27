// What solid blocks look like. Shared by `voxel_solid` and, with the roofs off, `voxel_open`.
#include "res://shaders/voxel.gdshaderinc"

void fragment() {
#ifdef OPEN
	if (cut_off(wpos, (flags & MODEL) != 0)) discard;
#endif
	vec4 t = texture(tiles, vec3(UV, float(layer)));
	vec3 c = t.rgb * dye;
	bool tint = (flags & (GRASS | LEAF)) != 0;
	if (tint && t.a < 0.90) {
		// pasture is never one green: broad drifts, stepped so they stay square
		vec2 q = floor(wpos.xz) * 0.043;
		float drift = sin(q.x * 1.7 + sin(q.y * 1.3) * 1.9) * 0.5 + sin(q.y * 2.3 + sin(q.x * 0.9) * 2.1) * 0.5;
		c *= leaf_tint * (1.33 + 0.16 * drift + 0.10 * (hash12(floor(wpos.xz)) - 0.5)) * vec3(1.0 + 0.07 * drift, 1.0, 1.0 - 0.05 * drift);
	}
	vec3 n = normalize(wnrm);
	float rough;
	settle(c, rough, n, UV);
	float shine = max(float(flags & GLOW), lit_texel(t.a, vec3(UV, float(layer))));
	ALBEDO = c;
	ROUGHNESS = rough;
	SPECULAR = 0.5 * (1.0 - rough);
	EMISSION = c * room_light(n) + c * shine * 1.9;
#ifdef OPEN
	if (!FRONT_FACING) {
		// one looks into the wall itself
		ALBEDO = vec3(0.004);
		EMISSION = vec3(0.004, 0.005, 0.006);
		ROUGHNESS = 1.0;
	}
#endif
}

void light() {
	float d = max(dot(NORMAL, LIGHT), 0.0);
	float s = LIGHT_IS_DIRECTIONAL ? far_sun : 1.0;
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * d * ATTENUATION * s;
	if (ROUGHNESS < 0.95) {
		vec3 h = normalize(LIGHT + VIEW);
		SPECULAR_LIGHT += LIGHT_COLOR * pow(max(dot(NORMAL, h), 0.0), 90.0) * (1.0 - ROUGHNESS) * ATTENUATION * s * 0.5;
	}
}
