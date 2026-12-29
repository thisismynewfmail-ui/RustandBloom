// What solid blocks look like. Shared by `voxel_solid` and, with the roofs off, `voxel_open`.
#include "res://shaders/voxel.gdshaderinc"

void fragment() {
#ifdef OPEN
	if (cut_off(wpos, (flags & MODEL) != 0)) discard;
#endif
	float shine;
	vec4 t = look(UV, wnrm, shine);
	vec3 c = t.rgb * dye;
	if (t.a < 0.90) c *= leaf_tint;
	if (shine <= 0.0) c = sooted(c, wpos, wnrm);
	sunny = ground_now.w * under_clouds(wpos);
	EMISSION = vec3(0.0);
	if (weathers()) {
		float gloss = settle(c, wnrm, CAMERA_POSITION_WORLD);
		if (gloss > 0.01) {
			// the sky in the wet: the flatter one looks at it, the more
			vec3 view = mat3(INV_VIEW_MATRIX) * VIEW;
			float f = pow(1.0 - clamp(dot(wnrm, view), 0.0, 1.0), 3.0);
			EMISSION = mix(sky_horizon, sky_zenith, smoothstep(0.0, 0.7, view.y)) * cell.a * cell.a * gloss * (0.10 + 0.90 * f);
		}
	}
	ALBEDO = c;
	EMISSION += c * (lit + fires(wnrm) + shine * (((marks & SPARK) != 0 && works_dusk.y > 0.0 && by_the_fire(wpos)) ? 0.30 : 2.0)); // (little lights in a panel have burnt down like everything else, in a works)
#ifdef OPEN
	if (!FRONT_FACING) {
		// one looks into the wall itself
		ALBEDO = vec3(0.004);
		EMISSION = vec3(0.004, 0.005, 0.006);
	}
#endif
}

void light() {
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * max(dot(NORMAL, LIGHT), 0.0) * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? sunny : 1.0);
}
