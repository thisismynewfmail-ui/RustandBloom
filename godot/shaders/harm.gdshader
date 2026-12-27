// What has just been done to one, over what one sees: a jolt of current, fire, frost, something sour, a blast, a sound
// one feels in the teeth. It goes on lines and squares of its own, and lies under everything that has to be read.
shader_type canvas_item;

uniform sampler2D screen : hint_screen_texture, repeat_disable, filter_linear_mipmap;
uniform float current = 0.0;
uniform float fire = 0.0;
uniform float frost = 0.0;
uniform float sour = 0.0;
uniform float blast = 0.0;  // 1 now, and then less
uniform float sonic = 0.0;
uniform float venom = 0.0;
uniform vec3 knock = vec3(0.0); // from which side, and how hard
uniform float flicker = 1.0;    // how much of it may jump about
uniform float clock = 0.0;

float hash12(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}
float lump(vec2 p) {
	vec2 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash12(i), hash12(i + vec2(1, 0)), f.x), mix(hash12(i + vec2(0, 1)), hash12(i + vec2(1, 1)), f.x), f.y);
}
// a crooked line along an edge: how far from it a square is
float bolt(vec2 cell, float row, float s, float swing) {
	float k = floor(cell.x / 5.0);
	float a = (hash12(vec2(k, s)) - 0.5) * swing, b = (hash12(vec2(k + 1.0, s)) - 0.5) * swing;
	// along, and then aside in one go
	float y = row + a;
	if (mod(cell.x, 5.0) < 1.0) return cell.y > min(y, row + (hash12(vec2(k - 1.0, s)) - 0.5) * swing) - 1.0 && cell.y < max(y, row + (hash12(vec2(k - 1.0, s)) - 0.5) * swing) + 1.0 ? 0.0 : min(abs(cell.y - y), 9.0);
	return abs(cell.y - y);
}

