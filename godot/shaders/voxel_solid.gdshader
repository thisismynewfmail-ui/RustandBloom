shader_type spatial;
render_mode cull_back, specular_schlick_ggx, ambient_light_disabled;
#include "res://shaders/voxel.gdshaderinc"

void fragment() {
	vec3 n = normalize(wnrm);
	Skin k = skin(UV, n);
	vec3 c = k.tex.rgb * dye;
	if ((flags & (GRASS | LEAF)) != 0 && k.tex.a < 0.90) {
		// pasture is never one green: broad drifts, stepped so they stay square
		vec2 q = floor(wpos.xz) * 0.043;
		float drift = sin(q.x * 1.7 + sin(q.y * 1.3) * 1.9) * 0.5 + sin(q.y * 2.3 + sin(q.x * 0.9) * 2.1) * 0.5;
		c *= leaf_tint * (1.26 + 0.17 * drift + 0.12 * (hash12(floor(wpos.xz)) - 0.5)) * vec3(1.0 + 0.08 * drift, 1.0, 1.0 - 0.06 * drift);
	}
	cloud_now = under_clouds(wpos, ground_now.z);
	settle(c, k, n);
	float shine = max(float(flags & GLOW), shines(k.tex.a));
	vec3 view = normalize(CAMERA_POSITION_WORLD - wpos);
	metal_now = k.metal;
	ALBEDO = c;
	ROUGHNESS = k.rough;
	METALLIC = 0.0;
	SPECULAR = 0.5 * (1.0 - k.rough);
	NORMAL = normalize((VIEW_MATRIX * vec4(k.n, 0.0)).xyz);
	EMISSION = c * light_around(k.n, n, k.lamp_dir) * (1.0 - 0.45 * k.metal) + sheen(k.n, view, k.rough, k.metal, c, k.lamp_dir) + c * shine * 2.1;
}

void light() {
	float d = max(dot(NORMAL, LIGHT), 0.0);
	float s = ATTENUATION * (LIGHT_IS_DIRECTIONAL ? far_sun * cloud_now : 1.0);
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
