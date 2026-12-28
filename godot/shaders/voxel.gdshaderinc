// Shared by the solid, cutout and transparent block materials.
// COLOR   lamp light rgb, sky light a (0..1 = level 0..15)
// CUSTOM0 texture layer low byte, high byte, flags, occlusion
// CUSTOM1 dye, and marks: what else there is to know of the picture (`tex::marks`)
//
// To a dot of the picture there is one look at the texture, one at the shadow of the clouds and one at that of the sun;
// everything else is known at the corners. Weather asks for more, and only where there is any.

uniform sampler2DArray tiles : source_color, filter_nearest_mipmap, repeat_enable;
uniform sampler2D climate : filter_linear, repeat_disable; // temperature, rain, biome, blight
uniform sampler2D ground_state : filter_linear, repeat_disable; // snow, wet, cloud, rain
uniform float map_size = 32768.0;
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
varying vec3 dye;
varying vec3 leaf_tint;
varying vec3 lit;       // everything but the sun
varying vec4 cell;
varying vec3 wpos;
varying vec3 wnrm;
varying float nook;    // how deep in a corner it is, 0..1
varying vec4 ground_now; // snow, wet, cloud over this spot; how far the shadows still reach
// worked out in fragment(), wanted again in light()
varying float sunny;

void vertex() {
	layer = int(CUSTOM0.x * 255.0 + 0.5) + int(CUSTOM0.y * 255.0 + 0.5) * 256;
	flags = int(CUSTOM0.z * 255.0 + 0.5);
	marks = int(CUSTOM1.a * 255.0 + 0.5);
	dye = pow(CUSTOM1.rgb, vec3(2.2));
#ifdef LOOSE
	cell = cell_light;
#else
	cell = COLOR;
#endif
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	leaf_tint = vec3(1.0);
	if ((flags & (GRASS | LEAF)) != 0) leaf_tint = foliage(textureLod(climate, w.xz / map_size, 0.0), (flags & GRASS) != 0, weather.z);
#ifdef BENDS
	if ((flags & (SWAY | CROWN)) != 0) {
		float k = (flags & CROWN) != 0 ? 0.35 : 1.0;
		float t = wind.w;
		float gust = 0.55 + 0.45 * sin(t * 0.7 + dot(w.xz, wind.xy) * 0.07);
		float s = sin(t * 2.1 + w.x * 0.9 + w.z * 0.7 + w.y * 0.4) * 0.5 + sin(t * 3.7 + w.x * 1.7 - w.z * 1.3) * 0.25;
		vec2 push = wind.xy * (0.25 + s) * wind.z * gust * 0.22 * k;
		if (k > 0.9) {
			for (int i = 0; i < 12; i++) {
				vec4 f = walkers[i];
				if (f.w <= 0.0) break;
				vec3 d = w - f.xyz;
				float l = length(d.xz);
				if (l < f.w && abs(d.y) < 2.0) push += d.xz / max(l, 0.05) * (f.w - l) * 0.75;
			}
		}
		w.xz += push;
		w.y -= dot(push, push) * 0.6;
		VERTEX = w - MODEL_MATRIX[3].xyz; // sections are only ever translated
	}
#endif
	wpos = w;
	wnrm = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	cell = kindled(cell, w);
	ground_now = textureLod(ground_state, w.xz / map_size, 0.0);
	float dist = length((VIEW_MATRIX * vec4(w, 1.0)).xyz);
	ground_now.w = beyond(cell.a, dist);
#ifdef LOOSE
	lit = light_round(cell, wnrm, lamp_from.xyz);
	nook = 1.0;
	POSITION = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	POSITION.xy *= inset.x;
	POSITION.z = mix(POSITION.z, POSITION.w, inset.y);
#else
	lit = light_on(cell, wnrm, CUSTOM0.w);
	nook = CUSTOM0.w;
#endif
}

// What the fires of a works throw on it besides. (Asked for each dot: a wall may be one face as wide as the hall. Where there are none it is one question.)
vec3 fires(vec3 n) {
	return fire_on(wpos, n) * (0.35 + 0.65 * nook);
}

