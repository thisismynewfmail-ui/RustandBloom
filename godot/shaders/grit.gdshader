// Small hard things: sparks, embers, splinters, spent cases, bits of ice, drops; and arrows. Each is a box of its own
// size. Where it is has been worked out by then (`blaze.rs`).
shader_type spatial;
render_mode cull_back, ambient_light_disabled, specular_disabled;

// colour: its own, and how much of its time is left. Custom: the light of its cell (sky, red, green, blue, four bits
// each), how strongly it shines, which one it is, and what (`Stuff`; 20 an arrow). 64 more: it belongs to one's own hands
global uniform vec3 sky_ambient;
#include "res://shaders/lid.gdshaderinc"

varying flat vec4 lit;
varying flat vec4 own; // how strongly it shines, which, what, time left
varying vec3 dye;
varying vec3 world_n;
varying vec3 spot;     // where on the box, -0.5 .. 0.5
varying vec3 side;     // which face of it

float hash12(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

void vertex() {
	int l = int(INSTANCE_CUSTOM.x + 0.5), w = int(INSTANCE_CUSTOM.w + 0.5);
	lit = vec4(float(l >> 8 & 15), float(l >> 4 & 15), float(l & 15), float(l >> 12 & 15)) / 15.0;
	own = vec4(INSTANCE_CUSTOM.yz, float(w & 63), COLOR.a);
	dye = COLOR.rgb;
	spot = VERTEX;
	side = NORMAL;
	world_n = normalize(mat3(MODEL_MATRIX) * NORMAL);
	POSITION = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	if (w >= 64) POSITION.z = mix(POSITION.z, POSITION.w, 0.92);
	if (cut_off(MODEL_MATRIX[3].xyz, false)) POSITION = vec4(2.0, 2.0, 2.0, 1.0); // (above the cut, with the roofs off)
}

void fragment() {
	int what = int(own.z + 0.5);
	vec3 c = dye;
	float glow = own.x;
	if (what < 2) {
		// white first, then its own colour, then a cinder
		c = mix(dye * mix(vec3(0.8, 0.35, 0.25), vec3(1.0), smoothstep(0.0, 0.45, own.w)), vec3(1.0), smoothstep(0.55, 1.0, own.w) * (what == 0 ? 0.75 : 0.35));
	} else if (what == 3 || what == 4) {
		// a case: a hole at one end, a cap at the other. Paper ones have a foot of brass
		bool foot = spot.z < -0.18;
		if (what == 4 && foot) c = vec3(0.52, 0.33, 0.10);
		if (side.z > 0.5) c = max(abs(spot.x), abs(spot.y)) < 0.34 ? vec3(0.02) : c * 0.8;
		else if (side.z < -0.5) c = max(abs(spot.x), abs(spot.y)) < 0.2 ? c * vec3(0.55, 0.42, 0.40) : c;
		else c *= spot.z < -0.40 ? 1.25 : (spot.z < -0.32 ? 0.55 : (what == 3 && spot.z > 0.30 ? 0.62 : 1.0));
	} else if (what == 2) {
		vec2 q = abs(side.x) > 0.5 ? spot.yz : (abs(side.y) > 0.5 ? spot.xz : spot.xy);
		c *= 0.80 + 0.40 * hash12(floor(q * 3.0) + own.y * 97.0 + side.xy * 5.0);
	} else if (what == 5) {
		c = mix(c, vec3(1.0), 0.35 * step(0.30, max(abs(spot.x), abs(spot.y))));
	} else if (what == 6) {
		c = mix(c, vec3(1.0), 0.22 * step(0.5, side.y));
	}
	vec3 n = normalize(world_n);
	vec3 a = n * n;
	float face = a.x * 0.80 + a.z * 0.92 + a.y * (n.y > 0.0 ? 1.08 : 0.62);
	vec3 amb = sky_ambient * lit.a + lit.rgb * 1.25 + vec3(0.013, 0.015, 0.021);
	float on = clamp(glow, 0.0, 1.0);
	ALBEDO = c * (1.0 - on);
	ROUGHNESS = 1.0;
	EMISSION = c * amb * face * (1.0 - on) + c * glow;
}

void light() {
	float d = clamp((dot(NORMAL, LIGHT) + 0.15) / 1.15, 0.0, 1.0);
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * d * ATTENUATION;
}
