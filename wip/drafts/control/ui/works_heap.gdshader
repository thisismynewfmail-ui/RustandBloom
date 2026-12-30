shader_type canvas_item;
// Everybody who is in a great works, on the tube of its master desk: a point each, and those who are awake blink. How large and where stands in the heap itself; besides that there are four numbers to each: how far they have come since it was
// asked for last, what they are, and their own time.

uniform float k = 1.0; // how far between the last look and this one
uniform vec4 glow : source_color = vec4(0.45, 1.0, 0.66, 1.0);
uniform float dead = 0.0; // 1: everything stands
const float ROOM = 2.4; // so much wider than the point itself is what it is painted on, for its light

varying flat vec4 what;

void vertex() {
	what = INSTANCE_CUSTOM;
	VERTEX = VERTEX * ROOM + INSTANCE_CUSTOM.xy * (1.0 - k);
}

void fragment() {
	vec2 p = (UV * 2.0 - 1.0) * ROOM;
	float d = length(p);
	float a = 0.0;
	int sort = int(what.z + 0.5);
	if (sort == 0) {
		// an empty frame: a hair of a ring
		a = smoothstep(0.55, 0.15, abs(d - 0.75)) * 0.8;
	} else if (sort == 1) {
		// somebody awake. Now and then it is dark for a moment
		float every = 3.0 + 5.0 * what.w;
		float x = fract(TIME / every + what.w * 7.0) * every;
		float lids = 1.0 - smoothstep(0.0, 0.05, x) * (1.0 - smoothstep(0.13, 0.20, x));
		a = (smoothstep(0.62, 0.40, d) + 0.42 * exp(-d * d * 1.1)) * mix(lids, 1.0, 0.25);
	} else if (sort == 2) {
		a = smoothstep(1.05, 0.70, d) * 0.9;
	} else if (sort == 3) {
		a = smoothstep(0.25, 0.0, abs(p.y) - 0.35) * smoothstep(0.25, 0.0, abs(p.x) - 0.9);
	} else if (sort == 4) {
		a = smoothstep(0.2, 0.0, max(abs(p.x), abs(p.y)) - 0.85);
	} else {
		a = smoothstep(0.2, 0.0, abs(p.x) + abs(p.y) - 1.0);
	}
	COLOR = vec4(mix(glow.rgb, vec3(1.0), sort == 1 ? 0.55 * smoothstep(0.6, 0.2, d) : 0.0), clamp(a * COLOR.r * glow.a, 0.0, 1.0));
}
