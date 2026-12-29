shader_type canvas_item;
// Somebody out of a small window, printed on green paper as they are printed there: an outline in ink, a few flat tones, and twelve fields with a dotted line between one and
// the next. What is taken of them is hatched; what is over stays white. With no fields it is only a print, for the small pictures of what can be had (`works_order.gd`).

uniform vec4 ink : source_color = vec4(0.05, 0.22, 0.14, 1.0);
uniform vec4 paper : source_color = vec4(0.80, 0.88, 0.74, 1.0);
uniform vec2 px = vec2(256.0, 256.0);  // so large it is
uniform int fields = 0;
uniform vec4 field[16];  // from where to where each of them goes, of the picture
uniform float wide[16];  // and how far to both sides, in heights of the picture
uniform int state[16];  // 0 it stays as it is, 1 taken, 2 over, 3 taken for something else
uniform int lit = -1;  // the one that somebody points at

int which(vec2 uv) {
	float as = px.x / px.y;
	vec2 p = vec2(uv.x * as, uv.y);
	for (int i = 0; i < fields; i++) {
		vec2 a = vec2(field[i].x * as, field[i].y);
		vec2 b = vec2(field[i].z * as, field[i].w);
		vec2 d = b - a;
		float t = clamp(dot(p - a, d) / max(dot(d, d), 0.000001), 0.0, 1.0);
		if (distance(p, a + d * t) < wide[i]) {
			return i;
		}
	}
	return -1;
}

float grey(vec4 c) {
	return dot(c.rgb, vec3(0.30, 0.59, 0.11)) * c.a;
}

void fragment() {
	vec2 e = 1.0 / px;
	vec4 c = texture(TEXTURE, UV);
	float edge = 0.0;
	float shape = 0.0;
	for (int i = 0; i < 4; i++) {
		vec2 o = vec2(i < 2 ? (i == 0 ? 1.0 : -1.0) : 0.0, i < 2 ? 0.0 : (i == 2 ? 1.0 : -1.0)) * e * 1.3;
		vec4 n = texture(TEXTURE, UV + o);
		shape = max(shape, abs(n.a - c.a));
		edge = max(edge, abs(grey(n) - grey(c)));
	}
	float inside = smoothstep(0.35, 0.65, c.a);
	// (four inks, and none of them where it belongs to the breadth of a hair)
	vec3 flat_ = floor(texture(TEXTURE, UV + e * vec2(1.5, -1.0)).rgb * 4.0 + 0.5) / 4.0;
	vec3 tone = mix(paper.rgb, flat_, 0.52);
	int k = fields > 0 ? which(UV) : -1;
	if (k >= 0 && state[k] == 1) {
		float h = fract((UV.x * px.x + UV.y * px.y) / 6.5);
		tone = mix(mix(paper.rgb, flat_, 0.25), ink.rgb, step(h, 0.42) * 0.88);
	} else if (k >= 0 && state[k] == 2) {
		tone = mix(vec3(0.97, 0.98, 0.94), flat_, 0.10);
	} else if (k >= 0 && state[k] == 3) {
		float h = fract((UV.x * px.x - UV.y * px.y) / 9.0);
		tone = mix(vec3(0.97, 0.98, 0.94), ink.rgb, step(h, 0.22) * 0.70);
	}
	if (k >= 0 && k == lit) {
		tone = mix(tone, vec3(0.95, 0.66, 0.16), 0.45);
	}
	float line = smoothstep(0.10, 0.24, edge) * 0.75;
	if (fields > 0) {
		int a = which(UV + vec2(e.x * 1.4, 0.0));
		int b = which(UV + vec2(0.0, e.y * 1.4));
		float dots = step(0.5, fract((UV.x * px.x - UV.y * px.y) / 6.0));
		line = max(line, (a != k || b != k) ? dots * inside : 0.0);
	}
	float round_ = smoothstep(0.18, 0.5, shape);
	vec3 col = mix(tone, ink.rgb, line * inside);
	col = mix(col, ink.rgb, round_);
	COLOR = vec4(col, max(inside, round_) * COLOR.a);
}
