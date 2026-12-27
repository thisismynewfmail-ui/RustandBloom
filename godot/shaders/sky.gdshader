// Square sun, pixel moon, block stars, drifting high ice, the odd aurora.
shader_type sky;

uniform vec3 zenith : source_color = vec3(0.24, 0.46, 0.86);
uniform vec3 horizon : source_color = vec3(0.70, 0.84, 0.97);
uniform vec3 glow : source_color = vec3(1.0, 0.72, 0.42); // colour round a low sun
uniform float glow_amount = 0.0;
uniform vec3 sun_dir = vec3(0.3, 0.8, 0.2);
uniform vec3 sun_color : source_color = vec3(1.0, 0.96, 0.84);
uniform float sun_shown = 1.0;
uniform vec3 moon_dir = vec3(-0.3, 0.6, 0.2);
uniform float moon_phase = 0.5; // 0 new .. 0.5 full .. 1 new
uniform float stars = 0.0;
uniform float overcast = 0.0;
uniform vec3 overcast_color : source_color = vec3(0.62, 0.66, 0.70);
uniform float flash = 0.0;
uniform float clock = 0.0;
uniform float aurora = 0.0;
uniform float murk = 0.0;      // fog, sand or ash between here and there
uniform vec3 murk_color : source_color = vec3(0.7);
uniform float bow = 0.0;       // sun in front of the rain

float hash21(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}
float noise(vec2 p) {
	vec2 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash21(i), hash21(i + vec2(1, 0)), f.x), mix(hash21(i + vec2(0, 1)), hash21(i + vec2(1, 1)), f.x), f.y);
}
// position on a square facing `d`
vec2 plate(vec3 e, vec3 d) {
	vec3 r = normalize(cross(vec3(0.0, 1.0, 0.0001), d));
	vec3 u = cross(d, r);
	return vec2(dot(e, r), dot(e, u)) / max(dot(e, d), 0.001);
}

