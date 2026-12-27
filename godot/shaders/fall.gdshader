// Anything that falls or drifts around the viewer: rain, snow, petals, ash, fireflies, sand, sparks.
shader_type spatial;
render_mode cull_disabled, unshaded, shadows_disabled, depth_draw_never, world_vertex_coords;

const int RAIN = 0;
const int SNOW = 1;
const int LEAF = 2;    // petals too
const int FLAKE = 3;   // ash
const int FIREFLY = 4;
const int MOTE = 5;    // pollen and dust in the sun
const int SPLASH = 6;
const int GRIT = 7;    // sand, flying level
const int EMBER = 8;
const int SPORE = 9;

uniform int mode = 0;
uniform float amount = 1.0;    // share of the particles shown
uniform vec3 box = vec3(36.0, 26.0, 36.0);
uniform vec3 velocity = vec3(0.0, -18.0, 0.0);
uniform vec3 travel = vec3(0.0); // integral of velocity, so changes of wind do not jump
uniform float clock = 0.0;
uniform vec3 tint : source_color = vec3(0.72, 0.80, 0.92);
uniform vec3 tint2 : source_color = vec3(0.72, 0.80, 0.92);
uniform float opacity = 0.5;
uniform sampler2D roof : filter_nearest, repeat_disable; // height of whatever is overhead
uniform sampler2D lamps : filter_linear, repeat_disable; // lamplight near the ground there
uniform vec2 roof_origin = vec2(0.0);
global uniform vec3 sky_ambient;
global uniform vec4 sun_state;
global uniform vec3 sun_colour;
global uniform vec4 air;

varying float a;
varying float shine;
varying vec3 light;
varying vec3 own;
varying float torn;

