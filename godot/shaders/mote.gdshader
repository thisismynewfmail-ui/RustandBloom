// What flies about when something is hit: drops, crumbs, splinters. Small cubes, in the light of the place they were thrown from, and dark on no side of them.
shader_type spatial;
render_mode ambient_light_disabled, specular_disabled, shadows_disabled;
instance uniform vec4 cell_light = vec4(0.0, 0.0, 0.0, 1.0);
#include "res://shaders/light.gdshaderinc"

varying vec3 world_n;
varying vec3 at;

void vertex() {
	world_n = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec3 n = normalize(world_n);
	vec3 c = COLOR.rgb * (0.90 + 0.10 * n.y);
	ALBEDO = c;
	ROUGHNESS = 1.0;
	EMISSION = c * light_by(cell_light, n, vec3(0.0), at);
}

void light() {
	// (as small as that, the light goes round them)
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * (0.35 + 0.65 * max(dot(NORMAL, LIGHT), 0.0)) * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? smoothstep(0.80, 0.93, cell_light.a) : 1.0);
}
