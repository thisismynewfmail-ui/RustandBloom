// Shared by the solid, cutout and transparent block materials.
// COLOR   lamp light rgb, sky light a (0..1 = level 0..15)
// CUSTOM0 texture layer low byte, high byte, flags, occlusion
// CUSTOM1 dye

uniform sampler2DArray tiles : source_color, filter_nearest_mipmap, repeat_enable;
uniform sampler2DArray relief : filter_nearest_mipmap, repeat_enable; // tilt xy, roughness, metal
uniform sampler2D climate : filter_linear, repeat_disable; // temperature, rain, biome, blight
uniform sampler2D ground_state : filter_linear, repeat_disable; // snow, wet, cloud, rain
uniform float map_size = 32768.0;
uniform float shadow_far = 150.0;
// feet that part the grass: xyz position, w radius
uniform vec4 walkers[12];

#ifdef LOOSE
// things that move carry their light with them
instance uniform vec4 cell_light = vec4(0.0, 0.0, 0.0, 1.0);
instance uniform vec2 inset = vec2(1.0, 0.0);
#endif
#include "res://shaders/lid.gdshaderinc"
global uniform vec3 sky_ambient;
global uniform vec4 weather;  // wetness, snow cover, season 0..4, rain intensity
global uniform vec4 wind;     // direction xy, strength, clock
global uniform vec3 sky_horizon;
global uniform vec3 sky_zenith;
global uniform vec4 sun_state;   // toward the sun or moon, and how strong it is
global uniform vec3 sun_colour;
global uniform vec4 cloud_state; // drift xy, slow change, height of the deck
global uniform float finery;     // 0 plain, 1 relief and sheen, 2 also puddles that mirror

const int GLOW = 1;
const int GRASS = 2;
const int LEAF = 4;
const int WATER = 8;
const int SWAY = 16;
const int MODEL = 32;
const int CROWN = 64;
const int SHUFFLE = 128;

varying flat int layer;
varying flat int flags;
varying float ao;
varying vec3 dye;
varying vec4 cell;
varying vec3 wpos;
varying vec3 wnrm;
varying vec3 leaf_tint;
varying float far_sun;
varying vec3 ground_now; // snow, wet, cloud over this spot
// worked out in fragment(), wanted again in light()
varying float metal_now;
varying float cloud_now;

float hash12(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

// Colour that living things take from climate and season. Textures carry only value.
vec3 foliage(vec4 c, bool grass, float season) {
	// (roots go deeper than grass: a tree in dry country keeps its green)
	float t = c.r, r = grass ? c.g : max(c.g, 0.36);
	vec3 lush = mix(vec3(0.18, 0.36, 0.19), vec3(0.25, 0.42, 0.10), smoothstep(0.12, 0.62, t));
	vec3 dry = mix(vec3(0.29, 0.43, 0.13), vec3(0.62, 0.48, 0.15), smoothstep(0.38, 0.78, t));
	vec3 g = mix(dry, lush, smoothstep(0.18, 0.50, r));
	// spring 0, summer 1, autumn 2, winter 3
	float spring = max(0.0, 1.0 - min(abs(season), abs(season - 4.0)));
	float autumn = max(0.0, 1.0 - abs(season - 2.0));
	float winter = max(0.0, 1.0 - abs(season - 3.0));
	float mild = 1.0 - smoothstep(0.62, 0.86, t); // the far south hardly has seasons
	g = mix(g, g * vec3(0.98, 1.12, 0.86), spring * mild);
	g = mix(g, grass ? vec3(0.56, 0.47, 0.16) : vec3(0.76, 0.33, 0.07), autumn * mild * (grass ? 0.55 : 0.78));
	g = mix(g, grass ? vec3(0.44, 0.42, 0.26) : vec3(0.42, 0.34, 0.21), winter * mild * 0.62);
	return mix(g, vec3(0.42, 0.13, 0.12), c.a);
}

void vertex() {
	layer = int(CUSTOM0.x * 255.0 + 0.5) + int(CUSTOM0.y * 255.0 + 0.5) * 256;
	flags = int(CUSTOM0.z * 255.0 + 0.5);
	ao = CUSTOM0.w;
	dye = pow(CUSTOM1.rgb, vec3(2.2));
#ifdef LOOSE
	cell = cell_light;
#else
	cell = COLOR;
#endif
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	leaf_tint = vec3(1.0);
	if ((flags & (GRASS | LEAF)) != 0) {
		vec4 c = textureLod(climate, w.xz / map_size, 0.0);
		leaf_tint = foliage(c, (flags & GRASS) != 0, weather.z);
	}
	if ((flags & (SWAY | CROWN)) != 0) {
		float k = (flags & CROWN) != 0 ? 0.35 : 1.0;
		float t = wind.w;
		float gust = 0.55 + 0.45 * sin(t * 0.7 + dot(w.xz, wind.xy) * 0.07);
		float s = sin(t * 2.1 + w.x * 0.9 + w.z * 0.7 + w.y * 0.4) * 0.5 + sin(t * 3.7 + w.x * 1.7 - w.z * 1.3) * 0.25;
		vec2 push = wind.xy * (0.25 + s) * wind.z * gust * 0.22 * k;
		if (k > 0.9) {
			for (int i = 0; i < 12; i++) {
				vec4 f = walkers[i];
				if (f.w <= 0.0) continue;
				vec3 d = w - f.xyz;
				float l = length(d.xz);
				if (l < f.w && abs(d.y) < 2.0) push += d.xz / max(l, 0.05) * (f.w - l) * 0.75;
			}
		}
		w.xz += push;
		w.y -= dot(push, push) * 0.6;
		VERTEX = w - MODEL_MATRIX[3].xyz; // sections are only ever translated
	}
	vec4 gs = textureLod(ground_state, w.xz / map_size, 0.0);
	ground_now = vec3(max(gs.r, weather.y), max(gs.g, weather.x), gs.b);
	wpos = w;
	wnrm = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	float dist = length((VIEW_MATRIX * vec4(w, 1.0)).xyz);
	far_sun = mix(1.0, smoothstep(0.80, 0.99, COLOR.a), smoothstep(shadow_far * 0.75, shadow_far, dist));
#ifdef LOOSE
	POSITION = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	POSITION.xy *= inset.x;
	POSITION.z = mix(POSITION.z, POSITION.w, inset.y);
#endif
}

// Texture alpha sorts texels: 200 takes the climate tint, 245 shines by itself.
float shines(float a) {
	return step(abs(a - 0.9608), 0.004);
}

// Whether the texel at `at` does. Between two of the smaller copies of a texture any value may
// turn up, that one too, so what seems to shine is looked up in the picture at its full size.
float lit_texel(float a, vec3 at) {
	return shines(a) > 0.5 ? shines(textureLod(tiles, at, 0.0).a) : 0.0;
}

float lamp_curve(float l) {
	return l / (3.4 - 2.4 * l);
}

float soft_noise(vec2 p) {
	vec2 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash12(i), hash12(i + vec2(1.0, 0.0)), f.x), mix(hash12(i + vec2(0.0, 1.0)), hash12(i + vec2(1.0, 1.0)), f.x), f.y);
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

