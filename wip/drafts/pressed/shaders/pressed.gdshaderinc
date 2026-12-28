// What becomes of somebody between platens, jaws, rolls and fire. The first half says where every corner of them goes: `bloom_mill/src/squash.rs`
// once more, line by line, and a test holds the two together (`bloom_mill/tests/twin.rs`). The second lays over them what a press leaves behind,
// which has been painted before it began (`bale.rs`). `NpcRig::press` (`bloom_godot/src/rig.rs`) fills in the numbers.

uniform mat4 press_room;                 // from their own space to the chamber's
uniform mat4 press_back;                 // and back
uniform vec3 press_half = vec3(9.0);     // half as large as they are when nothing has pressed them yet
uniform vec3 press_now = vec3(9.0);      // half the way between the walls
uniform vec3 press_shut = vec3(9.0);     // and when they have shut
uniform vec3 press_how = vec3(0.0, 0.0, -9.0); // how far they have been driven into the corners; how hot it is; up to which height they have run
uniform vec4 press_nip = vec4(0.0);      // jaws: at which height they are nearest, how much wider for every metre up, are there any, is what is through still there
uniform vec4 press_even[6];              // what gives way first
uniform vec4 press_wave[3];              // the waves that whatever is squeezed lies in

const float PRESS_NEAR = 1.2;
const float PRESS_BULGE = 0.18;
const float PRESS_OPEN = 5.0;
const float PRESS_SKIN = 0.030;
const float PRESS_REACH = 1.7;
const float PRESS_WAVE = 0.014;
const float PRESS_RUNS = 0.16;
const float PRESS_DEEP = 0.12;
const float PRESS_SPREADS = 0.85;
const float PRESS_SAGS = 0.16;

float press_packs(float p, float e, float h) {
	float a = abs(p);
	float b = max(e - (e - h) * PRESS_NEAR, 0.0);
	float to = (h >= e || a <= b) ? a : b + (a - b) * (h - b) / (e - b);
	return min(to, h) * sign(p);
}
vec3 press_packed(vec3 p, vec3 e, vec3 h) {
	return vec3(press_packs(p.x, e.x, h.x), press_packs(p.y, e.y, h.y), press_packs(p.z, e.z, h.z));
}
float press_evens(float p, int way) {
	float x = clamp((p * 0.5 + 0.5) * 7.0, 0.0, 6.999);
	int k = int(floor(x));
	float a = press_even[way * 2 + k / 4][k % 4];
	float b = press_even[way * 2 + (k + 1) / 4][(k + 1) % 4];
	return a + (b - a) * (x - float(k));
}
// Between walls that stand so far apart, and drive so hard.
vec3 press_shape(vec3 p, vec3 now, float fill) {
	vec3 h = now + vec3(1.0, 0.0, 1.0) * (press_nip.y * max(p.y - press_nip.x, 0.0) * press_nip.z);
	vec3 done = clamp((press_half - h) / max(press_half - press_shut, vec3(0.001)), vec3(0.0), vec3(1.0));
	vec3 even = vec3(press_evens(p.x / press_half.x, 0), press_evens(p.y / press_half.y, 1), press_evens(p.z / press_half.z, 2)) * press_half;
	p += (even - p) * done;
	vec3 from = press_half * (1.0 + (vec3(press_even[1].w, press_even[3].w, press_even[5].w) - 1.0) * done);
	vec3 t = max(1.0 - h / from, vec3(0.0));
	vec3 k = 1.0 + vec3(max(t.y, t.z), press_shut.y > PRESS_OPEN ? 0.0 : max(t.x, t.z), max(t.x, t.y)) * PRESS_BULGE;
	vec3 e = from * k;
	vec3 q = press_packed(p * k, e, h);
	vec3 far = abs(p * k - q);
	float hard = clamp((max(far.x, max(far.y, far.z)) - 0.004) * 8.0, 0.0, 1.0) * clamp((from.z - abs(p.z)) * 8.0, 0.12, 1.0);
	vec3 w = sin(vec3(dot(p, press_wave[0].xyz) + press_wave[0].w, dot(p, press_wave[1].xyz) + press_wave[1].w, dot(p, press_wave[2].xyz) + press_wave[2].w));
	q = press_packed((p + w * (PRESS_WAVE * hard)) * k, e, h);
	vec3 near = h / e;
	vec3 on = vec3(near.x < PRESS_REACH ? 1.0 : 0.0, near.y < PRESS_REACH ? 1.0 : 0.0, near.z < PRESS_REACH ? 1.0 : 0.0);
	q = clamp(q * (1.0 + (max(near, vec3(1.0)) - 1.0) * on * fill), -h, h);
	vec3 s = abs(q / h) * on;
	float m = max(max(s.x, max(s.y, s.z)), 0.001);
	vec3 r = h * on;
	float thin = min(PRESS_SKIN / max(max(r.x, max(r.y, r.z)), 0.001), 0.8);
	return q * (1.0 + on * (((1.0 - (1.0 - m) * thin) / m - 1.0) * fill));
}
// How high something stands that has run and was so high.
float press_pool(float y) {
	return PRESS_DEEP * (1.0 - exp(-y * PRESS_RUNS / PRESS_DEEP));
}
vec3 press_runs(vec3 q) {
	float lowest = -press_now.y;
	float line = press_how.z;
	if (line <= lowest) return q;
	float drop = sin(q.x * press_wave[0].x + q.z * press_wave[0].z + press_wave[0].w) * sin(q.x * press_wave[1].z - q.z * press_wave[1].x + press_wave[1].w);
	float over = q.y - line;
	float gone = line - lowest - press_pool(line - lowest);
	float soft = clamp(1.0 - over / PRESS_SAGS, 0.0, 1.0);
	float y = over < 0.0 ? lowest + press_pool(q.y - lowest) * (1.0 + 0.35 * drop) : q.y - gone;
	y -= 0.18 * soft * (1.0 - soft) * max(drop, 0.0) * min(gone * 8.0, 1.0);
	float run = clamp(-over * 5.0, 0.0, 1.0);
	float wide = 1.0 + PRESS_SPREADS * run * (0.75 + 0.25 * drop) + 0.10 * soft * (1.0 - run);
	return vec3(clamp(q.x * wide, -press_now.x, press_now.x), max(y, lowest), clamp(q.z * wide, -press_now.z, press_now.z));
}
vec3 press_inside(vec3 p) {
	return press_runs(press_shape(p, press_now, press_how.x));
}
// ---- so far the twin; from here on what one sees

