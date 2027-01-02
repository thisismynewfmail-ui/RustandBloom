// A face in the realism mode. Nothing of it is a picture: eyes, lids, lashes, brows, nose and mouth are worked out for every dot of it, out of how this face is made (`bloom_core::body::real`
// says so once) and what goes on in it just now (`FaceState`, whenever that changes). So it is as sharp from a hand's breadth as it is across a street, and it costs nobody a canvas.
//
// UV is centimetres on a head of the usual size: across from the middle of the face, their right above nought, and up from the eyes. One eye is drawn, and the other is the same seen in a
// mirror; only the lights in them are on the same side in both.
shader_type spatial;
render_mode cull_disabled, specular_disabled, ambient_light_disabled;
#include "res://shaders/person_real.gdshaderinc"

// ---- how it is made
uniform vec3 skin : source_color = vec3(0.98, 0.87, 0.80);
uniform vec3 deep : source_color = vec3(0.86, 0.62, 0.55);   // its shade
uniform vec3 rose : source_color = vec3(0.98, 0.62, 0.56);   // where blood is near
uniform vec3 line : source_color = vec3(0.50, 0.24, 0.20);   // what is drawn in it: a nose, a lip, a fold
uniform vec3 lash : source_color = vec3(0.17, 0.10, 0.09);
uniform vec3 hair : source_color = vec3(0.60, 0.28, 0.10);
uniform vec3 iris_r : source_color = vec3(0.35, 0.62, 0.38);
uniform vec3 iris_l : source_color = vec3(0.35, 0.62, 0.38);
uniform vec4 lip : source_color = vec4(0.86, 0.47, 0.45, 0.35); // and how much of that colour is on them
uniform vec4 shadow : source_color = vec4(0.80, 0.42, 0.40, 0.18); // the same of the lids
uniform vec4 eye_a = vec4(4.02, 2.20, 1.46, 1.26);  // from the middle to an eye; half as wide as it is; how far it opens up and down
uniform vec4 eye_b = vec4(0.15, 1.50, 1.78, 0.95);   // how much it slants; the iris, half as wide and as high; how heavy the lashes are
uniform vec4 eye_c = vec4(0.52, 0.80, 0.7, 0.0);    // how far they go out past it; the fold over the lid; the lower ones; paint round it
uniform vec4 brow_a = vec4(3.10, 0.20, 0.40, 3.9);  // the brow: how high over the eye, how thick, how arched, how long
uniform vec4 mouth_a = vec4(-5.52, 1.08, 0.35, 0.0); // the mouth: how low, half as wide as it is, how full; a man's 1 or a woman's 0
uniform vec4 nose_a = vec4(-3.12, 0.42, 0.0, 0.0);   // the nose: how low, how much of it is drawn; years 0..1; a child's 1
uniform sampler2D marks : source_color, filter_linear_mipmap, repeat_disable, hint_default_transparent; // what is on it for good: freckles, scars, paint, a beard's shadow

// ---- and what goes on in it. Pairs are their right, their left
uniform vec4 gaze = vec4(0.0);
uniform vec4 lids = vec4(1.0, 1.0, 0.0, 0.0);       // open, and how far the lower ones are up
uniform vec4 brows = vec4(0.0);                     // raised, and turned in
uniform vec4 lips = vec4(0.22, 0.0, 0.3, 0.0);      // smile, open, wide, teeth
uniform vec4 more = vec4(0.0, 0.0, 0.5, 0.5);       // smirk, a broken jaw, pupils
uniform vec4 blood = vec4(0.0);                     // blush, pallor, blue, yellow
uniform vec4 signs = vec4(0.0);                     // tired, tears, sweat, the clock they run by
uniform vec4 harm = vec4(0.0);                      // bruised, gone
uniform vec4 runs = vec4(0.0);                      // from the nose, from the mouth; what light is in the eyes: 0 as usual, 1 hearts, 2 rings, 3 none; dirt

varying vec2 at;
varying float before_one_; // is that in the face, or is it the neck that goes with it?

void vertex() {
	THIN_IN_SHADOW
	STAND
	at = UV;
	POSITION = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	POSITION.xy *= inset.x;
	POSITION.z = mix(POSITION.z, POSITION.w, inset.y);
}

