// Light that has hold of somebody: the field over a display stand, the ring of signs it comes out of, what is round their wrists and
// ankles, and the threads that go down from there. All of it is drawn in four flocks (`bloom_godot/src/field.rs`), and which it is stands
// in the last of an instance's own numbers.
// (Custom: which one it is, 0 .. 1; how strongly it burns; a number of its own; what: 0 the field, 1 the ring, 2 a cuff, 3 a thread, 4 the light that goes up in a beam. Colour: its colour.)
shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled, fog_disabled;
#include "res://shaders/lid.gdshaderinc"

uniform float clock = 0.0;

varying flat vec4 own;
varying flat vec3 dye;
varying vec2 on;
varying vec3 there;
varying vec3 out_;

float hash12(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}
// a sign in a box of five by five: nobody can read it, but it is the same on both sides of its middle, as things are that somebody has thought of
float sign_(vec2 p, float n) {
	vec2 c = floor(p * 5.0);
	if (c.x < 0.0 || c.y < 0.0 || c.x > 4.0 || c.y > 4.0) return 0.0;
	c.x = abs(c.x - 2.0);
	float on_ = step(0.46, hash12(c + n * 17.31));
	return c.x < 0.5 ? max(on_, step(0.3, hash12(vec2(c.y, n)))) : on_;
}

void vertex() {
	own = INSTANCE_CUSTOM;
	dye = COLOR.rgb;
	on = UV;
	there = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	out_ = mat3(MODEL_MATRIX) * NORMAL;
	POSITION = own.y <= 0.002 || cut_off(MODEL_MATRIX[3].xyz, false) ? vec4(2.0, 2.0, 2.0, 1.0) : PROJECTION_MATRIX * VIEW_MATRIX * vec4(there, 1.0);
}

void fragment() {
	int what = int(own.w + 0.5);
	vec3 v = normalize(CAMERA_POSITION_WORLD - there);
	float face = abs(dot(normalize(out_), v));
	float k = 0.0, pale = 0.0;
	if (what == 0) {
		// thin where one looks straight into it, and dense along its edge; in steps, like everything here
		float rim = floor(pow(1.0 - face, 1.7) * 7.0) / 7.0;
		float up = on.y;
		float ring = step(0.88, fract(up * 6.0 - clock * 0.42 + own.x));
		vec2 cell = vec2(floor(on.x * 30.0), floor(up * 26.0 - clock * 1.7));
		float mote = step(0.955, hash12(cell + own.x * 91.0)) * step(0.4, fract(on.x * 30.0)) * step(0.4, fract(up * 26.0 - clock * 1.7));
		float ends = smoothstep(0.0, 0.10, up) * (1.0 - smoothstep(0.55, 1.0, up));
		// (whoever is in it is to be seen, and not only that it burns: there is next to nothing of it before their face)
		k = (0.022 + rim * 0.44 + ring * 0.09 + mote * 0.55) * ends;
		pale = mote * 0.6;
	} else if (what == 1) {
		vec2 p = on * 2.0 - 1.0;
		float r = length(p);
		if (r > 1.0) discard;
		float turn = atan(p.y, p.x) / 6.2831853;
		// the outer ring goes round one way, and the inner the other
		float a = fract(turn + clock * 0.021 + own.x) * 22.0;
		float b = fract(turn - clock * 0.034 + own.x) * 40.0;
		k += r > 0.74 && r < 0.93 ? sign_(vec2(fract(a) * 1.25 - 0.1, (r - 0.74) / 0.19), floor(a) + floor(own.x * 50.0)) : 0.0;
		k += step(abs(r - 0.955), 0.012) + step(abs(r - 0.70), 0.010);
		k += step(abs(r - 0.55), 0.03) * step(0.35, fract(b));
		k *= 0.75;
		k += exp(-r * r * 9.0) * (0.75 + 0.15 * sin(clock * 2.1 + own.x * 40.0));
	} else if (what == 2) {
		float run = 1.0 - abs(fract(on.x * 2.0 - clock * 0.9 + own.x) * 2.0 - 1.0);
		k = 0.42 + 0.35 * floor(face * 4.0) / 4.0 + 0.75 * step(0.82, run);
		// (whoever pulls at it makes it burn up)
		k *= 1.0 + 1.6 * own.z;
		pale = 0.22 + 0.4 * step(0.82, run) + 0.3 * own.z;
	} else if (what == 3) {
		float s = own.z + on.y;
		float bead = step(0.72, fract(s * 1.4 - clock * 1.9 + own.x));
		k = (0.24 + 0.55 * bead + 0.12 * hash12(vec2(floor(s * 9.0), floor(clock * 14.0) + own.x * 9.0))) * (0.45 + 0.55 * face);
		pale = bead * 0.5;
	} else {
		float up = on.y;
		k = exp(-up * 2.6) * pow(face, 1.4) * 0.35;
	}
	ALBEDO = mix(dye, vec3(1.0), pale) * k * own.y;
}