// What that air has left on walls and floors in all those years: soot under every ceiling, that runs down in streaks, and grease where boots go by; in patches, and here and there one has been wiped. In
// squares, as everything here is painted. (Nobody has ever cleaned higher than an arm reaches.)
vec3 sooted(vec3 c, vec3 w, vec3 n) {
	if (works_dusk.y <= 0.0 || !by_the_fire(w)) return c;
	bool lies = abs(n.y) > 0.5;
	vec2 q = lies ? w.xz : vec2(w.x * abs(n.z) + w.z * abs(n.x), w.y);
	q = (floor(q * 16.0 + 0.01) + 0.5) / 16.0;
	float high = fract((w.y - hearth_slab.x - 0.5) / 7.0) * 7.0;
	float patchy = soft_noise(q * 0.55 + 7.3) * 0.62 + soft_noise(q * 2.1) * 0.38;
	float much = patchy * 0.85 - 0.10;
	if (lies) much += n.y < 0.0 ? 0.40 : 0.10;
	else much += smoothstep(1.6, 5.4, high) * 0.62 + (1.0 - smoothstep(0.0, 1.1, high)) * 0.34 + (soft_noise(vec2(q.x * 5.0, q.y * 0.22 + 3.0)) - 0.5) * 0.55 * smoothstep(0.6, 3.0, high);
	much = clamp(floor(much * 6.0 + hash12(q * 16.0) * 0.8) / 6.0, 0.0, 1.0);
	return c * mix(vec3(1.0), mix(vec3(0.20, 0.135, 0.085), vec3(0.150, 0.130, 0.135), works_hue.w), much);
}

// A texel is a square with hard edges, however near one stands. Where one looks along a surface and many of them fall into one
// dot, a few are taken in a row the way one looks, from a picture as fine as the narrow side of the dot: so a street stays paved
// to its end. (The cards can do that by themselves, and then smear what is near.)
vec4 pick(vec2 q, vec2 dx, vec2 dy) {
	float a = dot(dx, dx), b = dot(dy, dy);
	float wide = sqrt(max(a, b)) * 32.0, thin = sqrt(min(a, b)) * 32.0;
	float l = float(layer);
	if (wide < 1.0) return textureLod(tiles, vec3(q, l), 0.0);
	float n = clamp(floor(wide / max(thin, 0.8) + 0.5), 1.0, 1.0 + finery);
	float lod = max(log2(wide / n) - 0.25, 0.0);
	vec2 way = (a > b ? dx : dy) / n;
	q -= way * (n - 1.0) * 0.5;
	vec4 t = textureLod(tiles, vec3(q, l), lod);
	for (float i = 1.0; i < n; i += 1.0) t += textureLod(tiles, vec3(q + way * i, l), lod);
	return t / n;
}

// Nothing that only lies in the light is quite white: at noon there would be no paving left to see.
vec4 calm(vec4 t, float shine) {
	if (shine < 0.5) t.rgb -= max(t.rgb - vec3(0.60), vec3(0.0)) * 0.42;
	return t;
}