// How much of a dot is inside of something, told how far it is from its edge (below nought: inside), and how large a dot is.
float in_(float d, float px) {
	return clamp(0.5 - d / px, 0.0, 1.0);
}
// A line half as thick as `h`. (One that is thinner than a dot is paler, and not as broad as one.)
float pen(float d, float h, float px) {
	return clamp(0.5 - (abs(d) - h) / px, 0.0, 1.0) * min(1.0, 2.0 * h / px + 0.12);
}
// A hair, thick where it grows and nothing at its end.
float hair_at(vec2 p, vec2 a, vec2 b, float h, float px) {
	vec2 d = b - a;
	float t = clamp(dot(p - a, d) / max(dot(d, d), 1e-5), 0.0, 1.0);
	return pen(length(p - a - d * t), h * (1.0 - t), px) * step(0.0, 1.0 - t);
}
// A wedge with a point: as thick as `h` to either side where it grows.
float thorn(vec2 p, vec2 a, vec2 b, float h, float px) {
	vec2 d = b - a;
	float l = max(length(d), 1e-4);
	d /= l;
	vec2 q = vec2(dot(p - a, d), dot(p - a, vec2(-d.y, d.x)));
	// (a little bent, as hairs are)
	q.y += 0.10 * q.x * (1.0 - q.x / l);
	return in_(abs(q.y) - h * (1.0 - clamp(q.x / l, 0.0, 1.0)), px) * in_(q.x - l, px) * in_(-q.x, px);
}
float bell(float x) {
	return exp(-x * x);
}
void lay(inout vec3 c, vec3 on, float a) {
	c = mix(c, on, clamp(a, 0.0, 1.0));
}

// The lines of an eye at a place across it, -1 at the nose and 1 at the temple.
float corner(float t) {
	return mix(-0.52, 0.02 + eye_b.x, 0.5 + 0.5 * t);
}
float upper(float t) {
	// (it rises steeply from the nose, is highest before the middle, and comes down slowly)
	float s = t + 0.16 * (1.0 - t * t);
	return corner(t) + eye_a.z * (1.0 - pow(abs(s), 2.7));
}
float lower(float t) {
	float s = t - 0.10 * (1.0 - t * t);
	return corner(t) - eye_a.w * (1.0 - pow(abs(s), 3.2));
}

