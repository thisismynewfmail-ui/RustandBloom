// For the studio: a wall of something, with squares as large as those of the blocks.
shader_type spatial;
render_mode specular_disabled;
uniform vec3 col : source_color = vec3(0.5);
global uniform vec3 sky_ambient;
varying vec3 at;
varying vec3 out_;
float h(vec3 p) { return fract(sin(dot(p, vec3(12.9898, 78.233, 37.719))) * 43758.5453); }
void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	out_ = NORMAL;
}
void fragment() {
	vec3 k = floor((at - out_ * 0.01) * 32.0);
	vec3 c = col * (0.78 + 0.20 * h(k) + 0.20 * h(floor(k / vec3(5.0, 3.0, 5.0))));
	ALBEDO = c;
	EMISSION = c * sky_ambient * (0.6 + 0.4 * abs(out_.y));
	ROUGHNESS = 1.0;
}
