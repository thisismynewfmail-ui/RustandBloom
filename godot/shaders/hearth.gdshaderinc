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
global uniform vec4 hearth_slab;  // x: how high that slab is; y: so many metres farther they are seen from beside the shaft; in a great hall besides: z how wet its floors are, w how high whatever flies there is thrown up just now by something that has come down
// A house over them (`Dusk` in `bloom_mill/src/hall.rs`; all nought: there is none, and it is lit as any other place is):
global uniform vec4 works_dusk;   // lamps that are blocks, in there: x how much of their flood counts, y how much sooner it is dark, z how much of it has the colour of the house; w what there is without any
global uniform vec4 works_hue;    // that colour; w: 1 in the black house
global uniform vec4 works_shaft;  // the smoke that stands in the shaft and is lit from below: x how much of that light there is at the bottom, just now; y after how many metres there is a third of it left; z how high the shaft goes; w how brightly the smoke shines, to the metre
global uniform vec4 works_hut;    // x, z of two corners: over the street only the hall round the shaft belongs to it
// One of the great houses is a single hall, and has more of all that (`great.rs`). All nought: it is a house in a town, or none.
global uniform vec4 hearth_e;     // four more fires, some of which are carried about
global uniform vec4 hearth_f;
global uniform vec4 hearth_g;
global uniform vec4 hearth_h;
global uniform vec4 hearth_far_too;
global uniform vec4 hearth_power_too;
global uniform vec4 works_bank;   // a bank of smoke half way up: from which height to which, how much of it to the metre; w: how much the smoke over the fires hides, to the metre
global uniform float works_clock; // seconds, for everything that flies, creeps and drifts in there: it stands still when the world does

// A furnace, near by and far off: the red carries farther.
const vec3 FIRE_NEAR = vec3(1.0, 0.50, 0.15);
const vec3 FIRE_AFAR = vec3(1.0, 0.33, 0.032);
// And in the black house, where they burn something else.
const vec3 BLOOD_NEAR = vec3(1.0, 0.27, 0.085);
const vec3 BLOOD_AFAR = vec3(0.94, 0.090, 0.024);
vec3 fire_hue(float far) {
	return mix(mix(FIRE_NEAR, FIRE_AFAR, far), mix(BLOOD_NEAR, BLOOD_AFAR, far), works_hue.w);
}

// What iron glows like as it cools, a step at a time: white, yellow, orange, red, a dull red, and then it only looks burnt. (`GLOWS` in `bloom_mill/src/fly.rs`)
const vec3 GLOWS[8] = vec3[8](vec3(0.05, 0.034, 0.030), vec3(0.17, 0.016, 0.006), vec3(0.55, 0.036, 0.005), vec3(1.20, 0.105, 0.008), vec3(1.85, 0.235, 0.016), vec3(2.35, 0.43, 0.038), vec3(2.75, 0.74, 0.115), vec3(3.10, 1.55, 0.58));
vec3 glow_of(float h) {
	return h > 1.04 ? vec3(1.4, 2.1, 3.64) : GLOWS[clamp(int(h * 8.0), 0, 7)];
}

bool by_the_fire(vec3 w) {
	if (hearth_far.x <= 0.0) return false;
	// (its walls belong to it)
	if (all(greaterThan(w, hearth_lo.xyz - 0.3)) && all(lessThan(w, hearth_hi.xyz + 0.3))) return true;
	return w.y >= hearth_hi.y && w.y < works_shaft.z && all(greaterThan(w.xz, works_hut.xy)) && all(lessThan(w.xz, works_hut.zw));
}

// They burn at the bottom of a house with floors: how much of them there is to be seen from here. (Only the game has that; a picture of one machine has no floors.)
float from_below(vec3 w) {
	if (w.y < hearth_slab.x) return 1.0;
	vec2 off = max(max(hearth_shaft.xy - w.xz, w.xz - hearth_shaft.zw), vec2(0.0));
	return 1.0 - smoothstep(0.0, 4.5 + hearth_slab.y, length(off));
}

// The light out of the shaft: smoke that is lit from below, floor by floor less and redder, and throws it on whatever is turned that way. So the undersides of things have it, and ceilings, and whoever
// stands at a rail under the chin; what one walks on has not. (Floors are seven metres apart, and what is in the shaft over one's own floor is hidden by its edge the more the lower one is.)
vec3 shaft_on(vec3 w, vec3 n) {
	float up = w.y - hearth_slab.x;
	if (works_shaft.x <= 0.0 || up < -3.0) return vec3(0.0);
	vec2 at = clamp(w.xz, hearth_shaft.xy + 1.0, hearth_shaft.zw - 1.0);
	float d = distance(at, w.xz);
	vec2 from = mix(at, (hearth_shaft.xy + hearth_shaft.zw) * 0.5, 0.45) - w.xz;
	float side = dot(n, normalize(vec3(from.x, -(2.6 + 0.45 * d), from.y)));
	float low = fract((up - 0.5) / 7.0) * 7.0;
	float hides = mix(1.0, 0.30 + 0.70 * smoothstep(0.4, 5.6, low), smoothstep(0.6, 2.6, d));
	float much = works_shaft.x * exp(-max(up, 0.0) / works_shaft.y) * smoothstep(-3.0, 1.0, up) / (1.0 + 0.22 * d + 0.045 * d * d) * hides;
	return much * (max(side, 0.0) * 0.90 + 0.10 * (1.0 + min(side, 0.0))) * fire_hue(clamp(0.30 + 0.5 * up / works_shaft.y, 0.0, 1.0));
}