// An eye. `q`: across from its middle towards the temple, and up; `m`: -1 if that is their left, for what is not to be seen in a mirror.
void eye(inout vec3 c, inout float wet, vec2 q, float m, int i, float px) {
	float open = i == 0 ? lids.x : lids.y, squint = i == 0 ? lids.z : lids.w;
	float hit = i == 0 ? harm.x : harm.y, gone = i == 0 ? harm.z : harm.w;
	vec2 look = i == 0 ? gaze.xy : gaze.zw;
	vec3 iris = i == 0 ? iris_r : iris_l;
	float a = eye_a.y, past = q.x / a, t = clamp(past, -1.0, 1.0);
	if (abs(q.x) > a + 3.2 || abs(q.y) > 5.5) return;
	// what has been done to it: dark round it, swollen, shut
	if (hit > 0.03 || gone > 0.5) {
		float r = length(vec2(q.x / (a + 0.9), (q.y - 0.1) / 2.7));
		lay(c, gone > 0.5 ? vec3(0.10, 0.012, 0.020) : mix(vec3(0.46, 0.13, 0.16), vec3(0.15, 0.045, 0.13), smoothstep(0.6, -0.8, q.y)), smoothstep(1.05, 0.35, r) * (gone > 0.5 ? 0.85 : 0.72 * hit));
		if (gone > 0.5 || hit > 0.62) open = 0.0;
	}
	bool glad = lips.x > 0.55 && squint > 0.4 && open < 0.55;
	float o = clamp(open, 0.0, 1.3);
	float rest = upper(t), foot = lower(t);
	// where the lids meet: low, and bent downwards; or, in somebody who is laughing, upwards
	float meet = glad ? corner(t) + eye_a.z * 0.50 * (1.0 - pow(abs(t), 2.2)) - 0.10 : corner(t) - eye_a.w * 0.64 * (1.0 - pow(abs(t), 2.3));
	float shut = glad ? 1.0 : smoothstep(0.22, 0.05, o);
	float top = o <= 1.0 ? mix(meet, rest, glad ? 0.0 : o) : rest + (o - 1.0) * 1.2 * (1.0 - t * t);
	foot = mix(foot, mix(foot, rest, 0.52), squint * 0.72 * (1.0 - t * t * 0.4));
	top = max(top, foot + 0.02);

	// how heavy the lashes are there: a point at the nose, a wedge over the eye, and on past it to a point again
	float much = eye_b.w, man = mouth_a.w, wing = eye_c.x;
	float body = much * mix(0.04, 0.64, smoothstep(-1.04, -0.12, past)) * mix(1.0, 0.84, smoothstep(0.35, 1.0, past)) * mix(1.0, 0.50, shut);

	// the lid: where it has come down one sees it, and the fold over it. Blood is near there, and paint, if anybody has put it on
	float fold = mix(top, rest, 0.72) + body + 0.34 + 0.16 * (1.0 - t * t);
	float lid = bell((q.x - 0.30) / (a * 0.98)) * smoothstep(fold + 1.0, fold - 0.5, q.y) * smoothstep(top - 0.6, top + 0.1, q.y);
	lay(c, rose, lid * 0.42);
	lay(c, shadow.rgb, lid * shadow.a);
	lay(c, rose, 0.34 * bell((q.x - a * 0.86) / 1.25) * bell((q.y + 0.9) / 1.0) + 0.16 * bell((q.x - a * 0.3) / 1.9) * bell((q.y + 2.0) / 0.8));
	float ends = smoothstep(-0.86, -0.20, past) * smoothstep(1.20, 0.55, past);
	lay(c, line, pen(q.y - fold, 0.030 + 0.030 * smoothstep(-0.6, 0.5, t), px) * ends * eye_c.y * (1.0 - 0.45 * shut));
	if (signs.x > 0.1) lay(c, mix(deep, vec3(0.30, 0.16, 0.26), 0.4), signs.x * 0.42 * bell(q.x / a) * bell((q.y - foot + 0.62) / 0.34));

	float seen = in_(abs(q.x) - a, px) * in_(q.y - top - 0.03, px) * in_(foot - q.y, px) * (1.0 - shut);
	if (seen > 0.0) {
		vec3 e = mix(vec3(0.935, 0.915, 0.920), vec3(0.93, 0.80, 0.36), blood.w * 0.6);
		lay(e, vec3(0.90, 0.42, 0.40), max(hit * 0.5, signs.y * 0.22));
		// (the lid throws its shadow on it, with an edge, and the corners are dimmer)
		lay(e, vec3(0.60, 0.53, 0.64), 0.74 * smoothstep(0.50, 0.38, top - q.y) + 0.22 * smoothstep(0.55, 1.0, abs(t)));
		vec2 r = eye_b.yz;
		vec2 mid = vec2(-0.12 - look.x * 0.95 * m, 0.06 + look.y * 0.60 - (1.0 - min(o, 1.0)) * 0.20);
		vec2 v = (q - mid) / r;
		float d = length(v), edge = px / r.x;
		float inside = in_(d - 1.0, edge);
		if (inside > 0.0) {
			float l = dot(iris, vec3(0.30, 0.59, 0.11));
			vec3 full = clamp(mix(vec3(l), iris, 1.55), 0.0, 1.0);
			vec3 dark = mix(full * (0.13 + 0.10 * l), vec3(0.16, 0.07, 0.10), 0.35);
			// (what light does in it: a brown one goes to gold, a green one to lime, a blue one to the colour of shallow water)
			vec3 clear = mix(full * 1.14 + 0.06, mix(vec3(0.60, 0.96, 1.0), vec3(1.0, 0.88, 0.26), smoothstep(-0.30, 0.10, iris.r + iris.g * 0.30 - iris.b)), 0.48);
			// its own colour, deep above and full below; a lens of light at its foot, with an edge to it
			vec3 k = mix(full * 0.62, full * 1.04, smoothstep(0.55, -0.40, v.y));
			float lens = in_(length((v - vec2(0.0, -0.84)) / vec2(0.74, 0.50)) - 1.0, edge * 2.0);
			k = mix(k, clear, lens * 0.92);
			k = mix(k, mix(clear, vec3(1.0, 0.99, 0.80), 0.66), in_(length((v - vec2(0.02, -0.98)) / vec2(0.52, 0.30)) - 1.0, edge * 3.0) * 0.9);
			// threads that run to the middle
			float ray = atan(v.x, v.y);
			k *= 1.0 - 0.20 * smoothstep(0.1, 0.8, sin(ray * 13.0 + 2.0 * sin(ray * 4.0))) * smoothstep(0.40, 0.60, d) * smoothstep(1.0, 0.74, d);
			// the pupil: an upright oval, with a paler ring round it
			float pu = 0.78 + 0.44 * (i == 0 ? more.z : more.w);
			float p = length((v - vec2(0.0, 0.10)) / (vec2(0.31, 0.50) * pu));
			k = mix(k, full * 1.18 + 0.05, 0.40 * smoothstep(1.50, 1.30, p) * smoothstep(1.05, 1.20, p) * smoothstep(0.3, -0.4, v.y));
			k = mix(k, dark * 0.66, in_(p - 1.0, edge * 3.0));
			// the shade of the lid lies across the upper half of it like a veil, with an edge
			float veil = in_(0.20 + 0.12 * cos(v.x * 2.6) + 0.03 * sin(v.x * 6.0 + 1.0) - v.y, edge * 1.5);
			k = mix(k, mix(dark * 1.2, vec3(0.36, 0.36, 0.42) * (0.35 + 0.75 * l), 0.58), veil * 0.84);
			// and a ring of its own dark round it
			k = mix(k, dark * 0.9, smoothstep(0.84 - edge, 0.96, d) * mix(0.62, 1.0, smoothstep(-0.7, 0.3, v.y)));
			if (runs.z > 2.5) k = mix(k, vec3(0.34, 0.36, 0.40), 0.5);
			e = mix(e, k, inside);
		}
		// the light in it, on the left of the picture in both
		vec2 u = vec2(v.x * m, v.y);
		float gl = 0.0;
		if (runs.z < 0.5) {
			gl = max(in_(length((u - vec2(0.66, 0.26)) / vec2(0.25, 0.22)) - 1.0, edge * 4.0), in_(length((u - vec2(-0.60, -0.46)) / vec2(0.12, 0.105)) - 1.0, edge * 9.0) * 0.95);
		} else if (runs.z < 1.5) {
			vec2 h = (u - vec2(0.44, 0.30)) / 0.34;
			h.y -= 0.10 + 0.55 * sqrt(abs(h.x)) * step(abs(h.x), 1.2) - 0.30;
			gl = in_(length(h * vec2(1.0, 1.05)) - 0.80, edge * 2.8);
		} else if (runs.z < 2.5) {
			gl = smoothstep(0.35, 0.65, abs(fract(d * 2.6 - atan(v.y, v.x) / 6.2832 + signs.w * 0.3) - 0.5) * 2.0) * in_(d - 0.9, edge) * 0.8;
		}
		e = mix(e, vec3(1.0), gl);
		wet = max(wet, seen);
		c = mix(c, e, seen);
	}

	// the lashes: the wedge, and its end drawn out past the eye to a point; two that stand up from it, and the edge of the eye turning down at the temple
	float end = a + 0.95 * wing, far = clamp((q.x - a) / max(end - a, 0.01), 0.0, 1.0), turn = glad || shut < 0.5 ? 1.0 : -0.5;
	float under_ = q.x < a ? top - 0.04 : corner(1.0) + 0.16 * turn * wing * far;
	float over = q.x < a ? top + body : mix(corner(1.0) + body, corner(1.0) + 0.20 * turn * wing, pow(far, 0.70));
	float ink = in_(q.y - over, px) * in_(under_ - q.y, px) * in_(-q.x - a * 1.02, px) * in_(q.x - end, px);
	// (and at the nose it runs on a little, down, to nothing)
	ink = max(ink, thorn(q, vec2(-a * 0.96, corner(-1.0) + 0.10 * (1.0 - shut)), vec2(-a - 0.30, corner(-1.0) - 0.20), 0.055 * much, px) * (1.0 - shut));
	if (wing > 0.02) {
		float ride = top - rest, w = sqrt(wing) * much;
		ink = max(ink, thorn(q, vec2(a * 0.74, upper(0.74) + body * 0.42 + ride), vec2(a + 0.62 * w, upper(0.74) + body * 0.6 + 0.66 * w * turn + ride), 0.25 * much, px));
		ink = max(ink, thorn(q, vec2(a * 0.44, upper(0.44) + body * 0.62 + ride), vec2(a * 0.44 + 0.62 * w, upper(0.44) + body + 0.40 * w * turn + ride), 0.19 * much, px));
		ink = max(ink, thorn(q, vec2(a - 0.02, corner(1.0) + 0.14), vec2(a * 0.90, corner(0.90) - 0.44 * (1.0 - shut)), 0.10 * much, px) * (1.0 - shut));
	}
	// (warm where it is thin)
	lay(c, mix(lash, line, 0.50 * smoothstep(-0.2, -1.0, past) + 0.15 * far), ink);
	// under it hardly a line, and two short ones towards the temple
	float below = pen(q.y - foot, 0.024 + 0.02 * eye_c.w, px) * smoothstep(-0.10, 0.80, past) * in_(abs(q.x) - a, px) * 0.55 * (1.0 - shut);
	float low = eye_c.z * (1.0 - shut);
	if (low > 0.02) for (int j = 0; j < 2; j++) {
		float u = 0.52 + 0.24 * float(j);
		float y = lower(u) + foot - lower(t);
		below = max(below, hair_at(q, vec2(a * u - 0.05, y + 0.10), vec2(a * u + 0.15 + 0.06 * float(j), y - 0.28 * low), 0.066, px) * in_(q.y - foot, px) * 0.9);
	}
	lay(c, mix(lash, line, 0.25), below);
	if (eye_c.w > 0.02) lay(c, lash, eye_c.w * 0.5 * pen(q.y - foot, 0.07, px) * smoothstep(-0.8, 0.5, past) * in_(abs(q.x) - a, px));
}

