// Shared by the solid, cutout and transparent block materials.
// COLOR   lamp light rgb, sky light a (0..1 = level 0..15)
// CUSTOM0 texture layer low byte, high byte, flags, occlusion
// CUSTOM1 dye

uniform sampler2DArray tiles : source_color, filter_nearest_mipmap, repeat_enable;
uniform sampler2D climate : filter_linear, repeat_disable; // temperature, rain, biome, blight
uniform sampler2D ground_state : filter_linear, repeat_disable; // snow, wet, cloud, rain
uniform float map_size = 16384.0;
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

const int GLOW = 1;
const int GRASS = 2;
const int LEAF = 4;
const int WATER = 8;
const int SWAY = 16;
const int MODEL = 32;
const int CROWN = 64;

varying flat int layer;
varying flat int flags;
varying float ao;
varying vec3 dye;
varying vec4 cell;
varying vec3 wpos;
varying vec3 wnrm;
varying vec3 leaf_tint;
varying float far_sun;
varying vec2 ground_now; // snow, wet

float hash12(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

// Colour that living things take from climate and season. Textures carry only value.
vec3 foliage(vec4 c, bool grass, float season) {
	float t = c.r, r = c.g;
	vec3 lush = mix(vec3(0.25, 0.46, 0.24), vec3(0.33, 0.53, 0.14), smoothstep(0.12, 0.62, t));
	vec3 dry = mix(vec3(0.38, 0.50, 0.19), vec3(0.74, 0.58, 0.20), smoothstep(0.38, 0.78, t));
	vec3 g = mix(dry, lush, smoothstep(0.18, 0.50, r));
	// spring 0, summer 1, autumn 2, winter 3
	float spring = max(0.0, 1.0 - min(abs(season), abs(season - 4.0)));
	float autumn = max(0.0, 1.0 - abs(season - 2.0));
	float winter = max(0.0, 1.0 - abs(season - 3.0));
	float mild = 1.0 - smoothstep(0.62, 0.86, t); // the far south hardly has seasons
	g = mix(g, g * vec3(0.98, 1.12, 0.86), spring * mild);
	g = mix(g, grass ? vec3(0.66, 0.58, 0.26) : vec3(0.80, 0.42, 0.12), autumn * mild * (grass ? 0.55 : 0.78));
	g = mix(g, grass ? vec3(0.56, 0.54, 0.36) : vec3(0.52, 0.44, 0.30), winter * mild * 0.62);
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
	ground_now = vec2(max(gs.r, weather.y), max(gs.g, weather.x));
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

// Light that reaches here without the sun: open sky, lamps, and a little for the eye.
vec3 room_light(vec3 n) {
	vec3 a = n * n;
	float face = a.x * 0.74 + a.z * 0.88 + a.y * (n.y > 0.0 ? 1.0 : 0.56);
	float s = cell.a * cell.a * (0.35 + 0.65 * cell.a);
	vec3 lamp = vec3(lamp_curve(cell.r), lamp_curve(cell.g), lamp_curve(cell.b));
	// the eye adapts: a lantern that fills a night street is a pale thing at noon
	lamp /= 1.0 + dot(sky_ambient, vec3(1.0)) * s * 1.9;
	return (sky_ambient * s + lamp * 1.12 * (0.72 + 0.28 * face) + vec3(0.010, 0.011, 0.015)) * face * ao;
}

// Rain darkens, snow settles texel by texel.
void settle(inout vec3 c, inout float rough, vec3 n, vec2 uv) {
	float open_sky = smoothstep(0.86, 0.98, cell.a);
	float wet = ground_now.y * open_sky;
	c *= 1.0 - 0.34 * wet;
	rough = mix(1.0, 0.45, wet * max(n.y, 0.0));
	if (n.y > 0.5 && ground_now.x > 0.001) {
		vec2 t = floor(wpos.xz * 32.0);
		float grain = hash12(t) * 0.45 + hash12(floor(t / 3.0) + 7.0) * 0.30 + hash12(floor(t / 9.0) + 31.0) * 0.25;
		if (grain < ground_now.x * 1.15 * open_sky) {
			c = mix(vec3(0.86, 0.91, 0.98), vec3(1.0), hash12(t + 3.0)) * 0.96;
			rough = 0.9;
		}
	}
}
