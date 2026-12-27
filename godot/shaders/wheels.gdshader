// Everything about a vehicle that one cannot see through.
shader_type spatial;
render_mode cull_disabled, ambient_light_disabled, specular_schlick_ggx;
#include "res://shaders/wheels.gdshaderinc"

void fragment() {
	vec4 t = texture(tiles, vec3(UV, float(layer)));
	if ((marks & CUT) != 0 && t.a < 0.5) discard;
	vec3 n = normalize(wnrm) * (FRONT_FACING ? 1.0 : -1.0);
	vec2 px = floor(UV2);
	float edge = min(min(px.x, floor(size.x - 0.01) - px.x), min(px.y, floor(size.y - 0.01) - px.y));
	float small = min(size.x, size.y);
	bool paint = (marks & PAINT) != 0;
	bool inside = (marks & INSIDE) != 0;
	int lamp = (marks >> 3) & 7;
	vec3 c = t.rgb * dye;
	float shine = 0.0;
	gloss = 0.0;
	if (paint) {
		gloss = 1.0;
		// pressed out of one sheet: a seam round it, and a lip that takes the light
		if (small > 7.0) {
			if (edge < 0.5) c *= 0.64;
			else if (edge < 1.5) c *= px.y < size.y * 0.5 ? 1.20 : 0.88;
			else if (edge < 2.5) c *= 0.94;
			else c *= 0.965 + 0.06 * hash12(floor(px / 2.0) + panel * 3.0);
			// and strokes along the middle, as if the painter had meant it to shine
			if (small > 13.0 && edge > 3.5) {
				float across = size.x < size.y ? px.x - floor(size.x * 0.5) : px.y - floor(size.y * 0.36);
				float along = size.x < size.y ? px.y : px.x;
				float row = floor(across * 0.5 + 0.5);
				if (abs(across) < 3.5 && mod(across + 8.0, 4.0) < 1.5 && hash12(vec2(floor(along / 5.0), row + panel)) < 0.62) c = c * 1.15 + vec3(0.018, 0.014, 0.006);
			}
		} else if (small > 3.5) {
			c *= edge < 0.5 ? 0.82 : 1.06;
		}
	}
	bool iron = !inside && lamp == 0 && (marks & GLOW) == 0;
	if (iron) {
		// rust begins at the bottom and along the seams
		float low = 1.0 - smoothstep(0.1, 1.5, seat.x);
		float g = grain(px, panel);
		float bite = worn.x * (0.30 + 0.55 * low + (edge < 1.5 ? 0.16 : 0.0)) * (paint ? 1.0 : 0.5);
		if (g < bite) {
			vec3 r = mix(vec3(0.24, 0.085, 0.030), vec3(0.42, 0.17, 0.055), hash12(px + panel));
			c = g < bite * 0.62 ? r * 0.62 : r;
			gloss = 0.0;
		}
		// mud comes up from the wheels
		float splash = worn.y * (1.0 - smoothstep(0.15, 0.55 + worn.y * 0.8, seat.x)) * 1.1;
		if (grain(px + 40.0, panel + 5.0) < splash) {
			c = mix(c, vec3(0.115, 0.082, 0.052) * (0.8 + 0.5 * hash12(px + 9.0)), 0.80);
			gloss *= 0.15;
		}
	}
	if (worn.z > 0.01 && !inside) {
		// and what else has come over the front
		float where = (1.0 - smoothstep(0.02, 0.16 + worn.z * 0.34, seat.y)) * worn.z;
		float g = grain(px * vec2(1.0, 0.45), panel + 11.0);
		if (g < where * 0.86) {
			c = mix(vec3(0.17, 0.006, 0.008), vec3(0.30, 0.012, 0.010), hash12(px + 3.0));
			gloss = 0.7;
			shine *= 0.4;
		}
	}
	float lit = 0.0;
	if (lamp > 0) {
		float phase = fract(TIME * 1.35) < 0.5 ? 1.0 : 0.0;
		int side = int(lamps.z + 0.5);
		if (lamp == 1) lit = lamps.x;
		else if (lamp == 2 || lamp == 3) lit = lamps.y;
		else if (lamp == 4) lit = (side & 1) != 0 ? phase : 0.0;
		else if (lamp == 5) lit = (side & 2) != 0 ? phase : 0.0;
		else if (lamp == 6) lit = mod(lamps.w, 2.0) > 0.5 ? 0.9 : 0.0;
		else if (lamps.w > 1.5) {
			float f = fract(TIME * 1.9);
			lit = step(f, 0.42) * step(0.10, fract(f * 7.0)) * 1.6;
			if (dye.b > dye.r) lit = step(0.5, f) * step(0.10, fract(f * 7.0)) * 1.8;
		}
		// moulded in ribs
		c *= edge < 0.5 && small > 3.0 ? 0.62 : 0.88 + 0.12 * mod(px.x, 2.0);
		gloss = 0.8;
	}
	vec3 tex = whole_texel(wpos, UV2, dFdx(wpos), dFdy(wpos), dFdx(UV2), dFdy(UV2));
	vec3 v = normalize(tex - CAMERA_POSITION_WORLD);
	texel_view = (VIEW_MATRIX * vec4(-v, 0.0)).xyz;
	// snow lies where nobody has brushed it off
	if (!inside && stood > 0.0 && n.y > 0.5 && cell_light.a > 0.9 && weather.y > 0.001) {
		vec2 q = floor(tex.xz * 32.0);
		if (hash12(q) * 0.5 + hash12(floor(q / 4.0) + 7.0) * 0.5 < weather.y * 1.2 * stood) {
			c = mix(vec3(0.86, 0.91, 0.98), vec3(1.0), hash12(q + 3.0)) * 0.94;
			gloss = 0.0;
		}
	}
	float open_sky = smoothstep(0.80, 1.0, cell_light.a);
	float wet = weather.x * open_sky;
	c *= 1.0 - 0.22 * wet * (1.0 - gloss);
	vec3 amb = room_light(n) * (inside ? 0.62 : 1.0);
	// with the lamps on, what shines out of the dials is enough to find the ashtray by
	if (inside) amb += vec3(0.020, 0.036, 0.031) * min(lamps.x, 1.0) * (0.6 + 0.4 * n.z);
	float facing = clamp(-dot(v, n), 0.0, 1.0);
	float fres = (0.05 + 0.10 * wet + 0.42 * pow(1.0 - facing, 4.0)) * gloss;
	ALBEDO = c;
	ROUGHNESS = 1.0;
	SPECULAR = 0.0;
	EMISSION = c * amb * (1.0 - fres) + mirrored(reflect(v, n)) * fres * cell_light.a * cell_light.a;
	EMISSION += c * max((marks & GLOW) != 0 ? 1.5 : 0.0, lit * 3.4 + (lit > 0.4 ? 0.5 : 0.0));
}

void light() {
	float d = max(dot(NORMAL, LIGHT), 0.0);
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * d * ATTENUATION;
	if (gloss > 0.01 && d > 0.0) {
		vec3 h = normalize(LIGHT + texel_view);
		float s = pow(max(dot(NORMAL, h), 0.0), 220.0);
		// (three steps of it, as the painter of everything else would have done)
		s = floor(s * 3.0 + 0.6) / 3.0;
		SPECULAR_LIGHT += LIGHT_COLOR / PI * s * gloss * ATTENUATION * 0.9;
	}
}