void brow(inout vec3 c, vec2 q, int i, float px) {
	float lift = i == 0 ? brows.x : brows.y, turn = i == 0 ? brows.z : brows.w;
	float open = i == 0 ? lids.x : lids.y;
	float t = (q.x + brow_a.w * 0.52) / brow_a.w;
	if (t < -0.15 || t > 1.15) return;
	float s = clamp(t, 0.0, 1.0);
	float y = brow_a.x + lift * 0.80 - (1.0 - min(open, 1.0)) * 0.30 + brow_a.z * (1.0 - pow(abs(s - 0.58) / 0.58, 2.0)) * mix(1.0, 0.5, abs(turn));
	// (its inner end down in anger, up in worry)
	y += -turn * 0.95 * pow(1.0 - s, 1.25) - 0.30 * s * s + turn * 0.18 * s;
	float h = brow_a.y * mix(0.30, 1.0, smoothstep(0.0, 0.26, s)) * mix(1.0, 0.10, smoothstep(0.34, 1.0, s));
	float d = abs(q.y - y) - h;
	float a = in_(max(d, max(-t, t - 1.0) * brow_a.w), px);
	lay(c, mix(hair, lash, 0.30), a * 0.96);
	lay(c, lash, a * 0.75 * smoothstep(0.30 * h, 0.95 * h, y - q.y));
}

