// Machines (`bloom_godot/src/mill.rs`): where every part is stands on one sheet of numbers for all of them, four texels to a part; before
// that, what light there is every two metres round the machine.
#include "res://shaders/light.gdshaderinc"
#include "res://shaders/lid.gdshaderinc"

uniform sampler2D atlas : source_color, filter_nearest_mipmap, repeat_disable; // alpha: 255 matter, 254..128 shines, 0 a hole
uniform sampler2D poses : filter_nearest, repeat_disable;
instance uniform float first;
const int WIDE = 256;

varying flat vec4 own;  // heat, how its lamps burn, soil, polish
varying flat float creeps;
varying vec3 shade;
varying vec3 wpos;
varying vec3 wnrm;
varying float sunny;

vec4 number(int i) {
	return texelFetch(poses, ivec2(i % WIDE, i / WIDE), 0);
}

// The light at a place of the machine's own room, between the eight nodes round it; those inside a wall do not count.
vec4 cell_at(int g, vec3 p) {
	vec4 lo = number(g), n = number(g + 1), sum = vec4(0.0);
	vec3 q = clamp((p - lo.xyz) * lo.w, vec3(0.0), max(n.xyz - 1.001, vec3(0.0)));
	vec3 f = fract(q);
	float w = 1e-4;
	for (int i = 0; i < 8; i++) {
		ivec3 d = ivec3(i & 1, i >> 1 & 1, i >> 2 & 1);
		ivec3 c = min(ivec3(q) + d, ivec3(n.xyz) - 1);
		vec4 l = number(g + 3 + (c.z * int(n.y) + c.y) * int(n.x) + c.x);
		vec3 k = mix(1.0 - f, f, vec3(d));
		float s = k.x * k.y * k.z * step(0.0, l.a);
		sum += l * s;
		w += s;
	}
	return sum / w;
}

// What something glows like that is so hot, 0..1. (`bloom_mill/src/draw.rs` has the same.)
vec3 hot(float h) {
	float a = max(h - 0.25, 0.0), b = max(h - 0.60, 0.0);
	return vec3(h * h * 2.6, a * a * 2.6, b * b * 3.6);
}

void vertex() {
	int at = int(first + 0.5);
	vec4 n = number(at + 2);
	int b = at + 4 + int(n.x * n.y * n.z + 0.5) + 4 * (int(CUSTOM0.x * 255.0 + 0.5) + 256 * int(CUSTOM0.y * 255.0 + 0.5));
	vec4 x = number(b), y = number(b + 1), z = number(b + 2), p = vec4(VERTEX, 1.0);
	own = vec4(number(b + 3).xyz, CUSTOM0.z);
	creeps = step(0.1, CUSTOM0.w);
	VERTEX = vec3(dot(x, p), dot(y, p), dot(z, p));
	NORMAL = normalize(vec3(dot(x.xyz, NORMAL), dot(y.xyz, NORMAL), dot(z.xyz, NORMAL)) + 1e-6);
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnrm = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	vec4 cell = cell_at(at + 1, VERTEX + NORMAL * 0.15);
	shade = light_on(cell, wnrm, 1.0);
	sunny = under_clouds(wpos) * beyond(cell.a, distance(wpos, CAMERA_POSITION_WORLD));
	POSITION = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	// with the roofs off a part goes as a whole
	if (cut_off((MODEL_MATRIX * vec4(x.w, y.w, z.w, 1.0)).xyz, true)) POSITION = vec4(2.0, 2.0, 2.0, 1.0);
}

void paint(vec2 uv, float mark, vec3 rgb, out vec3 body, out vec3 shine) {
	float on = clamp((0.99608 - mark) / 0.49412, 0.0, 1.0);
	if (creeps > 0.5) {
		// metal that has not set: it creeps, and breathes
		vec2 t = uv * vec2(textureSize(atlas, 0));
		vec2 q = t + floor(vec2(soft_noise(floor(t * 0.25) * 0.4 + TIME * 0.05), soft_noise(floor(t * 0.25) * 0.4 + 9.0 - TIME * 0.04)) * 14.0) - 7.0;
		rgb *= 0.72 + 0.5 * soft_noise(floor(q * 0.25) * 0.5 + TIME * 0.35);
	}
	body = rgb * (1.0 - 0.5 * own.z);
	shine = body * on * (0.3 + 2.2 * own.y) + hot(own.x) * (0.55 + 0.45 * rgb);
	body *= 1.0 - on;
}
