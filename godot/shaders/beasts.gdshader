// Animals. All of a kind are drawn at once: where each bone of each of them is comes on a sheet of
// numbers, `poses`, and which hide it wears is a layer of `hides`. Shaded as people are, in flat
// planes: tops bright, sides a step darker, undersides darkest.
// INSTANCE_CUSTOM  where this one's numbers begin on the sheet, its hide
// CUSTOM0          first bone, second bone, how much of the second
// On the sheet     light where it stands (lamps rgb, sky a); blood, wet, light from the eyes, fire;
//                  then three rows of four for every bone
shader_type spatial;
render_mode cull_disabled, specular_disabled, ambient_light_disabled;

uniform sampler2DArray hides : source_color, filter_nearest_mipmap, repeat_disable;
uniform sampler2D poses : filter_nearest, repeat_disable;
global uniform vec3 sky_ambient;
global uniform vec3 sky_horizon;
global uniform vec3 sky_zenith;
global uniform vec4 weather;  // wetness, snow cover, season 0..4, rain intensity

const int WIDE = 256;

varying flat float hide;
varying flat vec4 cell;
varying flat vec4 state;
varying vec3 world_n;
varying vec3 world_p;

vec4 number(int i) {
	return texelFetch(poses, ivec2(i % WIDE, i / WIDE), 0);
}

void vertex() {
	int at = int(INSTANCE_CUSTOM.x + 0.5);
	hide = INSTANCE_CUSTOM.y;
	cell = number(at);
	state = number(at + 1);
	int a = at + 2 + int(CUSTOM0.x * 255.0 + 0.5) * 3;
	int b = at + 2 + int(CUSTOM0.y * 255.0 + 0.5) * 3;
	float t = CUSTOM0.z;
	vec4 x = number(a), y = number(a + 1), z = number(a + 2);
	if (t > 0.002) {
		x = mix(x, number(b), t);
		y = mix(y, number(b + 1), t);
		z = mix(z, number(b + 2), t);
	}
	vec4 p = vec4(VERTEX, 1.0);
	VERTEX = vec3(dot(x, p), dot(y, p), dot(z, p));
	vec3 n = vec3(dot(x.xyz, NORMAL), dot(y.xyz, NORMAL), dot(z.xyz, NORMAL));
	NORMAL = n / max(length(n), 1e-6);
	world_n = NORMAL;
	world_p = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

float hash12(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}
bool is(float a, float code) {
	return abs(a * 255.0 - code) < 2.5;
}

void fragment() {
	vec3 at = vec3(UV, hide);
	vec4 t = texture(hides, at);
	if (t.a < 0.5) discard;
	vec2 size = vec2(textureSize(hides, 0).xy);
	vec2 px = floor(UV * size);
	// what a texel is made of is told by its alpha, from the picture at its full size
	float code = texelFetch(hides, ivec3(ivec2(px), int(hide + 0.5)), 0).a;
	vec3 c = t.rgb;
	vec3 n = normalize(world_n) * (FRONT_FACING ? 1.0 : -1.0);
	vec3 a = n * n;
	float face = a.x * 0.80 + a.z * 0.92 + a.y * (n.y > 0.0 ? 1.08 : 0.62);
	float shine = is(code, 230.0) ? 0.55 : is(code, 250.0) ? 0.9 : 0.0;
	// blood, in clots
	float g = hash12(px) * 0.45 + hash12(floor(px / 3.0) + 7.0) * 0.55;
	if (g < state.x) {
		c = mix(vec3(0.16, 0.006, 0.008), vec3(0.30, 0.012, 0.010), hash12(px + 3.0));
		shine = 0.5;
	}
	// rain, or the river it has just come out of
	float wet = max(state.y, weather.x * smoothstep(0.86, 1.0, cell.a));
	c *= 1.0 - 0.34 * wet * (1.0 - shine);
	shine = max(shine, wet * 0.35);
	vec3 amb = sky_ambient * cell.a + cell.rgb * 1.25;
	vec3 v = normalize(CAMERA_POSITION_WORLD - world_p);
	vec3 r = reflect(-v, n);
	float fres = 0.05 + 0.55 * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 4.0);
	vec3 seen = mix(sky_horizon * 0.35, mix(sky_horizon, sky_zenith, smoothstep(0.0, 0.7, r.y)), smoothstep(-0.1, 0.15, r.y)) * cell.a * cell.a + cell.rgb * 0.5;
	ALBEDO = c;
	ROUGHNESS = 1.0;
	EMISSION = c * amb * face + seen * fres * shine;
	if (is(code, 220.0)) {
		// thin enough for the light to come through from behind
		EMISSION += c * sky_ambient * cell.a * 0.35;
	}
	if (is(code, 250.0)) {
		// at night a hunter's eyes give back whatever light there is
		float dark = 1.0 - smoothstep(0.02, 0.22, dot(amb, vec3(0.34)));
		EMISSION += c * state.z * dark * 1.6;
	}
	if (is(code, 240.0)) EMISSION += c * state.w;
}

void light() {
	float d = clamp((dot(NORMAL, LIGHT) + 0.15) / 1.15, 0.0, 1.0);
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * d * ATTENUATION;
}