// What one looks at: colour, and what the surface is like. Neighbouring blocks of earth and rock
// start somewhere else in the same picture, so that no pattern runs across a hillside.
struct Skin {
	vec4 tex;
	vec2 at;     // where in the picture that is
	vec3 n;      // tilted by the relief
	float rough;
	float metal;
	vec3 lamp_dir;
};

Skin skin(vec2 uv, vec3 n) {
	Skin k;
	vec2 dx = dFdx(uv), dy = dFdy(uv);
	vec2 q = uv;
	if ((flags & SHUFFLE) != 0) {
		vec3 c = floor(wpos - n * 0.5);
		vec2 h = vec2(hash12(c.xz + c.y * 17.0), hash12(c.zx + c.y * 31.0 + 5.0));
		q += floor(h * 32.0) / 32.0 * vec2(1.0, (flags & GRASS) != 0 && abs(n.y) < 0.5 ? 0.0 : 1.0);
	}
	k.tex = textureGrad(tiles, vec3(q, float(layer)), dx, dy);
	k.at = q;
	k.n = n;
	k.rough = 0.95;
	k.metal = 0.0;
	k.lamp_dir = n;
	if (finery > 0.5) {
		vec4 r = textureGrad(relief, vec3(q, float(layer)), dx, dy);
		vec3 px = dFdx(wpos), py = dFdy(wpos);
		float det = dx.x * dy.y - dy.x * dx.y;
		if (abs(det) > 1e-12) {
			vec3 t = (px * dy.y - py * dx.y) / det;
			vec3 b = (py * dx.x - px * dy.x) / det;
			t /= max(length(t), 1e-5);
			b /= max(length(b), 1e-5);
			vec2 e = (r.xy * 255.0 - 128.0) / 127.0;
			k.n = normalize(n + t * e.x + b * e.y);
			// lamps leave no direction behind, only a slope of light across the wall: up it lies the lamp
			float l = dot(cell.rgb, vec3(0.34));
			float lx = dFdx(l), ly = dFdy(l);
			vec3 g = t * (lx * dy.y - ly * dx.y) / det + b * (ly * dx.x - lx * dy.x) / det;
			k.lamp_dir = normalize(g * 17.0 + n * 0.75);
		}
		k.rough = r.z;
		k.metal = r.w;
	}
	return k;
}

