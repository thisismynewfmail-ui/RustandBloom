// Fractures that spread through a thing as it is worked at: from the middle of a face, and of every metre of a larger one.
shader_type spatial;
render_mode unshaded, cull_back, shadows_disabled, depth_draw_never;

uniform float done : hint_range(0.0, 1.0) = 0.0;
varying vec3 at;
varying vec3 nrm;

float hash(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

void vertex() {
	at = VERTEX;
	nrm = NORMAL;
}

void fragment() {
	vec3 a = abs(nrm);
	vec2 uv = a.x > 0.5 ? at.zy : (a.y > 0.5 ? at.xz : at.xy);
	uv = fract(uv);
	vec2 t = floor(uv * 32.0);
	// ridges between jittered cells make branching lines
	vec2 g = t / 7.0;
	float f1 = 9.0, f2 = 9.0;
	for (int y = -1; y <= 1; y++) {
		for (int x = -1; x <= 1; x++) {
			vec2 c = floor(g) + vec2(float(x), float(y));
			float d = length(c + vec2(hash(c), hash(c + 17.0)) - g);
			if (d < f1) { f2 = f1; f1 = d; } else if (d < f2) { f2 = d; }
		}
	}
	float line = f2 - f1;
	float reach = length(uv - 0.5) * 1.35 + hash(t) * 0.12;
	if (line > 0.26 || reach > done * 1.15) discard;
	// dark in the middle, with a pale lip where it has splintered: it can be seen on coal and on chalk
	bool lip = line > 0.17;
	ALBEDO = lip ? vec3(0.78, 0.74, 0.70) : vec3(0.03, 0.02, 0.05);
	ALPHA = lip ? 0.30 : 0.80;
}