void vertex() {
	vec3 seed = vec3(UV2, COLOR.r);
	float id = COLOR.g;
	vec3 cam = CAMERA_POSITION_WORLD;
	float speed = 0.8 + 0.4 * fract(id * 17.3);
	vec3 p = seed * box + travel * speed;
	if (mode == SNOW || mode == LEAF || mode == FLAKE) {
		p.x += sin(clock * 1.3 + id * 60.0) * 0.8 + sin(clock * 0.6 + id * 23.0) * 0.6;
		p.z += cos(clock * 1.1 + id * 47.0) * 0.8;
	} else if (mode == FIREFLY || mode == MOTE || mode == SPORE || mode == EMBER) {
		p += vec3(sin(clock * 0.5 + id * 60.0), sin(clock * 0.37 + id * 91.0) * 0.6, cos(clock * 0.43 + id * 31.0)) * 1.8;
	} else if (mode == GRIT) {
		p.y += sin(clock * 2.2 + id * 80.0) * 0.5;
	}
	float age = 0.0;
	if (mode == SPLASH) {
		// one drop after another, each somewhere else
		float beat = clock * 5.5 + id * 40.0;
		age = fract(beat);
		float n = floor(beat);
		p.xz = vec2(fract(seed.x + n * 0.618), fract(seed.y + n * 0.383)) * box.xz;
	}
	p = mod(p - cam + box * 0.5, box) - box * 0.5 + cam;
	vec2 ruv = (p.xz - roof_origin) / 64.0;
	float top = textureLod(roof, ruv, 0.0).r;
	bool low = mode == FIREFLY || mode == MOTE || mode == SPORE;
	bool hide = COLOR.b > amount || (p.y < top && mode != SPLASH) || (low && p.y > top + 4.0) || (mode == GRIT && p.y > top + 9.0);
	if (mode == SPLASH) p.y = top + 0.02;
	vec3 view = normalize(p - cam);
	float d = length(p - cam);
	vec3 along = mode == RAIN || mode == GRIT ? normalize(velocity) : vec3(0.0, 1.0, 0.0);
	vec3 right = normalize(cross(view, along) + vec3(1e-4));
	vec3 up = mode == RAIN || mode == GRIT ? -along : cross(right, view);
	float big = 0.6 + 0.8 * fract(id * 31.7);
	vec2 s = vec2(0.012);
	if (mode == RAIN) s = vec2(max(0.0032, d * 0.0009), 0.30 + 0.16 * fract(id * 9.1));
	else if (mode == SNOW) s = vec2(max(0.0125 * big, d * 0.0012));
	else if (mode == LEAF) s = vec2(0.050, 0.036) * big;
	else if (mode == FLAKE) s = vec2(max(0.016 * big, d * 0.0011));
	else if (mode == FIREFLY) s = vec2(0.022);
	else if (mode == GRIT) s = vec2(max(0.0045, d * 0.0010), 0.10 + 0.12 * fract(id * 5.0));
	else if (mode == EMBER) s = vec2(max(0.014 * big, d * 0.0012));
	else if (mode == SPORE) s = vec2(0.016 * big);
	vec2 q = (UV - 0.5) * 2.0;
	if (mode == LEAF || mode == FLAKE) { // tumbling
		float t = clock * (1.2 + 1.6 * fract(id * 3.0)) + id * 70.0;
		q = mat2(vec2(cos(t), sin(t)), vec2(-sin(t), cos(t))) * q;
		q.y *= 0.35 + 0.65 * abs(sin(t * 0.7));
	}
	if (mode == SPLASH) {
		// a crown five texels wide that is gone again at once
		s = vec2(0.024 + 0.050 * age, 0.012 + 0.040 * (1.0 - age));
		q.y += 1.0;
	}
	torn = age;
	vec3 v = p + right * q.x * s.x + up * q.y * s.y;
	VERTEX = hide ? vec3(0.0) : v;
	a = hide ? 0.0 : opacity * smoothstep(box.x * 0.5, box.x * 0.32, d) * smoothstep(mode == RAIN ? 0.7 : 0.3, mode == RAIN ? 2.6 : 1.2, d);
	if (mode == SPLASH) a *= smoothstep(1.0, 0.4, age) * step(top + 0.3, cam.y + 8.0);
	shine = 0.0;
	own = mix(tint, tint2, fract(id * 77.7));
	if (mode == FIREFLY) {
		float b = sin(clock * (1.2 + fract(id * 9.0)) + id * 200.0);
		a *= smoothstep(0.1, 0.9, b);
		shine = 1.0;
	} else if (mode == EMBER) {
		shine = 0.75 + 0.5 * sin(clock * 9.0 + id * 300.0);
	} else if (mode == SPORE) {
		shine = 0.30 + 0.30 * sin(clock * 0.9 + id * 200.0);
	}
	// lit by the sky, by the sun, and by whatever lamp or sign it falls past
	vec3 lamp = textureLod(lamps, clamp(ruv, vec2(0.01), vec2(0.99)), 0.0).rgb;
	lamp = lamp / (3.4 - 2.4 * lamp) / (1.0 + dot(sky_ambient, vec3(1.0)) * 2.0);
	float sunny = sun_state.w * max(sun_state.y, 0.0) * (mode == MOTE ? 0.55 : mode == RAIN ? 0.10 : 0.22);
	light = sky_ambient * (mode == SNOW ? 1.75 : 1.45) + sun_colour * sunny + lamp * (mode == RAIN || mode == SPLASH ? 1.9 : 1.2) + vec3(0.7, 0.8, 1.0) * air.z * 0.8 + 0.015;
	if (mode == RAIN || mode == SPLASH) a *= 1.0 + dot(lamp, vec3(0.5));
}

void fragment() {
	if (mode == SPLASH) {
		// three drops thrown up, and in the beginning what holds them together
		ivec2 g = ivec2(floor(vec2(UV.x * 5.0, (1.0 - UV.y) * 3.0)));
		bool drop = g == ivec2(0, 1) || g == ivec2(4, 1) || g == ivec2(2, 2);
		if (!drop && !(torn < 0.45 && g.y == 0 && g.x > 0 && g.x < 4)) discard;
	}
	ALBEDO = own * mix(light, vec3(1.5), clamp(shine, 0.0, 1.0));
	ALPHA = clamp(a, 0.0, 1.0);
}
