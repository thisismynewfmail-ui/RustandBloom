shader_type spatial;
render_mode cull_disabled, specular_schlick_ggx, ambient_light_disabled, depth_draw_never;
#include "res://shaders/voxel.gdshaderinc"
uniform sampler2D depth_tex : hint_depth_texture, filter_nearest;

void fragment() {
	if (cut_off(wpos, (flags & MODEL) != 0)) discard;
	vec3 n = normalize(wnrm) * (FRONT_FACING ? 1.0 : -1.0);
	if ((flags & WATER) != 0) {
		// two sheets of texels sliding across each other, in whole-texel steps
		float k = floor(TIME * 7.0) / 32.0;
		vec2 u = abs(n.y) > 0.5 ? wpos.xz : vec2(UV.x, UV.y - k * 1.5);
		vec3 a = texture(tiles, vec3(u * 0.5 + vec2(k * 0.35, k * 0.2), float(layer))).rgb;
		vec3 b = texture(tiles, vec3(u * 0.5 - vec2(k * 0.22, -k * 0.31) + 0.37, float(layer))).rgb;
		vec3 c = mix(a, b, 0.5);
		vec4 clim = textureLod(climate, wpos.xz / map_size, 0.0);
		c *= mix(vec3(0.30, 0.52, 0.74), vec3(0.30, 0.80, 0.80), smoothstep(0.4, 0.9, clim.r));
		c = mix(c, vec3(0.34, 0.05, 0.05), clim.a * 0.8);
		float z = texture(depth_tex, SCREEN_UV).r;
		vec4 p = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, z, 1.0);
		float thick = max(0.0, -p.z / p.w + VERTEX.z);
		float f = pow(1.0 - max(dot(normalize(VIEW), normalize(NORMAL)), 0.0), 3.0);
		vec3 refl = mix(sky_horizon, sky_zenith, 0.62) * (0.2 + 0.8 * cell.a);
		// ripples as chips of sky
		float chip = step(0.86, hash12(floor(wpos.xz * 4.0 + vec2(floor(TIME * 3.0), 0.0)))) * f;
		vec3 lit = c * room_light(n);
		ALBEDO = c * (1.0 - f * 0.6);
		EMISSION = lit * (1.0 - f * 0.6) + refl * (f * 0.75 + chip * 0.25);
		ALPHA = clamp(0.46 + thick * 0.15 + f * 0.40, 0.0, 0.97);
		// foam where it meets something
		if (thick < 0.10 + 0.07 * hash12(floor(wpos.xz * 16.0) + floor(TIME * 2.0)) && FRONT_FACING) {
			ALBEDO = vec3(0.9);
			EMISSION = room_light(n) * 0.9;
			ALPHA = 0.55;
		}
		ROUGHNESS = 0.12;
		SPECULAR = 0.6;
	} else {
		vec4 t = texture(tiles, vec3(UV, float(layer)));
		vec3 c = t.rgb * dye;
		float f = pow(1.0 - abs(dot(normalize(VIEW), normalize(NORMAL))), 4.0);
		vec3 refl = mix(sky_horizon, sky_zenith, 0.5) * cell.a;
		float shine = float(flags & GLOW);
		ALBEDO = c;
		EMISSION = c * room_light(n) + refl * f * 0.55 + c * shine * 1.9;
		ALPHA = clamp(t.a + f * 0.35, 0.0, 1.0);
		ROUGHNESS = 0.15;
		SPECULAR = 0.5;
	}
}

void light() {
	float s = LIGHT_IS_DIRECTIONAL ? far_sun : 1.0;
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * max(dot(NORMAL, LIGHT), 0.0) * ATTENUATION * s;
	vec3 h = normalize(LIGHT + VIEW);
	SPECULAR_LIGHT += LIGHT_COLOR * pow(max(dot(NORMAL, h), 0.0), 240.0) * ATTENUATION * s * 0.9;
}
