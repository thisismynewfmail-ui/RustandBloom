// The Husbandry: pixel plates that shine where they are metal and burn where they see.
shader_type spatial;
render_mode cull_disabled, ambient_light_disabled, specular_schlick_ggx;
#include "res://shaders/light.gdshaderinc"

uniform sampler2D atlas : source_color, filter_nearest_mipmap, repeat_disable;
instance uniform vec4 cell_light = vec4(0.0, 0.0, 0.0, 1.0);
instance uniform vec4 lamp_from = vec4(0.0, 0.0, 0.0, 1.0);
instance uniform vec4 weathered = vec4(0.0);
instance uniform float life = 1.0;   // eyes and lamps go out with it
instance uniform float beat = 0.0;

varying vec3 world_n;
varying vec3 wpos;
varying float cloud;

void vertex() {
	world_n = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	cloud = under_clouds(wpos) * beyond(cell_light.a, distance(wpos, CAMERA_POSITION_WORLD));
}

void fragment() {
	vec4 t = texture(atlas, UV);
	vec3 n = normalize(world_n) * (FRONT_FACING ? 1.0 : -1.0);
	float mark = textureLod(atlas, UV, 0.0).a;
	bool hot = mark < 0.6;
	float metal = hot ? 0.0 : smoothstep(0.995, 0.90, mark);
	vec3 c = t.rgb;
	if (!hot) lie_on(c, n, floor(UV * vec2(textureSize(atlas, 0))), weathered.xyz);
	ALBEDO = c;
	ROUGHNESS = mix(1.0, 0.34, metal);
	SPECULAR = 0.6 * metal;
	vec3 r = reflect(-normalize((INV_VIEW_MATRIX * vec4(VIEW, 0.0)).xyz), n);
	vec3 up = mix(sky_horizon, sky_zenith, smoothstep(0.0, 0.65, r.y)) * smoothstep(-0.15, 0.10, r.y) * cell_light.a * cell_light.a;
	EMISSION = c * light_by(cell_light, n, lamp_from.xyz, wpos) + c * up * metal * 0.35;
	if (hot) EMISSION = c * (0.10 + life * (2.3 + 1.2 * beat));
}

void light() {
	float s = ATTENUATION * (LIGHT_IS_DIRECTIONAL ? cloud : 1.0);
	float d = clamp((dot(NORMAL, LIGHT) + 0.08) / 1.08, 0.0, 1.0);
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * d * s;
	if (ROUGHNESS < 0.95) {
		vec3 h = normalize(LIGHT + VIEW);
		SPECULAR_LIGHT += LIGHT_COLOR * pow(max(dot(NORMAL, h), 0.0), 60.0) * (1.0 - ROUGHNESS) * s * 0.9;
	}
}
