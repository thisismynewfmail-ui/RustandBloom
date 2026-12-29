// The light that everything in the world stands in, and what the weather does to a surface. Blocks, people, beasts, carts,
// machines, chains and ropes all ask here, so that nobody is brighter than the wall behind them.
//   cell   lamp light rgb and sky light a, 0..1 for the levels 0..15 that the flood fill gives (world/light.rs)
//
// A surface has the colour it is painted in, and light on it: from the open sky, from lamps, from the sun. The first two are
// worked out at its corners and never for a single dot of the picture; the depth of a stone is in its painting.

global uniform vec3 sky_ambient;
global uniform vec4 weather;     // at the viewer: how wet, how much snow lies; season 0..4; how hard it rains
global uniform vec4 air;         // at the viewer: cloud overhead, dust or ash in the air, a flash of lightning, frost
global uniform vec4 wind;        // direction xy, strength, clock
global uniform vec3 sky_horizon;
global uniform vec3 sky_zenith;
global uniform vec4 sun_state;   // toward the sun or moon, and how strong it is
global uniform vec3 sun_colour;
global uniform vec4 cloud_state; // drift xy, one over the side of the picture below, height of the deck
global uniform sampler2D cloud_shade : filter_linear, repeat_disable; // how much sun comes through the clouds round the viewer
global uniform vec4 shade_at;    // where that picture begins, before the clouds have drifted
global uniform float finery;     // 0 plain, 1 good, 2 fine; 3 also mirrors in water
global uniform float shadow_far; // how far off things still have a shadow

#include "res://shaders/hearth.gdshaderinc"

float hash12(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

float soft_noise(vec2 p) {
	vec2 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash12(i), hash12(i + vec2(1.0, 0.0)), f.x), mix(hash12(i + vec2(0.0, 1.0)), hash12(i + vec2(1.0, 1.0)), f.x), f.y);
}

// Levels fall off by one a metre; the eye wants something nearer to what a lamp does.
vec3 lamp_light(vec3 l) {
	return l / (3.4 - 2.4 * l);
}

// How much sun the clouds let through here: read where a line to the sun would meet them, so the shadow on a hill belongs to
// the cloud above it.
float under_clouds(vec3 w) {
	float open_ = day_in(1.0, w); // (under the street, in a house of the works, there is neither)
	if (sun_state.y < 0.06 || open_ <= 0.0) return open_;
	vec2 p = w.xz + sun_state.xz / max(sun_state.y, 0.22) * (cloud_state.w - w.y);
	vec2 u = (p - cloud_state.xy - shade_at.xy) * cloud_state.z;
	// (beyond it, as much as there is of it on the whole)
	vec2 rim = min(u, 1.0 - u);
	return open_ * mix(shade_at.z, textureLod(cloud_shade, u, 0.0).r, smoothstep(0.0, 0.10, min(rim.x, rim.y)));
}

// Farther off than `shadow_far` nothing keeps the sun away any more, not even a roof. How much open sky there is over a place stands in
// for it, for a wall and for whoever leans against it alike: as much of the sun as that leaves.
float beyond(float sky, float off) {
	return mix(1.0, smoothstep(0.80, 0.99, sky), smoothstep(shadow_far * 0.75, shadow_far, off));
}

// Light that reaches a surface without the sun: open sky, sun thrown back by the ground, lamps, and a little for the eye.
vec3 light_on(vec4 cell, vec3 n, float ao) {
	vec3 a = n * n;
	float face = a.x * 0.74 + a.z * 0.87 + a.y * (n.y > 0.0 ? 1.0 : 0.52);
	// (a wood is dim, but never a cellar: what comes through the leaves counts for more than its square)
	float s = mix(cell.a * cell.a, cell.a, 0.40);
	// the eye adapts: a lantern that fills a night street is a pale thing at noon
	vec3 lamp = lamp_light(cell.rgb) * (0.74 + 0.26 * face) / (1.0 + dot(sky_ambient, vec3(1.0)) * s * 1.9);
	vec3 thrown = sun_colour * sun_state.w * max(sun_state.y, 0.0) * (0.055 - 0.055 * n.y);
	// corners keep more of their dark from the sky than from a lamp in the same room
	return ((sky_ambient * face * (0.50 + 0.50 * ao) + thrown) * s + lamp * 1.05 + vec3(0.0095, 0.0098, 0.0115) * face) * ao;
}