void mouth(inout vec3 c, vec2 p, float px) {
	float smile = lips.x, open = max(lips.y, more.y > 0.4 ? 0.55 : 0.0), teeth = lips.w;
	float w = mouth_a.y * mix(0.72, 1.55, lips.z) * (1.0 + 0.18 * smile) * (1.0 - 0.25 * open * (1.0 - lips.z));
	vec2 q = p - vec2(more.x * 0.35 + (more.y > 0.4 ? 0.7 : 0.0), mouth_a.x);
	if (abs(q.x) > w + 1.2 || abs(q.y) > 3.2) return;
	float t = q.x / w, s = clamp(t, -1.0, 1.0), e = s * s;
	// the line between the lips: its ends up or down, and a small bow in the middle of it
	float mid = smile * 0.42 * (e - 0.45) + 0.045 * (bell(s / 0.42) - 1.25 * bell(s / 0.16)) * (1.0 - open) + more.x * 0.16 * s;
	float gape = max(open * 1.75, teeth * 0.62) * pow(max(1.0 - e, 0.0), 0.62);
	float top = mid + gape * (smile > 0.3 ? 0.16 : 0.36), foot = mid - gape * (smile > 0.3 ? 0.84 : 0.64);
	float full = mouth_a.z;
	// the lips: a breath of colour, more of it on the lower one
	float a = lip.a;
	float up = in_(q.y - top - 0.24 * (0.6 + full) * (1.0 - e) * (1.0 - 0.35 * bell(s / 0.2)), px * 2.0) * in_(top - q.y, px) * in_(abs(t) - 0.94, px / w);
	float lo = in_(foot - 0.40 * (0.55 + full) * (1.0 - e) - q.y, px * 2.5) * in_(q.y - foot, px) * in_(abs(t) - 0.86, px / w);
	vec3 red = mix(lip.rgb, vec3(0.36, 0.40, 0.62), blood.z * 0.7);
	lay(c, red, up * a * 0.82 + lo * a);
	lay(c, mix(c, vec3(1.0), 0.5), lo * a * 0.7 * bell((q.x + 0.18) / 0.34) * bell((q.y - foot + 0.19 * (0.55 + full)) / 0.075));
	// under the lower one it is in shade
	lay(c, deep, 0.50 * bell(q.x / (w * 0.52)) * bell((q.y - foot + 0.52 + 0.20 * full) / 0.11) * (1.0 - 0.4 * open));
	if (gape > 0.03) {
		float inside = in_(q.y - top, px) * in_(foot - q.y, px) * in_(abs(t) - 1.0, px / w);
		vec3 k = vec3(0.145, 0.030, 0.040);
		lay(k, vec3(0.62, 0.19, 0.20), in_(length((q - vec2(0.0, foot - 0.10)) / vec2(w * 0.66, gape * 0.52 + 0.08)) - 1.0, px * 2.0) * step(0.25, open));
		float row = max(teeth, step(0.25, smile) * step(0.18, open) * 0.9);
		lay(k, vec3(0.93, 0.91, 0.90), row * in_(top - 0.30 * (1.0 - 0.5 * e) * min(1.0, gape * 1.4) - q.y, px));
		if (teeth > 0.5 && open < 0.45) { lay(k, vec3(0.90, 0.88, 0.88), 1.0); lay(k, vec3(0.42, 0.28, 0.30), pen(q.y - (top + foot) * 0.5, 0.022, px)); }
		lay(c, k, inside);
		lay(c, line, max(pen(q.y - top, 0.050, px), pen(q.y - foot, 0.030, px) * 0.7) * in_(abs(t) - 1.0, px / w));
	} else {
		// closed it is one stroke, thicker in the middle of each half and nothing at its ends
		float h = 0.032 + 0.044 * (1.0 - e) * (0.65 + 0.35 * smoothstep(0.05, 0.4, abs(s)));
		lay(c, mix(line, lash, 0.35), pen(q.y - mid, h, px) * smoothstep(1.06, 0.84, abs(t)));
	}
	// and the corners, when there is something to them
	lay(c, line, 0.55 * abs(smile) * pen(length((vec2(abs(q.x) - w * 1.02, q.y - mid - 0.02)) * vec2(1.0, 0.8)), 0.05, px));
}

