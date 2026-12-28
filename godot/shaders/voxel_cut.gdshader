// Whatever has holes in it: leaves, grass, flowers, bars, and the small things that stand about in rooms.
shader_type spatial;
render_mode cull_disabled, specular_disabled, ambient_light_disabled;
#define BENDS
#include "res://shaders/voxel.gdshaderinc"

varying float thin; // light goes through it

void fragment() {
	if (cut_off(wpos, (flags & MODEL) != 0)) discard;
	float shine;
	vec3 n = wnrm;
	if ((flags & MODEL) == 0 && !FRONT_FACING) n = -n;
	vec4 t = look(UV, n, shine);
	if (t.a < 0.42) discard;
	vec3 c = t.rgb * dye;
	if (t.a < 0.90) c *= leaf_tint;
	sunny = ground_now.w * under_clouds(wpos);
	thin = (flags & (LEAF | GRASS | SWAY | CROWN)) != 0 && (marks & FLAME) == 0 ? 1.0 : 0.0;
	if ((flags & SWAY) != 0) {
		if ((marks & FLAME) == 0) {
			// darker at the root, where the light has further to come
			c *= 0.70 + 0.36 * (1.0 - fract(UV.y));
			if (weathers()) {
				c *= 1.0 - 0.25 * ground_now.y * ((marks & OUTSIDE) != 0 ? 1.0 : 0.0);
				// snow rides on the upper half of standing plants, rime on their tips
				float g = hash12(floor(wpos.xz * 32.0) + floor(wpos.y * 32.0));
				if (g < (ground_now.x - 0.10) * (1.0 - fract(UV.y)) * 1.5) c = vec3(0.74, 0.78, 0.84);
				else if (g < air.w * (0.9 - 1.5 * fract(UV.y)) && (marks & OUTSIDE) != 0) c = mix(c, vec3(0.62, 0.70, 0.78), 0.6);
			}
		}
	} else if (weathers()) {
		settle(c, n, CAMERA_POSITION_WORLD);
		if ((flags & CROWN) != 0 && abs(n.y) < 0.5 && ground_now.x > 0.02 && cell.a > 0.7) {
			// and some of it is blown against the flanks of a crown, most under the eaves of the bough above
			vec2 q = floor(vec2(abs(n.x) > 0.5 ? wpos.z : wpos.x, wpos.y) * 32.0);
			float g = hash12(q) * 0.5 + hash12(floor(q / 3.0) + 11.0) * 0.5;
			if (g < ground_now.x * (0.10 + 0.34 * pow(fract(wpos.y), 3.0))) c = vec3(0.70, 0.75, 0.82);
		}
	}
	ALBEDO = c;
	EMISSION = c * (lit + fires(n) + shine * 2.0);
}

void light() {
	// leaves and blades let light through, most of it when one looks toward the sun
	float d = dot(NORMAL, LIGHT);
	vec3 s = LIGHT_COLOR / PI * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? sunny : 1.0);
	if (thin > 0.5) {
		float through = pow(max(dot(-VIEW, LIGHT), 0.0), 5.0);
		DIFFUSE_LIGHT += s * (0.22 + 0.78 * max(d, 0.0) + 0.45 * through) * mix(vec3(1.0), vec3(1.10, 1.04, 0.62), through);
	} else {
		DIFFUSE_LIGHT += s * max(d, 0.0);
	}
}
