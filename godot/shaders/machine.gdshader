// The Husbandry: pixel plates that shine where they are metal and burn where they see.
shader_type spatial;
render_mode cull_disabled, ambient_light_disabled, specular_schlick_ggx;

uniform sampler2D atlas : source_color, filter_nearest_mipmap, repeat_disable;
instance uniform vec4 cell_light = vec4(0.0, 0.0, 0.0, 1.0);
instance uniform float life = 1.0;   // eyes and lamps go out with it
instance uniform float beat = 0.0;
global uniform vec3 sky_ambient;
global uniform vec4 weather;

varying vec3 world_n;

void vertex() {
	world_n = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

void fragment() {
	vec4 t = texture(atlas, UV);
	vec3 n = normalize(world_n) * (FRONT_FACING ? 1.0 : -1.0);
	vec3 a = n * n;
	float face = a.x * 0.74 + a.z * 0.88 + a.y * (n.y > 0.0 ? 1.05 : 0.55);
	bool hot = t.a < 0.6;
	float metal = hot ? 0.0 : smoothstep(0.995, 0.90, t.a);
	vec3 c = t.rgb;
	c *= 1.0 - 0.25 * weather.x * max(n.y, 0.0);
	ALBEDO = c;
	ROUGHNESS = mix(1.0, 0.34, metal);
	SPECULAR = 0.6 * metal;
	vec3 amb = sky_ambient * cell_light.a + cell_light.rgb * 1.2 + vec3(0.012, 0.010, 0.014);
	EMISSION = c * amb * face;
	if (hot) EMISSION = c * (0.10 + life * (2.3 + 1.2 * beat));
}

void light() {
	float d = clamp((dot(NORMAL, LIGHT) + 0.12) / 1.12, 0.0, 1.0);
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * d * ATTENUATION;
	if (ROUGHNESS < 0.95) {
		vec3 h = normalize(LIGHT + VIEW);
		SPECULAR_LIGHT += LIGHT_COLOR * pow(max(dot(NORMAL, h), 0.0), 60.0) * (1.0 - ROUGHNESS) * ATTENUATION * 0.9;
	}
}
