// What flies about in the works: sparks, slag, a stream of iron, steam, smoke, oil. Whoever sends one out (`mill_air.rs`, `bloom_mill/src/fly.rs`) says once
// where from, how fast and what it is; from there on it is flown here, and nobody touches it again. The flight is that of `Born::place` in `fly.rs`, word for word.
//
// The matrix of such a thing is no matrix: [0] how fast it sets out, [1] how long it lives, how thick it is at first and at last, [2] what pulls it down, how
// soon the air has stopped it, when it touches the floor or the roof, [3] where from. Custom: when it was born, what it is and which one (the whole part and the
// rest), the light of its cell (sky, red, green, blue, four bits each), and a number of its own.
#include "res://shaders/light.gdshaderinc"
#include "res://shaders/lid.gdshaderinc"

// one row of four to each kind, out of the table in `fly.rs`: what becomes of it, how far it strays, how much of its speed it keeps, up and along;
// how hot at first and at last, how long a streak, how solid; the colour it is seen in at first; and at last
uniform vec4 kinds[68];

const int STREAK = 0;
const int DROP = 1;
const int CHIP = 2;
const int THREAD = 3;
const int ROD = 4;
const int PUFF = 5;
const int FLAME = 6;
const int FLAT = 7;

struct Born {
	vec3 at;
	vec3 vel;
	float age;
	float life;
	vec2 size;
	float fall;
	float drag;
	float hit;
	float seed;
	int kind;
	vec4 look; // what becomes of it, straying, keeping
	vec4 heat; // how hot, first and last, streak, solid
};

// how much of its speed counts so long after, and how much of its fall
vec2 gone(Born b, float a) {
	if (b.drag < 0.02) return vec2(a, a * a * 0.5);
	float e = (1.0 - exp(-b.drag * a)) / b.drag;
	return vec2(e, (a - e) / b.drag);
}
vec3 free_(Born b, float a) {
	vec2 g = gone(b, a);
	return b.at + b.vel * g.x - vec3(0.0, b.fall * g.y, 0.0);
}
vec3 speed(Born b, float a) {
	return b.vel * exp(-b.drag * a) - vec3(0.0, b.fall * gone(b, a).x, 0.0);
}
// Where it is so long after it was born; w: does it lie there already?
vec4 place(Born b, float a) {
	int what = int(b.look.x + 0.5);
	float stray = b.look.y;
	vec3 p = free_(b, min(a, b.hit));
	float s = a - b.hit, turn = b.seed * 40.0;
	if (what == PUFF || what == FLAME) {
		// it strays, and under a roof it creeps along it
		float go = stray * min(a + 0.35 * a * a, a * 1.6);
		p.x += sin(turn + a * 1.7) * go * 0.6 + sin(turn * 1.7 + a * 0.6) * go * 0.4;
		p.z += sin(turn * 2.3 + a * 1.5) * go * 0.6 + sin(turn * 0.7 + a * 0.7) * go * 0.4;
		if (s > 0.0) p.xz += vec2(cos(turn), sin(turn)) * 1.5 * (1.0 - exp(-s * 0.45)) * min(stray * 4.0, 1.0);
		return vec4(p, step(0.0, s));
	}
	if (stray > 0.0) p += vec3(sin(turn + a * 2.9), 0.4 * sin(turn * 1.3 + a * 2.1), sin(turn * 2.1 + a * 2.5)) * stray * a / (1.0 + a * 0.5) * 0.35;
	if (s <= 0.0 || b.look.z <= 0.0) return vec4(p, step(0.0, s));
	// it comes off the floor twice, and then it lies there
	vec3 v = speed(b, b.hit);
	float g = max(b.fall, 1.0), up = abs(v.y) * b.look.z;
	vec3 along = vec3(v.x, 0.0, v.z) * b.look.w;
	for (int i = 0; i < 2; i++) {
		float far = 2.0 * up / g;
		if (s < far) return vec4(p + along * s + vec3(0.0, up * s - 0.5 * g * s * s, 0.0), 0.0);
		p += along * far;
		s -= far;
		up *= b.look.z;
		along *= b.look.w;
	}
	return vec4(p + along * 0.12 * (1.0 - exp(-s * 8.0)), 1.0);
}
Born born(mat4 m, vec4 own) {
	Born b;
	b.vel = m[0].xyz;
	b.life = m[1].x;
	b.size = m[1].yz;
	b.fall = m[2].x;
	b.drag = m[2].y;
	b.hit = m[2].z;
	b.at = m[3].xyz;
	b.age = works_clock - own.x;
	b.kind = int(own.y);
	b.seed = fract(own.y);
	b.look = kinds[b.kind * 4];
	b.heat = kinds[b.kind * 4 + 1];
	return b;
}
vec4 cell_of(float packed) {
	int l = int(packed + 0.5);
	return vec4(float(l >> 8 & 15), float(l >> 4 & 15), float(l & 15), float(l >> 12 & 15)) / 15.0;
}
// a direction, and two more across it
mat3 across(vec3 d) {
	vec3 u = normalize(cross(d, abs(d.y) < 0.94 ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0)));
	return mat3(u, cross(d, u), d);
}
mat3 tumbled(float a) {
	float c = cos(a), s = sin(a), e = cos(a * 0.6), f = sin(a * 0.6);
	return mat3(vec3(c, 0.0, -s), vec3(0.0, 1.0, 0.0), vec3(s, 0.0, c)) * mat3(vec3(e, f, 0.0), vec3(-f, e, 0.0), vec3(0.0, 0.0, 1.0));
}