// The flood of a cell, as much of it as there is just now. (Only what is warm wavers; a cold lamp beside it does not.)
vec3 kindle(vec3 l, vec3 w) {
	if (!by_the_fire(w)) return l;
	vec4 d = vec4(distance(w, hearth_a.xyz), distance(w, hearth_b.xyz), distance(w, hearth_c.xyz), distance(w, hearth_d.xyz));
	vec4 far = max(hearth_far, vec4(0.01));
	vec4 k = (1.0 - smoothstep(far * 0.25, far * 0.60, d)) * from_below(w);
	vec4 g = 1.0 + (vec4(hearth_a.w, hearth_b.w, hearth_c.w, hearth_d.w) - 1.0) * k;
	if (hearth_far_too.x > 0.0) {
		d = vec4(distance(w, hearth_e.xyz), distance(w, hearth_f.xyz), distance(w, hearth_g.xyz), distance(w, hearth_h.xyz));
		far = max(hearth_far_too, vec4(0.01));
		g *= 1.0 + (vec4(hearth_e.w, hearth_f.w, hearth_g.w, hearth_h.w) - 1.0) * (1.0 - smoothstep(far * 0.25, far * 0.60, d)) * from_below(w);
	}
	l = min(l * (1.0 + (g.x * g.y * g.z * g.w - 1.0) * clamp((l.r - l.b) * 3.0, 0.0, 1.0)), vec3(1.2));
	if (works_dusk.y <= 0.0) return l;
	// (in a house of the works a lamp lights what is under it, and not the whole floor; and it has been burning in that air for a long time)
	float much = max(l.r, max(l.g, l.b));
	return mix(l / max(much, 1e-3), works_hue.rgb, works_dusk.z) * pow(much, works_dusk.y) * works_dusk.x + works_hue.rgb * works_dusk.w;
}

// How much of the day there is at some place, out of as much as the flood says: under the street, in a house of the works, none; and through the hole in its hall a little for the first few steps.
float day_in(float sky, vec3 w) {
	if (works_dusk.y <= 0.0 || w.y > hearth_hi.y + 1.0 || any(lessThan(w.xz, hearth_lo.xz - 1.2)) || any(greaterThan(w.xz, hearth_hi.xz + 1.2))) return sky;
	return sky * smoothstep(hearth_hi.y - 2.5, hearth_hi.y + 1.0, w.y);
}
// Lamps and day together, as they are there just now.
vec4 kindled(vec4 cell, vec3 w) {
	return vec4(kindle(cell.rgb, w), day_in(cell.a, w));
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
	float all_ = dot(much, vec4(1.0)), red = dot(much, min(q * 1.6, vec4(1.0)));
	if (hearth_far_too.x > 0.0) {
		a = hearth_e.xyz - w; b = hearth_f.xyz - w; c = hearth_g.xyz - w; d = hearth_h.xyz - w;
		r = sqrt(vec4(dot(a, a), dot(b, b), dot(c, c), dot(d, d)));
		side = vec4(dot(n, a), dot(n, b), dot(n, c), dot(n, d)) / max(r, vec4(0.05));
		q = r / max(hearth_far_too, vec4(0.01));
		k = max(1.0 - q, vec4(0.0));
		much = hearth_power_too * vec4(hearth_e.w, hearth_f.w, hearth_g.w, hearth_h.w) * k * k / (0.35 + 0.16 * r) * (max(side, vec4(0.0)) * 0.88 + 0.12 * (1.0 + min(side, vec4(0.0)))) * from_below(w);
		all_ += dot(much, vec4(1.0));
		red += dot(much, min(q * 1.6, vec4(1.0)));
	}
	return all_ * fire_hue(red / max(all_, 1e-5)) + shaft_on(w, n);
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
	float all_ = dot(s, vec4(1.0));
	if (hearth_far_too.x > 0.0) {
		a = hearth_e.xyz - w; b = hearth_f.xyz - w; c = hearth_g.xyz - w; d = hearth_h.xyz - w;
		r = sqrt(vec4(dot(a, a), dot(b, b), dot(c, c), dot(d, d)));
		s = pow(max(vec4(dot(back, a), dot(back, b), dot(back, c), dot(back, d)) / max(r, vec4(0.05)), vec4(0.0)), vec4(10.0 + 34.0 * polish));
		all_ += dot(floor(s * 3.0 + 0.9 * grain) / 3.0 * max(1.0 - r / max(hearth_far_too, vec4(0.01)), vec4(0.0)) * hearth_power_too, vec4(hearth_e.w, hearth_f.w, hearth_g.w, hearth_h.w));
	}
	return all_ * from_below(w) * polish * polish * 1.1 * fire_hue(0.3);
}
