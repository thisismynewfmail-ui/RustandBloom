P=[
("""#include "res://shaders/voxel.gdshaderinc"
""","""#include "res://shaders/voxel.gdshaderinc"

// How wet the floor is here, in one of the great halls (`hearth_slab.z`: how much of that there is in the house; nought everywhere else): between the presses and round the pit it is iron, on which water stands and
// oil on the water; on the galleries there are only puddles; and before the fires it is dry, for that is sand. In squares, like everything here.
varying float wet_;
float puddles(vec3 w, vec3 n) {
	if (hearth_slab.z <= 0.0 || n.y < 0.5 || finery < 0.5 || !by_the_fire(w)) return 0.0;
	vec2 q = (floor(w.xz * 16.0 + 0.01) + 0.5) / 16.0;
	float low = 1.0 - smoothstep(1.0, 3.0, w.y - hearth_slab.x);
	float lies = soft_noise(q * 0.19 + 3.1) * 0.62 + soft_noise(q * 0.63 + 11.0) * 0.26 + soft_noise(q * 2.6) * 0.12;
	float dry = 1.0 - smoothstep(9.0, 17.0, min(distance(w.xz, hearth_a.xz), min(distance(w.xz, hearth_b.xz), distance(w.xz, hearth_c.xz))));
	return hearth_slab.z * smoothstep(mix(0.62, 0.40, low), mix(0.70, 0.52, low), lies) * (1.0 - dry);
}
// The hall in it: whatever burns over there, seen the wrong way up, and drawn out toward whoever looks because no water there is ever quite still. (The same sum as for the haze, along the way the look goes on.)
vec3 mirrored(vec3 w, vec3 look, float wet) {
	vec2 q = floor(w.xz * 32.0);
	vec3 n = normalize(vec3((soft_noise(w.xz * 3.1 + works_clock * 0.21) - 0.5) * 0.045, 1.0, (soft_noise(w.zx * 2.7 - works_clock * 0.17) - 0.5) * 0.045));
	vec3 back = reflect(look, n), sum = vec3(0.0);
	mat4 at = mat4(hearth_a, hearth_b, hearth_c, hearth_d);
	vec4 power = hearth_power;
	for (int j = 0; j < 2; j++) {
		for (int i = 0; i < 4; i++) {
			if (power[i] <= 0.0) continue;
			vec3 h = at[i].xyz - w;
			float t0 = dot(h, back);
			if (t0 <= 0.0) continue;
			// (how far the look goes by it: sideways it is as wide as the fire, and up and down as high as its flames)
			vec3 off = h - back * t0;
			float by = length(vec2(length(off.xz) * 0.55, off.y * 0.30));
			sum += power[i] * at[i].w * fire_hue(clamp(t0 / 70.0, 0.0, 1.0)) * (1.9 * exp(-by * by * 1.1) + 0.55 / (1.0 + by * by * 0.55)) * exp(-hearth_hi.w * t0 * 0.7);
		}
		if (hearth_far_too.x <= 0.0) break;
		at = mat4(hearth_e, hearth_f, hearth_g, hearth_h);
		power = hearth_power_too;
	}
	// (the flatter one looks at it the more there is in it, and it takes a step at a time)
	float f = 0.06 + 0.94 * pow(clamp(1.0 + look.y, 0.0, 1.0), 3.0);
	return floor(sum * f * wet * 9.0 + hash12(q) * 0.85) / 9.0;
}
"""),
("""	ALBEDO = c;
	EMISSION += c * (lit""","""	wet_ = puddles(wpos, wnrm);
	if (wet_ > 0.01) {
		c *= 1.0 - 0.45 * wet_;
		EMISSION += mirrored(wpos, normalize(wpos - CAMERA_POSITION_WORLD), wet_) * 0.42;
	}
	ALBEDO = c;
	EMISSION += c * (lit"""),
("""	DIFFUSE_LIGHT += LIGHT_COLOR / PI * max(dot(NORMAL, LIGHT), 0.0) * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? sunny : 1.0);
}""","""	DIFFUSE_LIGHT += LIGHT_COLOR / PI * max(dot(NORMAL, LIGHT), 0.0) * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? sunny : 1.0);
	// (every lamp stands in a wet floor, in three steps; what it is painted in has nothing to do with that)
	if (wet_ > 0.01 && !LIGHT_IS_DIRECTIONAL && finery > 1.5) {
		float s = pow(max(dot(NORMAL, normalize(LIGHT + VIEW)), 0.0), 110.0);
		DIFFUSE_LIGHT += LIGHT_COLOR * floor(s * 3.0 + 0.45) / 3.0 * ATTENUATION * wet_ * 0.16 / max(ALBEDO, vec3(0.02));
	}
}"""),
]
