shader_type spatial;
render_mode cull_disabled, specular_disabled, ambient_light_disabled;
#include "res://shaders/voxel.gdshaderinc"

void fragment() {
	if (cut_off(wpos, (flags & MODEL) != 0)) discard;
	vec3 n = normalize(wnrm);
	if ((flags & MODEL) == 0 && !FRONT_FACING) n = -n;
	Skin k = skin(UV, n);
	if (k.tex.a < 0.42) discard;
	vec3 c = k.tex.rgb * dye;
	if ((flags & (GRASS | LEAF)) != 0 && k.tex.a < 0.90) c *= leaf_tint * 1.30;
	cloud_now = under_clouds(wpos, ground_now.z);
	bool thin = (flags & (LEAF | GRASS | SWAY | CROWN)) != 0;
	if ((flags & CROWN) != 0) {
		// a crown is darker the deeper one looks into it, and no two boughs are the same green
		float bough = soft_noise(wpos.xz * 0.45 + wpos.y * 0.31);
		c *= 0.80 + 0.36 * bough;
	}
	if ((flags & SWAY) != 0) {
		c *= 1.0 - 0.25 * ground_now.y * smoothstep(0.86, 0.98, cell.a);
		// darker at the root, where the light has further to come
		c *= 0.66 + 0.42 * (1.0 - fract(UV.y));
		// snow rides on the upper half of standing plants
		if (hash12(floor(wpos.xz * 32.0) + floor(wpos.y * 32.0)) < (ground_now.x - 0.25) * (1.0 - fract(UV.y)) * 1.5) c = vec3(0.92, 0.95, 1.0);
	} else {
		settle(c, k, n);
	}
	float shine = max(float(flags & GLOW), lit_texel(k.tex.a, vec3(k.at, float(layer))));
	ALBEDO = c;
	ROUGHNESS = 1.0;
	metal_now = thin ? 1.0 : 0.0;
	if (!thin) NORMAL = normalize((VIEW_MATRIX * vec4(k.n, 0.0)).xyz);
	EMISSION = c * light_around(k.n, n, k.lamp_dir) + c * shine * 2.1;
}

void light() {
	// leaves and blades let light through, most of it when one looks toward the sun
	float d = dot(NORMAL, LIGHT);
	float s = ATTENUATION * (LIGHT_IS_DIRECTIONAL ? far_sun * cloud_now : 1.0);
	if (metal_now > 0.5) {
		float through = pow(max(dot(-VIEW, LIGHT), 0.0), 5.0);
		d = 0.26 + 0.74 * max(d, 0.0) + 0.9 * through;
		DIFFUSE_LIGHT += LIGHT_COLOR / PI * d * s * mix(vec3(1.0), vec3(1.10, 1.04, 0.62), through);
	} else {
		DIFFUSE_LIGHT += LIGHT_COLOR / PI * max(d, 0.0) * s;
	}
}
