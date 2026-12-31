// Machines (`bloom_godot/src/mill.rs`): where every part is stands on one sheet of numbers for all of them, four texels to a part; before
// that, what light there is every two metres round the machine. What goes all through a great hall has none of its own: the first number says where that of the hall begins.
#include "res://shaders/light.gdshaderinc"
#include "res://shaders/lid.gdshaderinc"
#include "res://shaders/mill_melt.gdshaderinc"

uniform sampler2D atlas : source_color, filter_nearest_mipmap, repeat_disable; // alpha: 255 matter, 254..128 shines, 0 a hole
uniform sampler2DArray poses : filter_nearest, repeat_disable;
instance uniform float first;
const int WIDE = 256; // to a row; and so many rows to a page (`mill.rs`)
const int HIGH = 16;

varying flat vec4 own;  // heat, how its lamps burn, soil, polish
varying flat float creeps;
varying flat vec3 whose; // the colour of whoever a part belongs to, or white
varying vec3 shade;
varying vec3 wpos;
varying vec3 wnrm;
varying float sunny;

vec4 number(int i) {
	return texelFetch(poses, ivec3(i % WIDE, i / WIDE % HIGH, i / (WIDE * HIGH)), 0);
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
	float hall = number(at).x;
	vec4 n = hall > 0.5 ? vec4(0.0) : number(at + 2);
	int b = at + 4 + int(n.x * n.y * n.z + 0.5) + 4 * (int(CUSTOM0.x * 255.0 + 0.5) + 256 * int(CUSTOM0.y * 255.0 + 0.5));
	vec4 x = number(b), y = number(b + 1), z = number(b + 2), p = vec4(VERTEX, 1.0);
	own = vec4(number(b + 3).xyz, CUSTOM0.z);
	// (whoever hangs in a great hall has a small lamp over their head, that lights them and nothing else. Of one of many nobody asks for its soil: above two that number is how brightly the lamp burns)
	float hook = max(own.z - 2.0, 0.0);
	if (own.z > 1.5) own.z = 0.0;
	vec3 lamp = vec3(0.0, -0.62, -0.38) - VERTEX;
	hook *= max(dot(NORMAL, normalize(lamp)) * 0.85 + 0.15, 0.0) / (1.0 + dot(lamp, lamp) * 4.5);
	creeps = step(0.1, CUSTOM0.w) * step(CUSTOM0.w, 0.4);
	// (links and slats run along their part: how far, that part says itself)
	float last = number(b + 3).w;
	p.z -= last * step(0.4, CUSTOM0.w) * step(CUSTOM0.w, 0.6);
	whose = vec3(1.0);
	if (CUSTOM0.w > 0.6 && last > 0.5) {
		int c = int(last - 0.5);
		vec3 t = vec3(float(c & 255), float(c >> 8 & 255), float(c >> 16 & 255)) / 255.0;
		// (painted in some pale stuff, and that is not to darken it twice)
		whose = t * t * 1.55;
	}
	VERTEX = vec3(dot(x, p), dot(y, p), dot(z, p));
	NORMAL = normalize(vec3(dot(x.xyz, NORMAL), dot(y.xyz, NORMAL), dot(z.xyz, NORMAL)) + 1e-6);
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnrm = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	vec4 cell = cell_at(hall > 0.5 ? int(hall + 0.5) : at + 1, VERTEX + NORMAL * 0.15);
	shade = light_on(kindled(cell, wpos), wnrm, 1.0) + fire_on(wpos, wnrm) + vec3(1.0, 0.62, 0.27) * hook * 1.5;
	sunny = under_clouds(wpos) * beyond(cell.a, distance(wpos, CAMERA_POSITION_WORLD));
	POSITION = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	// with the roofs off a part goes as a whole
	if (cut_off((MODEL_MATRIX * vec4(x.w, y.w, z.w, 1.0)).xyz, true)) POSITION = vec4(2.0, 2.0, 2.0, 1.0);
}

// The middle of the square of paint one looks at, in the world: so that a glint is made of whole squares, like the paint it lies on.
vec3 whole_square(vec2 uv) {
	vec2 q = uv * vec2(textureSize(atlas, 0)), d = floor(q) + 0.5 - q;
	vec2 ux = dFdx(q), uy = dFdy(q);
	float det = ux.x * uy.y - ux.y * uy.x;
	if (abs(det) < 1e-7) return wpos;
	vec2 s = vec2(d.x * uy.y - d.y * uy.x, d.y * ux.x - d.x * ux.y) / det;
	return dot(s, s) > 400.0 ? wpos : wpos + dFdx(wpos) * s.x + dFdy(wpos) * s.y;
}

void paint(vec2 uv, float mark, vec3 rgb, vec3 n, vec3 eye, out vec3 body, out vec3 shine) {
	float on = clamp((0.99608 - mark) / 0.49412, 0.0, 1.0);
	shine = hot(own.x) * (0.55 + 0.45 * rgb);
	if (creeps > 0.5) {
		// metal that has not set. (Its lamps say how hot it is: with the fire out a skin grows over it)
		body = vec3(0.0);
		shine = molten(uv * vec2(textureSize(atlas, 0)), clamp(0.25 + 0.45 * own.y + 0.4 * own.x, 0.0, 1.0), works_clock);
		return;
	}
	rgb *= whose;
	body = rgb * (1.0 - 0.5 * own.z);
	shine += body * on * (0.3 + 2.2 * own.y);
	body *= 1.0 - on;
	// what is polished, or wet, has the fire in it
	if (own.w > 0.3 && finery > 0.5) {
		vec3 at = whole_square(uv);
		shine += glint(at, n, normalize(at - eye), own.w, hash12(floor(uv * vec2(textureSize(atlas, 0))))) * (0.06 + 0.5 * rgb) * (1.0 - on);
	}
}
