shader_type spatial;
render_mode cull_disabled, specular_disabled, ambient_light_disabled;
#include "res://shaders/voxel.gdshaderinc"

void fragment() {
	if (cut_off(wpos, (flags & MODEL) != 0)) discard;
	vec4 t = texture(tiles, vec3(UV, float(layer)));
	if (t.a < 0.42) discard;
	vec3 c = t.rgb * dye;
	if ((flags & (GRASS | LEAF)) != 0 && t.a < 0.90) c *= leaf_tint * 1.35;
	vec3 n = normalize(wnrm);
	if ((flags & MODEL) == 0 && !FRONT_FACING) n = -n;
	float rough;
	if ((flags & SWAY) != 0) {
		c *= 1.0 - 0.25 * ground_now.y * smoothstep(0.86, 0.98, cell.a);
		// snow rides on the upper half of standing plants
		if (hash12(floor(wpos.xz * 32.0) + floor(wpos.y * 32.0)) < (ground_now.x - 0.25) * (1.0 - fract(UV.y)) * 1.5) c = vec3(0.92, 0.95, 1.0);
	} else {
		settle(c, rough, n, UV);
	}
	float shine = max(float(flags & GLOW), lit_texel(t.a, vec3(UV, float(layer))));
	ALBEDO = c;
	ROUGHNESS = 1.0;
	EMISSION = c * room_light(n) + c * shine * 1.9;
}

void light() {
	// leaves and blades let light through
	bool thin = (flags & (LEAF | GRASS | SWAY)) != 0;
	float d = dot(NORMAL, LIGHT);
	d = thin ? 0.30 + 0.70 * max(d, 0.0) : max(d, 0.0);
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * d * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? far_sun : 1.0);
}
