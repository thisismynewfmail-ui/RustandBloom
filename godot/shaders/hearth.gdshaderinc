// The fires of a works, that everything in the hall answers to: walls, floors, people, machines. Lamps and fires that are blocks flood their light from cell to
// cell, and that never moves; these four waver, blaze up when something is poured, and sink when a door shuts. What the flood has brought from them wavers with
// them (`kindle`), and besides they light whatever looks at them (`fire_on`). `bloom_mill/src/hall.rs` has the same, word for word: a picture made there is lit as
// it is here. Who says where they are: `mill_air.rs`.

global uniform vec4 hearth_a;     // where, and how much of its light there is just now: 1 as the hall was flooded with
global uniform vec4 hearth_b;
global uniform vec4 hearth_c;
global uniform vec4 hearth_d;
global uniform vec4 hearth_far;   // how far each is felt; all nought: there are none, and nobody asks any further
global uniform vec4 hearth_power; // 1 a furnace mouth that a man could walk into
global uniform vec4 hearth_lo;    // the corners of the hall they are in: outside of it nobody knows of them. w: how much of the first one's light a real lamp gives, with shadows
global uniform vec4 hearth_hi;    // w: how much soot there is in the air, to the metre
global uniform vec4 hearth_shaft; // x, z of two corners: over the slab only whoever stands in the shaft sees the fires, and a few metres round it less and less
global uniform vec4 hearth_slab;  // x: how high that slab is
global uniform float works_clock; // seconds, for everything that flies, creeps and drifts in there: it stands still when the world does

// A furnace, near by and far off: the red carries farther.
const vec3 FIRE_NEAR = vec3(1.0, 0.50, 0.15);
const vec3 FIRE_AFAR = vec3(1.0, 0.33, 0.032);

// What iron glows like as it cools, a step at a time: white, yellow, orange, red, a dull red, and then it only looks burnt. (`GLOWS` in `bloom_mill/src/fly.rs`)
const vec3 GLOWS[8] = vec3[8](vec3(0.05, 0.034, 0.030), vec3(0.17, 0.016, 0.006), vec3(0.55, 0.036, 0.005), vec3(1.20, 0.105, 0.008), vec3(1.85, 0.235, 0.016), vec3(2.35, 0.43, 0.038), vec3(2.75, 0.74, 0.115), vec3(3.10, 1.55, 0.58));
vec3 glow_of(float h) {
	return h > 1.04 ? vec3(1.4, 2.1, 3.64) : GLOWS[clamp(int(h * 8.0), 0, 7)];
}

bool by_the_fire(vec3 w) {
	// (its walls belong to it)
	return hearth_far.x > 0.0 && all(greaterThan(w, hearth_lo.xyz - 0.3)) && all(lessThan(w, hearth_hi.xyz + 0.3));
}

// They burn at the bottom of a house with floors: how much of them there is to be seen from here. (Only the game has that; a picture of one machine has no floors.)
float from_below(vec3 w) {
	if (w.y < hearth_slab.x) return 1.0;
	vec2 off = max(max(hearth_shaft.xy - w.xz, w.xz - hearth_shaft.zw), vec2(0.0));
	return 1.0 - smoothstep(0.0, 4.5, length(off));
}

// The flood of a cell, as much of it as there is just now. (Only what is warm wavers; a cold lamp beside it does not.)
vec3 kindle(vec3 l, vec3 w) {
	if (!by_the_fire(w)) return l;
	vec4 d = vec4(distance(w, hearth_a.xyz), distance(w, hearth_b.xyz), distance(w, hearth_c.xyz), distance(w, hearth_d.xyz));
	vec4 far = max(hearth_far, vec4(0.01));
	vec4 k = (1.0 - smoothstep(far * 0.25, far * 0.60, d)) * from_below(w);
	vec4 g = 1.0 + (vec4(hearth_a.w, hearth_b.w, hearth_c.w, hearth_d.w) - 1.0) * k;
	return min(l * (1.0 + (g.x * g.y * g.z * g.w - 1.0) * clamp((l.r - l.b) * 3.0, 0.0, 1.0)), vec3(1.2));
}

// What they throw on a face that looks that way: more on whatever is turned to them, and a little round the corner.
vec3 fire_on(vec3 w, vec3 n) {
	if (!by_the_fire(w)) return vec3(0.0);
	vec3 a = hearth_a.xyz - w, b = hearth_b.xyz - w, c = hearth_c.xyz - w, d = hearth_d.xyz - w;
	vec4 r = sqrt(vec4(dot(a, a), dot(b, b), dot(c, c), dot(d, d)));
	vec4 side = vec4(dot(n, a), dot(n, b), dot(n, c), dot(n, d)) / max(r, vec4(0.05));
	vec4 q = r / max(hearth_far, vec4(0.01));
	vec4 k = max(1.0 - q, vec4(0.0));
	vec4 much = hearth_power * vec4(hearth_a.w, hearth_b.w, hearth_c.w, hearth_d.w) * k * k / (0.35 + 0.16 * r) * (max(side, vec4(0.0)) * 0.88 + 0.12 * (1.0 + min(side, vec4(0.0))));
	much *= from_below(w);
	much.x *= 1.0 - hearth_lo.w;
	float all_ = dot(much, vec4(1.0));
	return all_ * mix(FIRE_NEAR, FIRE_AFAR, dot(much, min(q * 1.6, vec4(1.0))) / max(all_, 1e-5));
}

// The glint of them on something polished (0..1), for whoever looks along `look`: in three steps, as everything here is painted, and which step a square of the paint
// takes is a matter of how it lies (`grain`, 0..1, one to a square): or there would be a ring on every floor.
vec3 glint(vec3 w, vec3 n, vec3 look, float polish, float grain) {
	if (polish < 0.3 || !by_the_fire(w)) return vec3(0.0);
	vec3 back = look - n * 2.0 * dot(look, n);
	vec3 a = hearth_a.xyz - w, b = hearth_b.xyz - w, c = hearth_c.xyz - w, d = hearth_d.xyz - w;
	vec4 r = sqrt(vec4(dot(a, a), dot(b, b), dot(c, c), dot(d, d)));
	vec4 s = pow(max(vec4(dot(back, a), dot(back, b), dot(back, c), dot(back, d)) / max(r, vec4(0.05)), vec4(0.0)), vec4(10.0 + 34.0 * polish));
	s = floor(s * 3.0 + 0.9 * grain) / 3.0 * max(1.0 - r / max(hearth_far, vec4(0.01)), vec4(0.0)) * hearth_power * vec4(hearth_a.w, hearth_b.w, hearth_c.w, hearth_d.w);
	return dot(s, vec4(from_below(w))) * polish * polish * 1.1 * mix(FIRE_NEAR, FIRE_AFAR, 0.3);
}