void fragment() {
	vec2 px = 1.0 / SCREEN_PIXEL_SIZE;
	const float ROWS = 150.0;
	vec2 grid = vec2(floor(ROWS * px.x / px.y), ROWS);
	vec2 cell = floor(SCREEN_UV * grid), mid = (cell + 0.5) / grid;
	vec2 uv = SCREEN_UV, c = mid - 0.5;
	float r = length(c * vec2(1.0, 0.85)), edge = max(abs(c.x), abs(c.y)) * 2.0;
	float grain = hash12(cell), beat = floor(clock * 26.0);
	float blur = 0.0;
	// ---- what it does to the picture
	if (current > 0.01) {
		float row = floor(mid.y * 46.0), jump = hash12(vec2(row, beat));
		uv.x += (jump - 0.5) * step(0.62, hash12(vec2(row, beat + 7.0))) * 0.060 * current * flicker * smoothstep(0.15, 1.0, edge);
		blur = max(blur, current * 2.4 * smoothstep(0.1, 0.9, edge) + current * 0.6);
	}
	if (fire > 0.01) {
		uv.x += sin(uv.y * 46.0 - clock * 11.0) * 0.0035 * fire * smoothstep(0.2, 1.0, uv.y);
	}
	if (blast > 0.01) {
		// a ring goes out through it, once
		float at = (1.0 - blast) * 1.6, k = smoothstep(0.16, 0.0, abs(r - at));
		uv += normalize(c + 0.0001) * k * 0.05 * blast;
		blur = max(blur, blast * 3.2);
	}
	float shown = 0.0, seam = 0.0, sheet = 0.0;
	if (frost > 0.01) {
		// plates of ice that push in from the edges and lock into one another: the nearest middle, and the next
		const float LARGE = 11.0;
		vec2 at = cell / LARGE, i = floor(at), own_ = i;
		float d1 = 9.0, d2 = 9.0;
		for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
			vec2 k = i + vec2(float(x), float(y));
			float d = length(k + 0.15 + 0.7 * vec2(hash12(k), hash12(k + 41.0)) - at);
			if (d < d1) { d2 = d1; d1 = d; own_ = k; } else if (d < d2) d2 = d;
		}
		vec2 there = ((own_ + 0.5) * LARGE / grid - 0.5) * 2.0;
		float far = max(abs(there.x), abs(there.y)) + 0.35 * min(abs(there.x), abs(there.y)) + (hash12(own_ + 7.0) - 0.5) * 0.30;
		shown = far - (1.52 - 0.62 * frost);
		seam = step(d2 - d1, 0.11);
		sheet = hash12(own_ + 3.0);
		if (shown > 0.0) uv += (vec2(hash12(own_), hash12(own_ + 9.0)) - 0.5) * 0.022;
	}
	float run = 0.0;
	if (sour > 0.01) {
		// runs down from above, some of it faster
		float col = floor(cell.x / 3.0), speed = 0.15 + 0.5 * hash12(vec2(col, 3.0));
		float len = sour * (0.10 + 0.62 * pow(hash12(vec2(col, 1.0)), 2.0)) + 0.05 * sour * sin(clock * speed * 3.0 + col);
		float top = mid.y;
		run = step(top, len) * step(0.42, hash12(vec2(col, 2.0)));
		run = max(run, step(top, 0.012 * sour + 0.045 * sour * lump(vec2(cell.x * 0.11, clock * 0.3))));
		uv += vec2(0.004, 0.022) * run * sour;
	}
	vec3 col = textureLod(screen, uv, blur).rgb;
	if (sonic > 0.01) {
		// two of everything, and they do not agree
		float w = sin(clock * 88.0) * 0.4 + sin(clock * 37.0);
		vec2 two = vec2(0.020 + 0.010 * w * flicker, 0.004 * w) * sonic;
		two.x += sin(uv.y * 120.0 + clock * 60.0) * 0.003 * sonic;
		vec3 a = textureLod(screen, uv + two, blur + sonic).rgb, b = textureLod(screen, uv - two, blur + sonic).rgb;
		col = mix(col, vec3(a.r * 0.75 + b.r * 0.25, (a.g + b.g) * 0.5, a.b * 0.25 + b.b * 0.75), min(sonic * 1.2, 0.92));
		float ring = fract(r * 5.0 - clock * 3.0);
		col += vec3(0.10, 0.09, 0.14) * step(ring, 0.10) * sonic * smoothstep(0.1, 0.5, r);
	}
	// ---- and what it lays over it
	if (knock.z > 0.01) {
		// the side it came from goes dark and red for a moment
		float side = smoothstep(0.25, 1.05, dot(c * 2.0, knock.xy) + (grain - 0.5) * 0.10);
		col = mix(col, vec3(0.26, 0.012, 0.018), side * min(knock.z, 1.0) * 0.72);
	}
	if (venom > 0.01) {
		float v = smoothstep(0.45, 1.15, edge + 0.25 * (lump(cell * 0.06 + clock * 0.35) - 0.5));
		col = mix(col, col * vec3(0.62, 0.85, 0.42) + vec3(0.03, 0.0, 0.05), venom * (0.25 + 0.6 * v));
	}
	if (blast > 0.01) {
		float g = dot(col, vec3(0.30, 0.59, 0.11));
		col = mix(col, vec3(g), blast * 0.75);
		col *= 1.0 - blast * (0.30 + 0.55 * smoothstep(0.15, 0.75, r));
		col += vec3(1.0, 0.86, 0.62) * pow(blast, 14.0) * 0.8 * flicker;
	}
	if (fire > 0.01) {
		// tongues from below, square by square
		float x = cell.x * 0.105, up = 1.0 - mid.y;
		float h = fire * (0.07 + 0.30 * pow(lump(vec2(x, clock * 2.6)), 1.5) + 0.20 * lump(vec2(x * 2.7 + 9.0, clock * 5.2)) * (0.4 + 1.2 * pow(abs(c.x) * 2.0, 1.6)));
		float d = up / max(h, 0.001) + (grain - 0.5) * 0.22 + 0.12 * (hash12(vec2(cell.x, floor(clock * 14.0))) - 0.5);
		vec3 f = d < 0.28 ? vec3(1.0, 0.84, 0.44) : (d < 0.55 ? vec3(1.0, 0.52, 0.10) : (d < 0.80 ? vec3(0.90, 0.20, 0.02) : vec3(0.34, 0.04, 0.01)));
		if (d < 1.0) col = mix(col, f, d < 0.80 ? 0.90 : 0.62);
		col += vec3(0.36, 0.12, 0.015) * fire * smoothstep(0.15, 1.0, edge) * (0.75 + 0.25 * sin(clock * 17.0) * flicker);
	}
	if (frost > 0.01) {
		if (shown > 0.0) {
			float deep = clamp(0.30 + shown * 1.3, 0.0, 0.85);
			vec3 ice = mix(vec3(0.56, 0.76, 0.93), vec3(0.90, 0.96, 1.0), floor(sheet * 3.0) / 2.0);
			col = mix(col, ice, deep * (0.62 + 0.38 * step(0.7, grain)));
			col = mix(col, vec3(0.96, 0.99, 1.0), seam * 0.75);
		}
		col = mix(col, col * vec3(0.78, 0.92, 1.10), 0.6 * frost);
	}
	if (sour > 0.01) {
		vec3 g = mix(col * vec3(0.50, 0.78, 0.16), vec3(0.44, 0.62, 0.08), 0.42);
		col = mix(col, g + 0.10 * step(0.86, grain), run * 0.85);
		col = mix(col, col * vec3(0.90, 1.02, 0.62), 0.5 * sour);
	}
	if (current > 0.01) {
		// white creeps in from the edges, and lines run along them
		float w = smoothstep(1.10 - 0.62 * current, 1.15, edge + (hash12(cell + beat) - 0.5) * 0.36 * flicker);
		col = mix(col, vec3(0.80, 0.92, 1.0), w * current * 0.85);
		float near = 99.0;
		for (int i = 0; i < 3; i++) {
			float s = floor(clock * mix(1.5, 13.0, flicker) + float(i) * 0.37) * 3.0 + float(i) * 17.0;
			if (hash12(vec2(s, 5.0)) > 0.35 + 0.65 * current) continue;
			float low = grid.y * (0.03 + 0.10 * hash12(vec2(s, 1.0)));
			bool foot = hash12(vec2(s, 2.0)) > 0.5, wall = hash12(vec2(s, 3.0)) > 0.55;
			vec2 q = wall ? cell.yx : cell;
			float far = wall ? grid.x : grid.y;
			low = far * (0.02 + 0.07 * hash12(vec2(s, 1.0)));
			// (part of the way along, never all of it)
			float long_ = wall ? grid.y : grid.x, from = long_ * (hash12(vec2(s, 6.0)) * 0.9 - 0.2), to = from + long_ * (0.25 + 0.45 * hash12(vec2(s, 8.0)));
			if (q.x < from || q.x > to) continue;
			near = min(near, bolt(q, foot ? far - low : low, s, 9.0));
		}
		float on = current * mix(0.6, 1.0, flicker);
		col = near < 1.0 ? mix(col, vec3(0.94, 0.98, 1.0), on) : (near < 2.0 ? mix(col, vec3(0.42, 0.72, 1.0), on * 0.8) : (near < 4.0 ? col + vec3(0.05, 0.14, 0.26) * on : col));
		float g = dot(col, vec3(0.30, 0.59, 0.11));
		col = mix(col, vec3(g) * vec3(0.86, 0.96, 1.12), 0.45 * current);
	}
	COLOR = vec4(col, 1.0);
}
