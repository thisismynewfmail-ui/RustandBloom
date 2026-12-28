// Chain and collar iron: dark, a little rusted, bright along the edges where it rubs.
shader_type spatial;
render_mode ambient_light_disabled;
#include "res://shaders/light.gdshaderinc"

varying vec3 world_n;
varying vec4 lit;
varying vec3 fire; // what the hearths of a works throw on it
varying float kind;
varying float cloud;

void vertex() {
	world_n = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	lit = vec4(kindle(INSTANCE_CUSTOM.rgb, w), INSTANCE_CUSTOM.a);
	fire = fire_on(w, world_n);
	kind = fract(sin(float(INSTANCE_ID) * 12.9898) * 43758.5453);
	cloud = under_clouds((MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz) * beyond(lit.a, distance((MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz, CAMERA_POSITION_WORLD));
}

void fragment() {
	vec3 n = normalize(world_n);
	vec3 steel = mix(vec3(0.30, 0.32, 0.36), vec3(0.42, 0.44, 0.48), kind);
	// some links have been out in the rain longer than others
	vec3 c = mix(steel, vec3(0.38, 0.21, 0.13), smoothstep(0.62, 1.0, kind) * 0.75);
	vec3 around = light_on(lit, n, 1.0) + fire;
	// the sky, caught along the upper edge of the wire
	float rim = pow(clamp(1.0 - dot(NORMAL, VIEW), 0.0, 1.0), 3.0);
	ALBEDO = c * mix(0.35, 1.0, cloud);
	METALLIC = 0.35;
	SPECULAR = 0.6 * cloud;
	ROUGHNESS = 0.38;
	EMISSION = c * around + around * rim * (n.y > 0.0 ? 0.34 : 0.08);
}
