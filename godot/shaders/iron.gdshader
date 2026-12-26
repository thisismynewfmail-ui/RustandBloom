// Chain and collar iron: dark, a little rusted, bright along the edges where it rubs.
shader_type spatial;
render_mode ambient_light_disabled;

global uniform vec3 sky_ambient;

varying vec3 world_n;
varying vec4 lit;
varying float kind;

void vertex() {
	world_n = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	lit = INSTANCE_CUSTOM;
	kind = fract(sin(float(INSTANCE_ID) * 12.9898) * 43758.5453);
}

void fragment() {
	vec3 n = normalize(world_n);
	vec3 steel = mix(vec3(0.30, 0.32, 0.36), vec3(0.42, 0.44, 0.48), kind);
	// some links have been out in the rain longer than others
	vec3 c = mix(steel, vec3(0.38, 0.21, 0.13), smoothstep(0.62, 1.0, kind) * 0.75);
	vec3 a = n * n;
	float face = a.x * 0.80 + a.z * 0.92 + a.y * (n.y > 0.0 ? 1.10 : 0.55);
	vec3 amb = sky_ambient * lit.a + lit.rgb * 1.25;
	// the sky, caught along the upper edge of the wire
	float rim = pow(clamp(1.0 - dot(NORMAL, VIEW), 0.0, 1.0), 3.0);
	ALBEDO = c;
	METALLIC = 0.35;
	SPECULAR = 0.6;
	ROUGHNESS = 0.38;
	EMISSION = c * amb * face + amb * rim * (n.y > 0.0 ? 0.34 : 0.08);
}