void fragment() {
	if (upstairs > 0.5) discard;
	vec2 p = at;
	float px = max(max(length(dFdx(p)), length(dFdy(p))), 1e-4);
	vec3 n = normalize(world_n) * (FRONT_FACING ? 1.0 : -1.0);
	vec3 c = skin;
	float wet = 0.0;
	// (a face is before one; what goes round to the ears is only skin)
	float front = smoothstep(10.4, 7.0, length(p * vec2(1.0, 0.72)));
	before_one_ = smoothstep(-10.5, -8.5, p.y) * step(p.y, 20.0);
	c = mix(c, vec3(0.88, 0.86, 0.84) * dot(c, vec3(0.34)) * 1.16, blood.y * 0.62);
	lay(c, vec3(0.62, 0.66, 0.84), blood.z * 0.28);
	lay(c, vec3(0.90, 0.76, 0.34), blood.w * 0.30);
	float warm = 1.0 - 0.8 * blood.y;
	float ax = abs(p.x);
	// blood under it: high on the cheeks, over the nose, at the chin; and more of it when they blush
	float cheek = bell((ax - 4.9) / 2.05) * bell((p.y + 2.55) / 1.25);
	lay(c, rose, (0.30 + 0.16 * nose_a.w) * cheek * warm * front);
	lay(c, rose, 0.20 * warm * bell(p.x / 1.5) * bell((p.y - nose_a.x - 0.5) / 1.0));
	lay(c, rose, 0.12 * warm * bell(p.x / 2.0) * bell((p.y + 8.3) / 0.9));
	if (blood.x > 0.02) {
		lay(c, mix(rose, vec3(0.98, 0.33, 0.33), 0.55), blood.x * 0.62 * max(bell((ax - 4.8) / 2.3) * bell((p.y + 2.4) / 1.2), 0.5 * bell(p.x / 2.2) * bell((p.y + 1.9) / 0.9)));
		if (blood.x > 0.6) for (int j = -1; j < 2; j++) lay(c, vec3(0.86, 0.28, 0.30), (blood.x - 0.6) * 1.6 * hair_at(vec2(ax, p.y), vec2(5.2 + float(j) * 0.72, -1.95), vec2(4.72 + float(j) * 0.72, -2.85), 0.05, px));
	}
	// what years have drawn
	float old = nose_a.z;
	if (old > 0.03) {
		lay(c, deep, old * 0.8 * hair_at(vec2(ax, p.y), vec2(1.55, nose_a.x - 0.2), vec2(2.75, -5.3), 0.10, px * 2.0));
		for (int j = 0; j < 2; j++) lay(c, deep, old * 0.7 * hair_at(vec2(ax, p.y), vec2(eye_a.x + eye_a.y + 0.5, 0.2 - 0.6 * float(j)), vec2(eye_a.x + eye_a.y + 1.5, 0.5 - 0.95 * float(j)), 0.055, px));
		if (old > 0.3) for (int j = 0; j < 3; j++) lay(c, deep, (old - 0.3) * 0.9 * pen(p.y - 5.2 - float(j) * 0.95 - 0.12 * cos(p.x * 1.2 + float(j)), 0.035, px) * smoothstep(3.8, 2.0, ax));
	}
	// a nose: the shade under its tip, and a stroke on the side the light does not come from
	vec2 o = p - vec2(0.0, nose_a.x);
	lay(c, line, nose_a.y * 1.35 * max(hair_at(o, vec2(-0.10, -0.06), vec2(-0.03, 0.44), 0.060, px), hair_at(o, vec2(-0.10, -0.05), vec2(0.20, 0.00), 0.055, px)));
	lay(c, deep, 0.42 * bell(o.x / 0.55) * bell((o.y + 0.16) / 0.16));
	lay(c, mix(skin, vec3(1.0), 0.6), 0.55 * bell((o.x - 0.10) / 0.16) * bell((o.y - 0.62) / 0.26));
	if (mouth_a.w > 0.3) lay(c, deep, mouth_a.w * 0.55 * hair_at(p, vec2(-0.62, nose_a.x + 0.35), vec2(-0.42, 0.6), 0.10, px * 2.5));
	vec4 m = texture(marks, vec2(0.5 + p.x / 20.0, 0.5 - p.y / 20.0));
	lay(c, m.rgb, m.a * front);
	mouth(c, p, px);
	// (the one at the left of the picture is their right)
	float s = p.x >= 0.0 ? 1.0 : -1.0;
	int i = p.x >= 0.0 ? 0 : 1;
	vec2 q = vec2(ax - eye_a.x, p.y);
	eye(c, wet, q, s, i, px);
	brow(c, q, i, px);
	if (signs.y > 0.2) {
		float way = fract(signs.w * 0.22 + 0.37 * float(i)), x = q.x - 0.35;
		lay(c, vec3(0.80, 0.90, 1.0), signs.y * 0.42 * pen(x + 0.10 * sin(p.y * 1.3), 0.13, px) * smoothstep(-1.1, -1.5, p.y) * smoothstep(-8.6, -7.0, p.y));
		lay(c, vec3(0.95, 0.98, 1.0), signs.y * in_(length(vec2(x + 0.10 * sin(p.y * 1.3), (p.y + 1.6 + way * 6.0) * 0.72)) - 0.20, px));
	}
	if (signs.z > 0.3) for (int j = 0; j < 3; j++) {
		vec2 b = vec2(float(j) * 4.3 - 5.3, 5.6 - float(j % 2) * 1.9 - fract(signs.w * 0.12 + float(j) * 0.31) * 3.4);
		lay(c, vec3(0.90, 0.96, 1.0), (signs.z - 0.3) * 1.2 * in_(length((p - b) * vec2(1.25, 0.86)) - 0.19, px));
	}
	if (runs.x > 0.1) lay(c, vec3(0.42, 0.018, 0.022), pen(p.x - 0.34 - 0.06 * sin(p.y * 2.2), 0.14 + 0.10 * runs.x, px) * in_(p.y - nose_a.x - 0.05, px) * in_(nose_a.x - 1.2 - 3.0 * runs.x - p.y, px));
	if (runs.y > 0.1) lay(c, vec3(0.42, 0.018, 0.022), max(pen(p.x + 0.85 - 0.08 * sin(p.y * 1.9), 0.12 + 0.10 * runs.y, px) * in_(p.y - mouth_a.x, px), pen(p.y - mouth_a.x, 0.07, px) * in_(ax - 1.3, px)));
	if (runs.w > 0.06) {
		float g = soft_noise(p * 0.9 + 3.0) * 0.6 + soft_noise(p * 2.3) * 0.4;
		lay(c, vec3(0.22, 0.16, 0.11), smoothstep(1.0 - runs.w * 0.8, 1.0, g + 0.25) * 0.55 * front * (1.0 - wet));
	}
	c *= COLOR.rgb;
	float edge = 1.0 - clamp(dot(n, normalize(CAMERA_POSITION_WORLD - wpos)), 0.0, 1.0);
	c *= mix(vec3(1.0), vec3(0.93, 0.74, 0.70), smoothstep(0.30, 0.95, edge) * 0.72 * (1.0 - 0.45 * front));
	float laid = laid_on(c, p * 12.0);
	lie_on(c, n, floor(p * 9.0), weathered.xyz * vec3(1.0, 0.4, 0.7));
	ALBEDO = c;
	ROUGHNESS = 1.0;
	NORMAL = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);
	LIGHT_VERTEX = VERTEX + NORMAL * OFF_THE_SKIN;
	// (light is laid over a face as if it were flatter than it is, and nobody has the shadow of their own nose across it: which way it looks is written down like that, `bloom_sculpt::head`)
	vec3 about = shade_of(c, n, CAMERA_POSITION_WORLD, SKIN);
	EMISSION = c * about * (1.0 + 0.20 * wet) + max(wash.rgb - 1.0, vec3(0.0)) * laid;
}

void light() {
	float own = LIGHT_IS_DIRECTIONAL ? mix(SKIN_RELIEF, shadow_relief, before_one_) * lamp_from.w : 0.0;
	float shade = mix(shaded(ATTENUATION), 1.0, own) * (LIGHT_IS_DIRECTIONAL ? cloud : 1.0);
	float lit = lit_by(dot(NORMAL, LIGHT) + 0.04, 0.11);
	float band = lit * (1.0 - lit) * 4.0 * shade;
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * (vec3(lit * shade) + vec3(0.11, 0.010, 0.0) * band);
}