uniform sampler2D press_veil : source_color, filter_nearest, repeat_disable; // what the press leaves: a colour, and how thickly it lies
uniform sampler2D press_when : filter_nearest, repeat_disable;               // and since when, of the last of the stroke
uniform vec4 press_tile[6];              // where each side is on that sheet, in shares of it: from the left, from above, across, down
uniform vec3 press_size = vec3(1.0);     // half as large as what comes out of it
uniform float press_face = 0.0;          // is this a face? Then only what lies thick covers it
uniform float press_torn = 0.0;          // rolls with teeth: what is through hangs down in ribbons so broad, metres

varying vec3 press_to;                   // where each corner will be in the end, in shares of that
varying vec3 press_at;                   // where it is, in the chamber
varying float press_warm;                // how near it is to running, 0 not at all .. 1

// Which side of the block looks out there, and where on the sheet that is.
vec2 press_place(vec3 s, out int side) {
	vec3 a = abs(s);
	vec2 q;
	if (press_tile[2].z <= 0.0 || (a.z >= a.x && a.z >= a.y)) {
		side = s.z > 0.0 ? 1 : 0;
		q = vec2(s.z > 0.0 ? s.x : -s.x, s.y) / (press_tile[2].z <= 0.0 ? 1.0 : a.z);
	} else if (a.x >= a.y) {
		side = s.x > 0.0 ? 3 : 2;
		q = vec2(s.x > 0.0 ? -s.z : s.z, s.y) / a.x;
	} else {
		side = s.y < 0.0 ? 5 : 4;
		q = vec2(-s.x, s.y < 0.0 ? -s.z : s.z) / a.y;
	}
	return press_tile[side].xy + clamp(vec2(q.x * 0.5 + 0.5, 0.5 - q.y * 0.5), vec2(0.001), vec2(0.999)) * press_tile[side].zw;
}
// What is laid over somebody at a place.
vec4 press_left(vec3 s) {
	int side;
	vec2 uv = press_place(s, side);
	vec4 v = textureLod(press_veil, uv, 0.0);
	v.a *= smoothstep(0.0, 0.10, press_how.x * 1.12 - textureLod(press_when, uv, 0.0).r);
	// (between rolls it is so only where they have been)
	if (press_nip.z > 0.5) v.a *= smoothstep(0.06, -0.01, press_at.y - press_nip.x);
	if (press_face > 0.5) v.a = step(0.93, v.a);
	return v;
}
// Is it through the jaws, where nobody sees it any more? Or where two ribbons part?
bool press_through(vec3 at) {
	if (press_nip.z < 0.5 || at.y > press_nip.x) return false;
	if (press_nip.w < 0.5) return true;
	return press_torn > 0.0 && abs(fract(at.x / press_torn) - 0.5) > 0.5 - min(0.004 + 0.03 * (press_nip.x - at.y), 0.012) / press_torn;
}
// Ribbons hang as they like, each for itself, and stir a little.
vec3 press_hangs(vec3 at) {
	float far = press_nip.x - at.y;
	if (press_torn <= 0.0 || press_nip.z < 0.5 || far <= 0.0) return at;
	float own = floor(at.x / press_torn), h = fract(sin(own * 91.7) * 437.5);
	float k = min(far * 2.0, 1.0);
	at.z += (sin(far * (5.0 + 5.0 * h) + h * 6.28 + TIME * 0.9) * 0.035 + (h - 0.5) * 0.10) * k;
	at.x += sin(far * (3.0 + 4.0 * h) + h * 21.0) * 0.012 * k;
	return at;
}
// What something glows like that is so hot, 0..1. (`bloom_mill/src/draw.rs` has the same.)
vec3 press_hot(float h) {
	float a = max(h - 0.25, 0.0), b = max(h - 0.60, 0.0);
	return vec3(h * h * 2.6, a * a * 2.6, b * b * 3.6);
}
// Scorched first, then black, then the glow comes through the crust.
void press_burns(inout vec3 c, inout vec3 shine, float crust) {
	float t = press_warm * press_how.y;
	c = mix(c, c * vec3(0.42, 0.24, 0.14), smoothstep(0.05, 0.40, press_warm));
	c = mix(c, vec3(0.020, 0.014, 0.011), smoothstep(0.35, 0.85, press_warm + 0.25 * crust - 0.12));
	shine += press_hot(clamp(t * (0.55 + 0.75 * crust), 0.0, 1.0)) * smoothstep(0.15, 0.7, t);
}
