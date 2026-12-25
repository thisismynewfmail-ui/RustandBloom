shader_type spatial;
render_mode cull_back, specular_schlick_ggx, ambient_light_disabled;
#include "res://shaders/voxel.gdshaderinc"

void fragment() {
	vec4 t = texture(tiles, vec3(UV, float(layer)));
	vec3 c = t.rgb * dye;
	bool tint = (flags & (GRASS | LEAF)) != 0;
	if (tint && t.a < 0.90) c *= leaf_tint * 1.35;
	vec3 n = normalize(wnrm);
	float rough;
	settle(c, rough, n, UV);
	float shine = max(float(flags & GLOW), shines(t.a));
	ALBEDO = c;
	ROUGHNESS = rough;
	SPECULAR = 0.5 * (1.0 - rough);
	EMISSION = c * room_light(n) + c * shine * 1.9;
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
