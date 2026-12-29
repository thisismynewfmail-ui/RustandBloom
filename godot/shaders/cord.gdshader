// Rope, and the chain a thing is made fast with.
shader_type spatial;
render_mode ambient_light_disabled, specular_disabled;
#include "res://shaders/light.gdshaderinc"

uniform vec3 colour : source_color = vec3(0.66, 0.52, 0.34);
uniform bool laid = true; // of strands

varying vec3 world_n;
varying vec3 at;
varying vec4 lit;
varying float cloud;

void vertex() {
	world_n = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	lit = INSTANCE_CUSTOM;
	cloud = under_clouds(at) * beyond(lit.a, distance(at, CAMERA_POSITION_WORLD));
}

void fragment() {
	vec3 n = normalize(world_n);
	vec3 t = floor(at * 48.0);
	vec3 c = colour * (laid ? (mod(t.x + t.y + t.z, 3.0) < 1.0 ? 0.66 : 1.0) : 1.0) * (0.86 + 0.28 * hash12(t.xz + t.y * 3.0));
	c *= 1.0 - 0.3 * weather.x * lit.a * lit.a;
	ALBEDO = c;
	ROUGHNESS = 1.0;
	EMISSION = c * light_by(lit, n, vec3(0.0), at);
}

void light() {
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * max(dot(NORMAL, LIGHT), 0.0) * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? cloud : 1.0);
}
