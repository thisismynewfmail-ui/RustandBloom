// Shared by the solid, cutout and transparent block materials.
// COLOR   lamp light rgb, sky light a (0..1 = level 0..15)
// CUSTOM0 texture layer low byte, high byte, flags, occlusion
// CUSTOM1 dye, and marks: what else there is to know of the picture (`tex::marks`)

uniform sampler2DArray tiles : source_color, filter_nearest_mipmap, repeat_enable;
uniform sampler2DArray relief : filter_nearest_mipmap, repeat_enable; // tilt xy, roughness, metal
uniform sampler2D climate : filter_linear, repeat_disable; // temperature, rain, biome, blight
uniform sampler2D ground_state : filter_linear, repeat_disable; // snow, wet, cloud, rain
uniform float map_size = 32768.0;
uniform float shadow_far = 150.0;
// feet that part the grass: xyz position, w radius
uniform vec4 walkers[12];

#ifdef LOOSE
// things that move carry their light with them, and what has fallen on them
instance uniform vec4 cell_light = vec4(0.0, 0.0, 0.0, 1.0);
instance uniform vec4 lamp_from = vec4(0.0, 0.0, 0.0, 1.0); // toward the lamps; is the sun on it
instance uniform vec4 weathered = vec4(0.0);                // wet, snow, dust
instance uniform vec2 inset = vec2(1.0, 0.0);
#endif
// where feet and wheels have been, eight texels to the metre, going round every 64 metres
uniform sampler2D tread : filter_linear, repeat_enable, hint_default_black;
#include "res://shaders/light.gdshaderinc"
#include "res://shaders/lid.gdshaderinc"

const int GLOW = 1;
const int GRASS = 2;
const int LEAF = 4;
const int WATER = 8;
const int SWAY = 16;
const int MODEL = 32;
const int CROWN = 64;
const int SHUFFLE = 128;
// marks
const int SPARK = 1;    // some of its texels shine
const int TREAD = 2;    // feet leave their mark in it
const int SNOWY = 4;
const int FLAME = 8;
const int MOLTEN = 16;
const int ROOFING = 32;
const int OUTSIDE = 128; // nothing between it and the sky

varying flat int layer;
varying flat int flags;
varying flat int marks;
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

