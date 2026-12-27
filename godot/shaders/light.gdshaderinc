// The light that everything in the world stands in, and what the weather does to a surface. Blocks, people,
// beasts, carts, machines, chains and ropes all ask here, so that nobody is brighter than the wall behind them.
//   cell   lamp light rgb and sky light a, 0..1 for the levels 0..15 that the flood fill gives (world/light.rs)

global uniform vec3 sky_ambient;
global uniform vec4 weather;     // at the viewer: how wet, how much snow lies; season 0..4; how hard it rains
global uniform vec4 air;         // at the viewer: cloud overhead, dust or ash in the air, a flash of lightning, frost
global uniform vec4 wind;        // direction xy, strength, clock
global uniform vec3 sky_horizon;
global uniform vec3 sky_zenith;
global uniform vec4 sun_state;   // toward the sun or moon, and how strong it is
global uniform vec3 sun_colour;
global uniform vec4 cloud_state; // drift xy, slow change, height of the deck
global uniform float finery;     // 0 plain, 1 relief and sheen, 2 also puddles that mirror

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
float lamp_curve(float l) {
	return l / (3.4 - 2.4 * l);
}

// How much sun the clouds let through here: the same field the cloud decks are cut from, read where
// a line to the sun would meet them, so the shadow on a hill belongs to the cloud above it.
float under_clouds(vec3 w, float cover) {
	if (sun_state.y < 0.06) return 1.0;
	vec2 p = w.xz + sun_state.xz / max(sun_state.y, 0.22) * (cloud_state.w - w.y);
	vec2 q = (p - cloud_state.xy) / 210.0;
	float d = soft_noise(q + cloud_state.z * 0.10) * 0.52 + soft_noise(q * 2.3 - cloud_state.z * 0.16 + 9.0) * 0.30 + 0.09;
	float t = d - mix(0.74, 0.18, smoothstep(0.0, 0.95, cover));
	return 1.0 - 0.72 * smoothstep(-0.015, 0.075, t);
}

// Light that reaches a surface without the sun: open sky, sun thrown back by the ground, lamps, and a
// little for the eye. `m` is the way the texel leans, `n` the way the whole face does, `lamp_dir` where
// the lamps are (the face's own direction if nobody knows).
vec3 light_on(vec4 cell, vec3 m, vec3 n, vec3 lamp_dir, float ao, float cloud) {
	vec3 a = m * m;
	float face = a.x * 0.74 + a.z * 0.88 + a.y * (m.y > 0.0 ? 1.04 : 0.50);
	// (a wood is dim, but never a cellar: what comes through the leaves counts for more than its square)
	float s = mix(cell.a * cell.a, cell.a, 0.45);
	vec3 lamp = vec3(lamp_curve(cell.r), lamp_curve(cell.g), lamp_curve(cell.b));
	// the eye adapts: a lantern that fills a night street is a pale thing at noon
	lamp /= 1.0 + dot(sky_ambient, vec3(1.0)) * s * 2.4;
	float lean = max(dot(m, lamp_dir), 0.0) / max(dot(n, lamp_dir), 0.30);
	lamp *= (0.70 + 0.30 * face) * mix(1.0, lean, 0.75);
	vec3 thrown = sun_colour * sun_state.w * max(sun_state.y, 0.0) * (0.50 - 0.50 * m.y) * 0.15 * cloud;
	// corners keep more of their dark from the sky than from a lamp in the same room
	return sky_ambient * (s * 0.94 + 0.06 * cell.a) * face * ao * (0.58 + 0.42 * ao) + thrown * s * ao + lamp * 1.12 * ao + vec3(0.013, 0.015, 0.021) * face * ao;
}

// The same on something that is not a wall: lamps light it from their own side, and the far side
// keeps a little of what the room throws back. `from` points at them, as long as it is sure.
vec3 light_round(vec4 cell, vec3 n, vec3 from, float cloud) {
	vec3 all = light_on(cell, n, n, n, 1.0, cloud);
	float sure = min(length(from), 1.0);
	if (sure < 0.02) return all;
	vec3 lamp = vec3(lamp_curve(cell.r), lamp_curve(cell.g), lamp_curve(cell.b));
	float s = mix(cell.a * cell.a, cell.a, 0.45);
	lamp /= 1.0 + dot(sky_ambient, vec3(1.0)) * s * 2.4;
	float side = dot(n, from / max(length(from), 1e-4));
	return all + lamp * sure * (0.55 * max(side, 0.0) - 0.42 * max(-side, 0.0) - 0.06);
}

// What the weather leaves on something that is out in it: `on` is wet, snow, dust; `t` a texel's number
// that stays with the surface, so that flakes ride along with whoever wears them.
void lie_on(inout vec3 c, vec3 n, vec2 t, vec3 on) {
	if (on.x > 0.01) {
		c *= 1.0 - on.x * (0.20 + 0.16 * max(n.y, 0.0));
	}
	if (on.z > 0.01) {
		float g = hash12(t + 23.0) * 0.5 + hash12(floor(t / 3.0) + 29.0) * 0.5;
		if (g < on.z * (0.35 + 0.55 * max(n.y, 0.0))) c = mix(c, vec3(0.46, 0.34, 0.20), 0.55);
	}
	if (on.y > 0.01) {
		float up = smoothstep(0.10, 0.72, n.y);
		float g = hash12(t) * 0.45 + hash12(floor(t / 2.0) + 7.0) * 0.35 + hash12(floor(t / 5.0) + 3.0) * 0.20;
		if (g < on.y * (up * 1.05 + 0.05)) c = mix(vec3(0.82, 0.88, 0.97), vec3(0.98), hash12(t + 3.0));
	}
}