void sky() {
	vec3 e = EYEDIR;
	float h = clamp(e.y, -1.0, 1.0);
	float g = pow(1.0 - clamp(h, 0.0, 1.0), 3.2);
	vec3 c = mix(zenith, horizon, g);
	float toward = max(dot(normalize(e.xz + 1e-5), normalize(sun_dir.xz + 1e-5)), 0.0);
	float low = pow(1.0 - clamp(abs(h), 0.0, 1.0), 5.0);
	c = mix(c, glow, clamp(glow_amount * low * (0.35 + 0.65 * toward * toward), 0.0, 1.0));
	c += glow * glow_amount * 0.35 * pow(max(dot(e, sun_dir), 0.0), 6.0);

	if (h > -0.05) {
		if (stars > 0.01) {
			// a cube map of cells so stars stay square everywhere
			vec3 a = abs(e);
			vec2 p; float side;
			if (a.y >= a.x && a.y >= a.z) { p = e.xz / a.y; side = 1.0; }
			else if (a.x >= a.z) { p = e.zy / a.x; side = 2.0 + sign(e.x); }
			else { p = e.xy / a.z; side = 6.0 + sign(e.z); }
			vec2 id = floor(p * 170.0);
			float r = hash21(id + side * 57.0);
			vec2 q = abs(fract(p * 170.0) - 0.5);
			float s = step(0.9935, r) * step(max(q.x, q.y), 0.18 + 0.30 * fract(r * 911.0));
			float tw = 0.65 + 0.35 * sin(clock * (1.0 + 3.0 * fract(r * 77.0)) + r * 100.0);
			vec3 sc = mix(vec3(0.75, 0.85, 1.0), vec3(1.0, 0.86, 0.70), fract(r * 333.0));
			// the band of the galaxy
			float band = exp(-pow(dot(e, normalize(vec3(0.5, 0.35, -0.6))) * 3.2, 2.0));
			float dust = noise(p * 9.0 + side) * noise(p * 23.0 + side);
			// (in grains, like the stars: a smear of light has no place in a sky of squares)
			float grain = 0.55 + 0.45 * hash21(floor(p * 300.0) + side * 13.0);
			c += (s * sc * tw * 1.6 + band * dust * dust * grain * vec3(0.060, 0.056, 0.105)) * stars * (1.0 - overcast);
		}
		if (aurora > 0.01) {
			float x = e.x / (abs(e.z) + 0.35);
			float cur = noise(vec2(x * 3.0 + clock * 0.03, clock * 0.02)) * 2.0 - 1.0;
			float y = h - 0.22 - cur * 0.14;
			float ray = 0.5 + 0.5 * noise(vec2(floor(x * 46.0) + floor(cur * 9.0), clock * 0.4));
			float v = smoothstep(0.0, 0.04, y) * exp(-max(y, 0.0) * 6.5) * ray * smoothstep(0.02, 0.45, -e.z);
			c += mix(vec3(0.10, 0.85, 0.45), vec3(0.55, 0.15, 0.80), clamp(y * 3.0, 0.0, 1.0)) * v * aurora * (1.0 - overcast);
		}
		float hide = 1.0 - overcast * 0.96;
		if (dot(e, sun_dir) > 0.8) {
			vec2 p = plate(e, sun_dir);
			float m = max(abs(p.x), abs(p.y));
			c = mix(c, sun_color * 4.0, step(m, 0.062) * sun_shown * hide);
			c += sun_color * 0.32 * smoothstep(0.17, 0.062, m) * step(0.062, m) * sun_shown * hide;
		}
		if (dot(e, moon_dir) > 0.8) {
			vec2 p = plate(e, moon_dir) / 0.050;
			if (max(abs(p.x), abs(p.y)) < 1.0) {
				vec2 px = floor((p * 0.5 + 0.5) * 12.0);
				float pit = hash21(px + 3.0);
				float edge = (px.x + 0.5) / 12.0;
				float lit = moon_phase < 0.5 ? step(1.0 - moon_phase * 2.0, edge) : step(edge, 2.0 - moon_phase * 2.0);
				vec3 mc = vec3(0.86, 0.89, 0.96) * (pit > 0.80 ? 0.72 : pit > 0.62 ? 0.86 : 1.0);
				c = mix(c, mix(c + 0.012, mc * 1.5, lit), hide * (0.25 + 0.75 * clamp(stars * 1.6, 0.0, 1.0)));
			}
		}
		// thin ice cloud, far above the blocky decks
		vec2 q = e.xz / (h + 0.22) * 5.0;
		q = floor(q * 14.0) / 14.0;
		float ci = noise(q * vec2(0.7, 2.6) + vec2(clock * 0.006, 0.0)) * noise(q * vec2(2.0, 6.5) - clock * 0.004);
		c = mix(c, horizon * 1.12, smoothstep(0.34, 0.70, ci) * 0.24 * smoothstep(0.02, 0.2, h) * (1.0 - overcast));
	}
	if (bow > 0.01 && h > -0.02) {
		// opposite the sun, two and forty degrees round one's own shadow, in flat bands
		float a = degrees(acos(clamp(dot(e, -sun_dir), -1.0, 1.0)));
		vec3 band = vec3(0.0);
		int k = int(floor((a - 38.6) / 0.62));
		if (k >= 0 && k < 6) band = vec3[6](vec3(0.42, 0.22, 0.75), vec3(0.18, 0.42, 0.95), vec3(0.18, 0.78, 0.42), vec3(0.92, 0.88, 0.28), vec3(1.0, 0.56, 0.16), vec3(0.95, 0.22, 0.18))[k];
		int o = int(floor((a - 50.5) / 0.8));
		if (o >= 0 && o < 6) band = 0.30 * vec3[6](vec3(0.95, 0.22, 0.18), vec3(1.0, 0.56, 0.16), vec3(0.92, 0.88, 0.28), vec3(0.18, 0.78, 0.42), vec3(0.18, 0.42, 0.95), vec3(0.42, 0.22, 0.75))[o];
		// inside it the sky is a shade lighter
		c += (band * 0.30 + 0.035 * step(a, 38.6)) * bow * smoothstep(0.55, 0.05, h);
	}
	c = mix(c, overcast_color * (0.80 + 0.25 * g), overcast * (0.86 + 0.10 * g));
	c += flash * vec3(0.75, 0.80, 1.0);
	if (murk > 0.001) {
		// it is thickest along the ground; straight up one still sees the blue of a morning through it
		float hide = clamp(murk * mix(1.9, 0.62, smoothstep(0.0, 0.7, h)), 0.0, 1.0);
		vec3 m = murk_color + sun_color * 0.10 * pow(max(dot(e, sun_dir), 0.0), 7.0) * (1.0 - overcast);
		// and the sun is a coin in it
		float disc = dot(e, sun_dir) > 0.8 ? step(max(abs(plate(e, sun_dir).x), abs(plate(e, sun_dir).y)), 0.062) * sun_shown * (1.0 - overcast) : 0.0;
		c = mix(c, m + sun_color * disc * 0.35 * (1.0 - hide * 0.6), hide);
	}
	COLOR = c;
}