// Colour that living things take from climate and season. Textures carry only value.
vec3 foliage(vec4 c, bool grass, float season) {
	// (roots go deeper than grass: a tree in dry country keeps its green)
	float t = c.r, r = grass ? c.g : max(c.g, 0.36);
	vec3 lush = mix(vec3(0.18, 0.36, 0.19), vec3(0.215, 0.40, 0.10), smoothstep(0.12, 0.62, t));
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
	marks = int(CUSTOM1.a * 255.0 + 0.5);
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
	ground_now = gs.rgb;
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

// Texture alpha sorts texels: 200 takes the climate tint, 245 shines by itself. (Asked of the picture at
// its full size: between two smaller ones any alpha may come out, and dry grass caught fire at night.)
float shines(vec2 uv) {
	if ((marks & SPARK) == 0) return 0.0;
	return step(abs(textureLod(tiles, vec3(uv, float(layer)), 0.0).a - 0.9608), 0.004);
}

// What one looks at: colour, and what the surface is like. Neighbouring blocks of earth and rock
// start somewhere else in the same picture, so that no pattern runs across a hillside.
struct Skin {
	vec4 tex;
	vec3 n;      // tilted by the relief
	float rough;
	float metal;
	vec3 lamp_dir;
	float shine;
};

// `at` is the place seen from the eye and `out_of` turns it back into the world: thirty kilometres from the
// corner of the map a place in the world is only known to two millimetres, and close to a wall its slope
// from pixel to pixel would be nothing but noise.
Skin skin(vec2 uv, vec3 n, vec3 at, mat3 out_of) {
	Skin k;
	vec2 dx = dFdx(uv), dy = dFdy(uv);
	vec2 q = uv;
	if ((flags & SHUFFLE) != 0) {
		vec3 c = floor(wpos - n * 0.5);
		vec2 h = vec2(hash12(c.xz + c.y * 17.0), hash12(c.zx + c.y * 31.0 + 5.0));
		q += floor(h * 32.0) / 32.0 * vec2(1.0, (flags & GRASS) != 0 && abs(n.y) < 0.5 ? 0.0 : 1.0);
	}
	if ((marks & FLAME) != 0) {
		// tongues: every row of texels leans its own way, the higher the farther, twelve times a second
		vec2 t = floor(vec2(fract(q.x), clamp(q.y, 0.0, 0.999)) * 32.0);
		float tick = floor(TIME * 12.0), own = hash12(floor(wpos.xz) + floor(wpos.y) * 3.0) * 40.0;
		float up = 1.0 - t.y / 32.0;
		q.x += floor((soft_noise(vec2(t.y * 0.16 + tick * 0.55, own)) - 0.5) * 11.0 * up + 0.5) / 32.0;
		q.y = clamp(q.y + floor((soft_noise(vec2(t.x * 0.30 + own, tick * 0.45)) - 0.42) * 13.0 * up + 0.5) / 32.0, 0.02, 0.98);
	} else if ((marks & MOLTEN) != 0) {
		// it creeps
		q += floor(vec2(soft_noise(floor(q * 8.0) * 0.4 + TIME * 0.05), soft_noise(floor(q * 8.0) * 0.4 + 9.0 - TIME * 0.04)) * 14.0) / 32.0;
	}
	k.tex = textureGrad(tiles, vec3(q, float(layer)), dx, dy);
	k.shine = max(float(flags & GLOW), shines(q));
	if ((marks & MOLTEN) != 0) k.shine *= 0.72 + 0.5 * soft_noise(floor(wpos.xz * 4.0) * 0.25 + wpos.y + TIME * 0.35);
	k.n = n;
	k.rough = 0.95;
	k.metal = 0.0;
	k.lamp_dir = n;
#ifdef LOOSE
	k.lamp_dir = normalize(lamp_from.xyz * 1.5 + n * 0.75);
#endif
	if (finery > 0.5) {
		vec4 r = textureGrad(relief, vec3(q, float(layer)), dx, dy);
		vec3 px = out_of * dFdx(at), py = out_of * dFdy(at);
		float det = dx.x * dy.y - dy.x * dx.y;
		if (abs(det) > 1e-12) {
			vec3 t = (px * dy.y - py * dx.y) / det;
			vec3 b = (py * dx.x - px * dy.x) / det;
			t /= max(length(t), 1e-5);
			b /= max(length(b), 1e-5);
			vec2 e = (r.xy * 255.0 - 128.0) / 127.0;
			k.n = normalize(n + t * e.x + b * e.y);
#ifndef LOOSE
			// lamps leave no direction behind, only a slope of light across the wall: up it lies the lamp
			float l = dot(cell.rgb, vec3(0.34));
			float lx = dFdx(l), ly = dFdy(l);
			vec3 g = t * (lx * dy.y - ly * dx.y) / det + b * (ly * dx.x - lx * dy.x) / det;
			k.lamp_dir = normalize(g * 17.0 + n * 0.75);
#endif
		}
		k.rough = r.z;
		k.metal = r.w;
	}
	return k;
}

vec3 light_around(vec3 m, vec3 n, vec3 lamp_dir) {
	return light_on(cell, m, n, lamp_dir, ao, cloud_now);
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

// How far the ground here has been trodden, 0..1, and which way its edge falls.
vec3 trodden(vec3 eye) {
	vec2 d = abs(wpos.xz - eye.xz);
	float near = 1.0 - smoothstep(26.0, 31.0, max(d.x, d.y));
	if (near <= 0.0) return vec3(0.0);
	vec2 q = (floor(wpos.xz * 32.0) + 0.5) / 2048.0;
	float a = texture(tread, q).r, e = 1.0 / 512.0;
	return vec3(texture(tread, q + vec2(e, 0.0)).r - a, texture(tread, q + vec2(0.0, e)).r - a, a) * near;
}

// Rain darkens and gathers, frost and snow settle texel by texel, feet carry them off again.
void settle(inout vec3 c, inout Skin k, vec3 n, vec3 eye) {
	float open_sky = (marks & OUTSIDE) != 0 ? 1.0 : 0.0;
	float wet = ground_now.y * open_sky;
	bool flat_ = n.y > 0.5;
	vec3 tr = vec3(0.0);
	if (flat_ && ((marks & TREAD) != 0 || ground_now.x > 0.02)) tr = trodden(eye);
	if (wet > 0.01) {
		// the first drops are spots, and it dries in spots again
		vec2 t = floor(wpos.xz * 16.0) / 16.0;
		float spot = flat_ ? smoothstep(0.0, 0.16, wet - (hash12(t * 16.0) * 0.55 + soft_noise(t * 0.8) * 0.45) * 0.62) : smoothstep(0.0, 0.9, wet) * 0.8;
		c *= 1.0 - 0.36 * spot * k.rough;
		k.rough = mix(k.rough, 0.34 + 0.3 * k.rough, spot * (0.35 + 0.65 * max(n.y, 0.0)));
		if (finery > 1.5 && flat_ && (flags & (GRASS | LEAF)) == 0) {
			// it stands in the low places, and the drops ring in it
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
	if ((marks & SNOWY) != 0) {
		// long soft waves, and the ripple the wind leaves across them
		vec2 t = floor(wpos.xz * 16.0) / 16.0;
		float wave = soft_noise(t * 0.35) * 0.5 + soft_noise(t * vec2(1.1, 2.6) + 4.0) * 0.5;
		c *= mix(vec3(0.70, 0.755, 0.84), vec3(0.835, 0.86, 0.90), wave);
		// a layer that fell is round at its edges, and takes the light nearly as its top does
		if (!flat_ && (flags & MODEL) != 0) k.n = normalize(k.n * 0.45 + vec3(0.0, 1.0, 0.0));
	}
	if (flat_ && open_sky > 0.5) {
		vec2 t = floor(wpos.xz * 32.0);
		// how many texels there are to a pixel: farther off than one could tell them apart there is only more or less of it
		float many = smoothstep(0.7, 2.5, 32.0 * max(length(dFdx(wpos.xz)), length(dFdy(wpos.xz))));
		float lies = ground_now.x * 1.15 - max(tr.z - 0.35, 0.0) * 0.9;
		float grain = mix(hash12(t), 0.5, many) * 0.38 + mix(hash12(floor(t / 3.0) + 7.0), 0.5, many) * 0.30 + soft_noise(wpos.xz * 0.9) * 0.32;
		// (spread out, so that half the ground is white when half the snow has come)
		grain = clamp((grain - 0.20) / 0.60, 0.0, 1.0);
		float cover = lies <= 0.0 ? 0.0 : smoothstep(grain - 0.20 * many - 0.001, grain + 0.20 * many + 0.001, lies);
		if (cover > 0.01) {
			// it glitters where the sun finds a crystal, and lies in soft waves
			float wave = soft_noise(wpos.xz * 0.35) * 0.6 + soft_noise(wpos.xz * 1.3 + 4.0) * 0.4;
			c = mix(c, mix(vec3(0.66, 0.72, 0.81), vec3(0.82, 0.85, 0.89), 0.25 + 0.55 * wave + 0.20 * mix(hash12(t + 3.0), 0.5, many)), cover);
			k.rough = mix(k.rough, hash12(t + 11.0) > 0.985 + many ? 0.22 : 0.92, cover);
			k.metal *= 1.0 - cover;
			k.n = normalize(mix(k.n, n + 0.10 * (1.0 - many) * vec3(hash12(t + 5.0) - 0.5, 0.0, hash12(t + 17.0) - 0.5), cover));
			k.shine *= 1.0 - cover;
		} else if (air.w > 0.02 && hash12(t + 41.0) * 0.6 + hash12(floor(t / 2.0) + 5.0) * 0.4 < air.w * 0.55) {
			// rime on the tips of things, on a clear cold morning
			c = mix(c, vec3(0.72, 0.80, 0.88), 0.55);
			k.rough = min(k.rough, 0.55);
		}
	}
	if (!flat_ && open_sky > 0.5 && (marks & ROOFING) != 0 && ground_now.x > 0.25 && abs(n.y) < 0.5) {
		// on a steep roof it sticks to the risers as well, and hangs down over them from the tread above
		vec2 t = floor(vec2(abs(n.x) > 0.5 ? wpos.z : wpos.x, wpos.y) * 32.0);
		float g = hash12(t) * 0.30 + hash12(floor(t / vec2(3.0, 2.0)) + 11.0) * 0.30 + soft_noise(vec2(t.x * 0.09, t.y * 0.05)) * 0.40;
		if (g < (ground_now.x - 0.20) * (0.35 + 0.75 * fract(wpos.y * 2.0 - 0.02))) c = vec3(0.80, 0.85, 0.92);
	}
	if (tr.z > 0.01) {
		// pressed down: darker, bluer in snow, with a rim that catches the light
		c *= mix(vec3(1.0), (marks & SNOWY) != 0 || ground_now.x > 0.3 ? vec3(0.66, 0.74, 0.86) : vec3(0.72), smoothstep(0.05, 0.7, tr.z));
		k.n = normalize(k.n + vec3(tr.x, 0.0, tr.y) * 1.6);
	}
}