// Light that reaches here without the sun: open sky, sun thrown back by the ground, lamps, and a
// little for the eye. `m` is the way the texel leans, `n` the way the wall does.
vec3 light_around(vec3 m, vec3 n, vec3 lamp_dir) {
	vec3 a = m * m;
	float face = a.x * 0.74 + a.z * 0.88 + a.y * (m.y > 0.0 ? 1.04 : 0.50);
	// (a wood is dim, but never a cellar: what comes through the leaves counts for more than its square)
	float s = mix(cell.a * cell.a, cell.a, 0.45);
	vec3 lamp = vec3(lamp_curve(cell.r), lamp_curve(cell.g), lamp_curve(cell.b));
	// the eye adapts: a lantern that fills a night street is a pale thing at noon
	lamp /= 1.0 + dot(sky_ambient, vec3(1.0)) * s * 2.4;
	float lean = max(dot(m, lamp_dir), 0.0) / max(dot(n, lamp_dir), 0.30);
	lamp *= (0.70 + 0.30 * face) * mix(1.0, lean, 0.75);
	vec3 thrown = sun_colour * sun_state.w * max(sun_state.y, 0.0) * (0.50 - 0.50 * m.y) * 0.15 * cloud_now;
	// corners keep more of their dark from the sky than from a lamp in the same room
	return sky_ambient * (s * 0.94 + 0.06 * cell.a) * face * ao * (0.58 + 0.42 * ao) + thrown * s * ao + lamp * 1.12 * ao + vec3(0.013, 0.015, 0.021) * face * ao;
}
vec3 room_light(vec3 n) {
	return light_around(n, n, n);
}

// The sky, or the lamps of a room, seen in whatever is smooth.
vec3 sheen(vec3 m, vec3 view, float rough, float metal, vec3 c, vec3 lamp_dir) {
	float gloss = 1.0 - rough;
	if (gloss < 0.12) return vec3(0.0);
	vec3 r = reflect(-view, m);
	float f = pow(1.0 - clamp(dot(m, view), 0.0, 1.0), 4.0);
	vec3 up = mix(sky_horizon, sky_zenith, smoothstep(0.0, 0.65, r.y));
	vec3 env = mix(sky_ambient * 0.25, up, smoothstep(-0.12, 0.10, r.y)) * cell.a * cell.a;
	vec3 lamp = vec3(lamp_curve(cell.r), lamp_curve(cell.g), lamp_curve(cell.b));
	float hot = pow(max(dot(r, lamp_dir), 0.0), mix(4.0, 40.0, gloss));
	env += lamp * (0.10 + 1.5 * hot);
	vec3 tone = mix(vec3(0.045 + 0.55 * f), c * (0.75 + 0.25 * f) + 0.20 * f, metal);
	return env * tone * gloss * gloss * ao;
}

// Rain darkens and gathers, snow settles texel by texel.
void settle(inout vec3 c, inout Skin k, vec3 n) {
	float open_sky = smoothstep(0.86, 0.98, cell.a);
	float wet = ground_now.y * open_sky;
	if (wet > 0.01) {
		c *= 1.0 - 0.36 * wet * k.rough;
		k.rough = mix(k.rough, 0.34 + 0.3 * k.rough, wet * (0.35 + 0.65 * max(n.y, 0.0)));
		if (finery > 1.5 && n.y > 0.5 && (flags & (GRASS | LEAF)) == 0) {
			// it stands in the low places, and the drops ring in it
			vec2 t = floor(wpos.xz * 16.0) / 16.0;
			float low = soft_noise(t * 0.33) * 0.62 + soft_noise(t * 1.1 + 7.0) * 0.38;
			float pool = smoothstep(0.0, 0.05, low - mix(0.92, 0.50, wet));
			if (pool > 0.0) {
				c *= mix(1.0, 0.58, pool);
				k.rough = mix(k.rough, 0.04, pool);
				k.metal *= 1.0 - pool;
				vec3 calm = n;
				if (weather.w > 0.04) {
					vec2 id = floor(wpos.xz * 1.6);
					vec2 at = (id + 0.2 + 0.6 * vec2(hash12(id), hash12(id + 9.0))) / 1.6;
					float age = fract(TIME * 1.1 + hash12(id + 3.0));
					vec2 d = wpos.xz - at;
					float ring = 1.0 - smoothstep(0.0, 0.035, abs(length(d) - age * 0.30));
					calm = normalize(n + vec3(d.x, 0.0, d.y) * ring * (1.0 - age) * 3.0 * weather.w);
				}
				k.n = normalize(mix(k.n, calm, pool));
			}
		}
	}
	if (n.y > 0.5 && ground_now.x > 0.001) {
		vec2 t = floor(wpos.xz * 32.0);
		float grain = hash12(t) * 0.38 + hash12(floor(t / 3.0) + 7.0) * 0.30 + soft_noise(wpos.xz * 0.9) * 0.32;
		if (grain < ground_now.x * 1.15 * open_sky) {
			// it glitters where the sun finds a crystal
			c = mix(vec3(0.84, 0.90, 0.985), vec3(1.0), hash12(t + 3.0) * 0.7 + 0.3 * soft_noise(wpos.xz * 2.0)) * 0.97;
			k.rough = hash12(t + 11.0) > 0.985 ? 0.25 : 0.92;
			k.metal = 0.0;
			k.n = normalize(n + 0.10 * vec3(hash12(t + 5.0) - 0.5, 0.0, hash12(t + 17.0) - 0.5));
		}
	}
}
