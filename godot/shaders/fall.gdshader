// Anything that falls or drifts around the viewer: rain, snow, petals, ash, fireflies.
shader_type spatial;
render_mode cull_disabled, unshaded, shadows_disabled, depth_draw_never, world_vertex_coords;

uniform int mode = 0;          // 0 rain 1 snow 2 petals 3 ash 4 fireflies 5 dust
uniform float amount = 1.0;    // share of the particles shown
uniform vec3 box = vec3(36.0, 26.0, 36.0);
uniform vec3 velocity = vec3(0.0, -18.0, 0.0);
uniform vec3 travel = vec3(0.0); // integral of velocity, so changes of wind do not jump
uniform float clock = 0.0;
uniform vec3 tint : source_color = vec3(0.72, 0.80, 0.92);
uniform float opacity = 0.5;
uniform sampler2D roof : filter_nearest, repeat_disable; // height of whatever is overhead
uniform vec2 roof_origin = vec2(0.0);
global uniform vec3 sky_ambient;

varying float a;
varying float shine;

void vertex() {
	vec3 seed = vec3(UV2, COLOR.r);
	float id = COLOR.g;
	vec3 cam = CAMERA_POSITION_WORLD;
	float speed = 0.8 + 0.4 * fract(id * 17.3);
	vec3 p = seed * box + travel * speed;
	if (mode == 1 || mode == 2 || mode == 3) {
		p.x += sin(clock * 1.3 + id * 60.0) * 0.8 + sin(clock * 0.6 + id * 23.0) * 0.6;
		p.z += cos(clock * 1.1 + id * 47.0) * 0.8;
	} else if (mode >= 4) {
		p += vec3(sin(clock * 0.5 + id * 60.0), sin(clock * 0.37 + id * 91.0) * 0.6, cos(clock * 0.43 + id * 31.0)) * 1.8;
	}
	p = mod(p - cam + box * 0.5, box) - box * 0.5 + cam;
	vec2 ruv = (p.xz - roof_origin) / 64.0;
	float top = textureLod(roof, ruv, 0.0).r;
	bool hide = COLOR.b > amount || (mode < 4 && p.y < top) || (mode >= 4 && (p.y < top || p.y > top + 4.0));
	vec3 view = normalize(p - cam);
	vec3 along = mode == 0 ? normalize(velocity) : vec3(0.0, 1.0, 0.0);
	vec3 right = normalize(cross(view, along) + vec3(1e-4));
	vec3 up = mode == 0 ? -along : cross(right, view);
	vec2 s = mode == 0 ? vec2(0.013, 0.42) : mode == 1 ? vec2(0.034) : mode == 2 ? vec2(0.055, 0.040) : mode == 3 ? vec2(0.030) : mode == 4 ? vec2(0.035) : vec2(0.012);
	vec2 q = (UV - 0.5) * 2.0;
	if (mode == 2) { // tumbling
		float t = clock * 2.0 + id * 70.0;
		q = mat2(vec2(cos(t), sin(t)), vec2(-sin(t), cos(t))) * q;
		q.y *= 0.35 + 0.65 * abs(sin(t * 0.7));
	}
	vec3 v = p + right * q.x * s.x + up * q.y * s.y;
	VERTEX = hide ? vec3(0.0) : v;
	float d = length(p - cam);
	a = hide ? 0.0 : opacity * smoothstep(box.x * 0.5, box.x * 0.32, d) * smoothstep(0.3, 1.2, d);
	shine = 0.0;
	if (mode == 4) {
		float b = sin(clock * (1.2 + fract(id * 9.0)) + id * 200.0);
		a *= smoothstep(0.1, 0.9, b);
		shine = 1.0;
	}
}

void fragment() {
	ALBEDO = tint * mix(sky_ambient * 1.5 + 0.10, vec3(2.0), shine);
	ALPHA = a;
}
