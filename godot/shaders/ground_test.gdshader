shader_type spatial;
render_mode specular_disabled;
global uniform vec3 sky_ambient;
varying vec3 wp;
float h(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453); }
void vertex() { wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
void fragment() {
	vec2 p = floor(wp.xz * 16.0);
	float n = h(p) * 0.6 + h(floor(p / vec2(3.0, 2.0))) * 0.4;
	vec3 c = mix(vec3(0.17, 0.22, 0.07), vec3(0.30, 0.34, 0.12), floor(n * 5.0) / 5.0);
	ALBEDO = c;
	EMISSION = c * sky_ambient;
	ROUGHNESS = 1.0;
}