// What one looks at. Texture alpha sorts texels: 200 takes the climate's colour, 245 shines by itself. (That is asked of the
// picture at its full size: between two smaller ones any alpha may come out, and dry grass caught fire at night.)
vec4 look(vec2 uv, vec3 n, out float shine) {
	vec2 q = uv;
	shine = float(flags & GLOW);
	vec2 dx = dFdx(uv), dy = dFdy(uv);
	if ((marks & (SPARK | FLAME | MOLTEN)) == 0 && (flags & SHUFFLE) == 0) return calm(pick(q, dx, dy), shine);
	if ((flags & SHUFFLE) != 0) {
		// neighbouring blocks of loose stuff start somewhere else in the same picture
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
	vec4 t = pick(q, dx, dy);
	if ((marks & SPARK) != 0) {
		shine = max(shine, step(abs(textureLod(tiles, vec3(q, float(layer)), 0.0).a - 0.9608), 0.004));
		if ((marks & MOLTEN) != 0) shine *= 0.72 + 0.5 * soft_noise(floor(wpos.xz * 4.0) * 0.25 + wpos.y + TIME * 0.35);
	}
	return calm(t, shine);
}

// Is there any weather to be seen on it at all?
bool weathers() {
	return ground_now.x > 0.01 || ground_now.y > 0.01 || air.w > 0.02 || (marks & (TREAD | SNOWY)) != 0;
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

// Rain darkens and gathers, frost and snow settle texel by texel, feet carry them off again. Says how much of the sky one sees
// in it.
float settle(inout vec3 c, vec3 n, vec3 eye) {
	float open_sky = (marks & OUTSIDE) != 0 ? 1.0 : 0.0;
	float wet = ground_now.y * open_sky;
	float gloss = 0.0;
	bool flat_ = n.y > 0.5;
	vec3 tr = vec3(0.0);
	if (flat_ && ((marks & TREAD) != 0 || ground_now.x > 0.02)) tr = trodden(eye);
	if (wet > 0.01) {
		// the first drops are spots, and it dries in spots again
		vec2 t = floor(wpos.xz * 16.0) / 16.0;
		float spot = flat_ ? smoothstep(0.0, 0.16, wet - (hash12(t * 16.0) * 0.55 + soft_noise(t * 0.8) * 0.45) * 0.62) : smoothstep(0.0, 0.9, wet) * 0.8;
		c *= 1.0 - 0.34 * spot;
		gloss = 0.10 * spot * max(n.y, 0.0);
		if (finery > 0.5 && flat_ && (flags & (GRASS | LEAF)) == 0) {
			// it stands in the low places
			float low = soft_noise(t * 0.33) * 0.62 + soft_noise(t * 1.1 + 7.0) * 0.38;
			float pool = smoothstep(0.0, 0.05, low - mix(0.92, 0.50, wet));
			c *= mix(1.0, 0.60, pool);
			gloss = mix(gloss, 0.45, pool);
		}
	}
	if ((marks & SNOWY) != 0) {
		// long soft waves, and the ripple the wind leaves across them
		vec2 t = floor(wpos.xz * 16.0) / 16.0;
		c *= mix(vec3(0.74, 0.79, 0.88), vec3(0.92, 0.94, 0.97), soft_noise(t * 0.35) * 0.5 + soft_noise(t * vec2(1.1, 2.6) + 4.0) * 0.5);
	}
	if (flat_ && open_sky > 0.5) {
		vec2 t = floor(wpos.xz * 32.0);
		// how many texels there are to a pixel: farther off than one could tell them apart there is only more or less of it
		float many = smoothstep(0.7, 2.5, 32.0 * max(length(dFdx(wpos.xz)), length(dFdy(wpos.xz))));
		float lies = ground_now.x * 1.15 - max(tr.z - 0.35, 0.0) * 0.9;
		if (lies > 0.0) {
			float grain = mix(hash12(t), 0.5, many) * 0.38 + mix(hash12(floor(t / 3.0) + 7.0), 0.5, many) * 0.30 + soft_noise(wpos.xz * 0.9) * 0.32;
			// (spread out, so that half the ground is white when half the snow has come)
			grain = clamp((grain - 0.20) / 0.60, 0.0, 1.0);
			float cover = smoothstep(grain - 0.20 * many - 0.001, grain + 0.20 * many + 0.001, lies);
			float wave = soft_noise(wpos.xz * 0.35) * 0.6 + soft_noise(wpos.xz * 1.3 + 4.0) * 0.4;
			c = mix(c, mix(vec3(0.58, 0.64, 0.74), vec3(0.76, 0.79, 0.84), 0.25 + 0.55 * wave + 0.20 * mix(hash12(t + 3.0), 0.5, many)), cover);
			gloss *= 1.0 - cover;
		} else if (air.w > 0.02 && hash12(t + 41.0) * 0.6 + hash12(floor(t / 2.0) + 5.0) * 0.4 < air.w * 0.55) {
			// rime on the tips of things, on a clear cold morning
			c = mix(c, vec3(0.62, 0.70, 0.78), 0.55);
		}
	}
	if (!flat_ && open_sky > 0.5 && (marks & ROOFING) != 0 && ground_now.x > 0.25 && abs(n.y) < 0.5) {
		// on a steep roof it sticks to the risers as well, and hangs down over them from the tread above
		vec2 t = floor(vec2(abs(n.x) > 0.5 ? wpos.z : wpos.x, wpos.y) * 32.0);
		float g = hash12(t) * 0.30 + hash12(floor(t / vec2(3.0, 2.0)) + 11.0) * 0.30 + soft_noise(vec2(t.x * 0.09, t.y * 0.05)) * 0.40;
		if (g < (ground_now.x - 0.20) * (0.35 + 0.75 * fract(wpos.y * 2.0 - 0.02))) c = vec3(0.72, 0.77, 0.84);
	}
	if (tr.z > 0.01) {
		// pressed down: darker, bluer in snow, with a rim that catches the light
		c *= mix(vec3(1.0), (marks & SNOWY) != 0 || ground_now.x > 0.3 ? vec3(0.66, 0.74, 0.86) : vec3(0.72), smoothstep(0.05, 0.7, tr.z));
		c *= 1.0 + clamp((tr.x + tr.y) * 1.1, -0.35, 0.35);
	}
	return gloss;
}