// The same on something that is not a wall: lamps light it from their own side, and the far side
// keeps a little of what the room throws back. `from` points at them, as long as it is sure.
vec3 light_round(vec4 cell, vec3 n, vec3 from) {
	vec3 all = light_on(cell, n, 1.0);
	float sure = min(length(from), 1.0);
	if (sure < 0.02) return all;
	float s = mix(cell.a * cell.a, cell.a, 0.40);
	vec3 lamp = lamp_light(cell.rgb) / (1.0 + dot(sky_ambient, vec3(1.0)) * s * 1.9);
	float side = dot(n, from / max(length(from), 1e-4));
	return all + lamp * sure * (0.50 * max(side, 0.0) - 0.40 * max(-side, 0.0) - 0.06);
}

// The same where there may be fires about that a whole hall answers to (`hearth.gdshaderinc`): theirs too, and from their side.
vec3 light_by(vec4 cell, vec3 n, vec3 from, vec3 w) {
	return light_round(kindled(cell, w), n, from) + fire_on(w, n);
}

// In a house of the works nobody's face is lost in the dark: what little there is comes from where one stands who looks at them (`view`: toward one's eyes, as far as they are), and no farther than a room goes.
vec3 before_one(vec3 n, vec3 view, vec3 w) {
	float far = length(view);
	if (works_dusk.y <= 0.0 || far > 15.0 || !by_the_fire(w)) return vec3(0.0);
	return mix(vec3(0.95, 0.92, 0.88), works_hue.rgb, 0.45) * (0.018 + 0.062 * max(dot(n, view) / max(far, 0.01), 0.0)) * (1.0 - smoothstep(6.0, 15.0, far));
}

// Colour that living things take from climate and season. Textures carry only value.
vec3 foliage(vec4 c, bool grass, float season) {
	// (roots go deeper than grass: a tree in dry country keeps its green)
	float t = c.r, r = grass ? c.g : max(c.g, 0.36);
	vec3 lush = mix(vec3(0.112, 0.262, 0.078), vec3(0.152, 0.335, 0.043), smoothstep(0.12, 0.62, t));
	vec3 dry = mix(vec3(0.235, 0.320, 0.062), vec3(0.460, 0.325, 0.080), smoothstep(0.38, 0.78, t));
	vec3 g = mix(dry, lush, smoothstep(0.18, 0.50, r));
	// spring 0, summer 1, autumn 2, winter 3
	float spring = max(0.0, 1.0 - min(abs(season), abs(season - 4.0)));
	float autumn = max(0.0, 1.0 - abs(season - 2.0));
	float winter = max(0.0, 1.0 - abs(season - 3.0));
	float mild = 1.0 - smoothstep(0.62, 0.86, t); // the far south hardly has seasons
	g = mix(g, g * vec3(0.98, 1.08, 0.88), spring * mild);
	g = mix(g, grass ? vec3(0.420, 0.330, 0.085) : vec3(0.620, 0.225, 0.034), autumn * mild * (grass ? 0.50 : 0.76));
	g = mix(g, grass ? vec3(0.330, 0.295, 0.140) : vec3(0.310, 0.235, 0.120), winter * mild * 0.58);
	// what blood waters
	g = mix(g, vec3(0.330, 0.062, 0.052), c.a);
	return grass ? g : g * vec3(0.80, 0.96, 1.0);
}

// What the weather leaves on something that is out in it: `on` is wet, snow, dust; `t` a texel's number
// that stays with the surface, so that flakes ride along with whoever wears them.
void lie_on(inout vec3 c, vec3 n, vec2 t, vec3 on) {
	if (on.x > 0.01) {
		c *= 1.0 - on.x * (0.20 + 0.16 * max(n.y, 0.0));
	}
	if (on.z > 0.01) {
		float g = hash12(t + 23.0) * 0.5 + hash12(floor(t / 3.0) + 29.0) * 0.5;
		if (g < on.z * (0.35 + 0.55 * max(n.y, 0.0))) c = mix(c, vec3(0.40, 0.28, 0.16), 0.55);
	}
	if (on.y > 0.01) {
		float up = smoothstep(0.10, 0.72, n.y);
		float g = hash12(t) * 0.45 + hash12(floor(t / 2.0) + 7.0) * 0.35 + hash12(floor(t / 5.0) + 3.0) * 0.20;
		if (g < on.y * (up * 1.05 + 0.05)) c = mix(vec3(0.70, 0.76, 0.86), vec3(0.86), hash12(t + 3.0));
	}
}
