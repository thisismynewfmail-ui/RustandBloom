// Weapons: plates with a picture of their own, bloodied, wetted, red hot, and lit from inside; in the same light as
// whoever holds them and the wall behind (`light.gdshaderinc`).
shader_type spatial;
render_mode cull_disabled, ambient_light_disabled, specular_schlick_ggx;
#include "res://shaders/light.gdshaderinc"

// alpha as `bloom_arms/src/paint.rs` has it: 0 a hole, 255 matter, 254 down to 128 shines, the lower the more
uniform sampler2D atlas : source_color, filter_nearest_mipmap, repeat_disable;
// as on people (`person.gdshader`): how much cast shadow is let off, where the sun is on them at all
uniform float shadow_relief : hint_range(0.0, 1.0) = 0.30;

// numbered in the order they stand here; the first four are those of `voxel_loose` and must stay the first four
instance uniform vec4 cell_light = vec4(0.0, 0.0, 0.0, 1.0);
instance uniform vec4 lamp_from = vec4(0.0, 0.0, 0.0, 1.0); // toward the lamps; is the sun on it
instance uniform vec4 weathered = vec4(0.0);                // wet, snow, dust
instance uniform vec2 inset = vec2(1.0, 0.0);
instance uniform vec4 soil = vec4(0.0);                 // blood, soot at the muzzle, wet, which one it is
instance uniform vec4 pulse = vec4(1.0, 0.0, 0.0, 1.0); // charge, heat, running along it, beats a second
#include "res://shaders/lid.gdshaderinc"

varying vec3 world_n;
varying flat float upstairs;
varying vec3 wpos;
varying float cloud;
varying float far_out; // 0 at the fist .. 1 where it ends
varying float polish;  // of this face, 0 wood .. 1 bright metal
varying float gloss;   // worked out in fragment(), wanted again in light()

// Whatever lands on it lies in patches of whole squares, two by two and larger: the painting underneath is drawn square by
// square (`bloom_arms/src/paint.rs`), and nothing may strew single ones over it.
float patches(vec2 p, float k) {
	return hash12(floor(p / 2.0) + k * 57.0) * 0.30 + hash12(floor(p / 4.0) + k * 31.0) * 0.40 + hash12(floor(p / 9.0) + k * 17.0) * 0.30;
}

void vertex() {
	// with the roofs off nobody is shown who is above the cut (`person.gdshader`), and what they have in their hands is not
	// left in the air: a hand's height above their feet, more or less
	upstairs = float(cut_off(MODEL_MATRIX[3].xyz - vec3(0.0, 0.85, 0.0), false));
	far_out = COLOR.r;
	polish = COLOR.g;
	world_n = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	cloud = under_clouds(wpos, air.x);
	POSITION = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	POSITION.xy *= inset.x;
	POSITION.z = mix(POSITION.z, POSITION.w, inset.y);
}

void fragment() {
	// (holes and light from the picture at its full size: in a smaller one alpha is an average, and means nothing)
	float mark = textureLod(atlas, UV, 0.0).a;
	if (mark < 0.25 || upstairs > 0.5) discard;
	vec3 paint = texture(atlas, UV).rgb;
	float on = clamp((0.99608 - mark) / 0.49412, 0.0, 1.0);
	vec2 px = floor(UV * vec2(textureSize(atlas, 0)));
	vec3 c = paint;
	gloss = polish;
	// soot where it comes out, as long as it is hot; blood from the far end back
	c *= 1.0 - 0.45 * soil.y * step(0.94, far_out);
	if (patches(px * vec2(1.0, 0.5) + 80.0, soil.w) < soil.x * (0.12 + 0.88 * far_out * far_out)) {
		c = mix(vec3(0.17, 0.006, 0.008), vec3(0.30, 0.012, 0.010), step(0.5, hash12(floor(px / 2.0) + 3.0)));
		gloss = 0.7;
		on *= 0.35;
	}
	float wet = max(max(soil.z, weathered.x), weather.w * smoothstep(0.80, 1.0, cell_light.a));
	c *= 1.0 - 0.22 * wet * (1.0 - gloss);
	gloss = max(gloss, 0.55 * wet);

	vec3 n = normalize(world_n) * (FRONT_FACING ? 1.0 : -1.0);
	// (the wet of it is seen to above.) Snow lies on top of it in patches; dust only makes what looks up a little paler
	float up = smoothstep(0.30, 0.80, n.y);
	if (patches(px, 5.0) < weathered.y * 0.7 * up) c = vec3(0.86, 0.91, 0.98);
	c = mix(c, vec3(0.46, 0.34, 0.20), 0.30 * weathered.z * up);
	vec3 v = normalize(wpos - CAMERA_POSITION_WORLD);
	vec3 r = reflect(v, n);
	vec3 sky = mix(sky_horizon * 0.16, mix(sky_horizon, sky_zenith, smoothstep(0.05, 0.75, r.y)), smoothstep(-0.10, 0.04, r.y));
	vec3 around = sky * cell_light.a * cell_light.a + cell_light.rgb * 0.5;
	float fres = (0.05 + 0.42 * pow(1.0 - clamp(-dot(v, n), 0.0, 1.0), 4.0)) * gloss;
	// metal shows the sky in its own colour: a red shell with blue on it would be mud
	around *= mix(vec3(1.0), c / max(max(c.r, max(c.g, c.b)), 0.02), 0.75 * (1.0 - wet));
	float beat = 0.5 + 0.5 * sin((TIME * pulse.w - far_out * pulse.z) * TAU);
	ALBEDO = c * (1.0 - on);
	ROUGHNESS = 1.0;
	SPECULAR = 0.0;
	EMISSION = c * light_round(cell_light, n, lamp_from.xyz, cloud) * (1.0 - fres) * (1.0 - on) + around * fres;
	EMISSION += paint * on * (0.34 + pulse.x * (0.9 + 0.8 * beat));
	EMISSION += vec3(1.0, 0.24, 0.05) * pow(pulse.y * far_out, 2.0) * polish * 2.0;
}

void light() {
	// (one's own body, which one does not see, and what it holds stand in one's light)
	float relief = inset.y > 0.0 ? max(shadow_relief, 0.6) : shadow_relief;
	float shade = mix(ATTENUATION, 1.0, LIGHT_IS_DIRECTIONAL ? relief * lamp_from.w : 0.0) * (LIGHT_IS_DIRECTIONAL ? cloud : 1.0);
	float d = clamp((dot(NORMAL, LIGHT) + 0.15) / 1.15, 0.0, 1.0);
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * d * shade;
	if (gloss > 0.05) {
		vec3 h = normalize(LIGHT + VIEW);
		float s = pow(max(dot(NORMAL, h), 0.0), mix(24.0, 160.0, gloss));
		SPECULAR_LIGHT += LIGHT_COLOR / PI * floor(s * 3.0 + 0.6) / 3.0 * gloss * shade * 0.9;
	}
}
