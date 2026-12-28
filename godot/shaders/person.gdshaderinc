// People, whatever has become of them: the text of `person.gdshader`, and of `pressed.gdshader` for whoever is between the walls of a press
// (`PRESSED`). Nobody else pays for that.
#include "res://shaders/light.gdshaderinc"

uniform sampler2D atlas : source_color, filter_nearest_mipmap, repeat_disable;
// How much of the shadow a hat or a fringe throws on its own wearer is let off, so that faces can be read.
// Out of the sun altogether (`lamp_from.w`) nothing is let off.
uniform float shadow_relief : hint_range(0.0, 1.0) = 0.0;
// Light where this person stands: rgb from lamps, a from the sky.
instance uniform vec4 cell_light = vec4(0.0, 0.0, 0.0, 1.0);
instance uniform vec4 lamp_from = vec4(0.0, 0.0, 0.0, 1.0); // toward the lamps; is the sun on them
instance uniform vec4 weathered = vec4(0.0);                // wet, snow, dust
// What has been done to all of them at once (`blaze::wash`): a colour, and how much of it is laid over theirs. What is
// above one in the colour is light, and an amount above one is that much of them in patches: soot, frost, sour stuff.
instance uniform vec4 wash = vec4(0.0);
// One's own arms: x narrows the lens on them, y brings them in front of the world.
instance uniform vec2 inset = vec2(1.0, 0.0);
#include "res://shaders/lid.gdshaderinc"
#ifdef PRESSED
#include "res://shaders/pressed.gdshaderinc"
#endif

varying vec3 world_n;
varying vec3 wpos;
varying float cloud;
varying float high; // above their feet
varying flat float upstairs;

void vertex() {
#ifdef PRESSED
	vec3 lay = (press_room * vec4(VERTEX, 1.0)).xyz;
	press_to = press_shape(lay, press_shut, 1.0) / press_size;
	press_warm = clamp((press_how.z - press_shape(lay, press_now, press_how.x).y) * 4.0 + 0.6, 0.0, 1.0);
	press_at = press_inside(lay);
	VERTEX = (press_back * vec4(press_hangs(press_at), 1.0)).xyz;
#endif
	// nobody is cut in half: whoever stands above the cut is not shown at all
	upstairs = float(cut_off(MODEL_MATRIX[3].xyz + vec3(0.0, 0.3, 0.0), false));
	world_n = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	cloud = under_clouds(wpos) * beyond(cell_light.a, distance(wpos, CAMERA_POSITION_WORLD));
	high = wpos.y - MODEL_MATRIX[3].y;
	POSITION = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	POSITION.xy *= inset.x;
	POSITION.z = mix(POSITION.z, POSITION.w, inset.y);
}

void fragment() {
	vec4 t = texture(atlas, UV);
	if (t.a < 0.5 || upstairs > 0.5) discard;
	vec3 c = t.rgb * COLOR.rgb;
	float laid = wash.a;
	if (laid > 1.0) {
		// (a face is painted several times as finely as the rest, and is not to be covered in dust)
		vec2 size = vec2(textureSize(atlas, 0)), px = floor(UV * size / (size.x < 100.0 ? 5.0 : 1.0));
		laid = step(hash12(px) * 0.30 + hash12(floor(px / 3.0) + 31.0) * 0.40 + hash12(floor(px / 7.0) + 17.0) * 0.30, laid - 1.0) * (0.72 + 0.28 * hash12(px + 5.0));
	}
	c = mix(c, min(wash.rgb, vec3(1.0)), laid);
	vec3 n = normalize(world_n) * (FRONT_FACING ? 1.0 : -1.0);
#ifdef PRESSED
	if (press_through(press_at)) discard;
	// (it looks whichever way it has been bent)
	vec3 bent = cross(dFdy(wpos), dFdx(wpos));
	bent *= dot(bent, CAMERA_POSITION_WORLD - wpos) < 0.0 ? -1.0 : 1.0;
	n = normalize(mix(n, normalize(bent + 1e-9), 0.85));
	NORMAL = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);
	vec4 left = press_left(press_to);
	c = mix(c, left.rgb, left.a);
#endif
	// (snow stays on hat and shoulders; whatever walks shakes it off)
	lie_on(c, n, floor(UV * vec2(textureSize(atlas, 0))), weathered.xyz * vec3(1.0, mix(0.10, 1.25, smoothstep(0.75, 1.15, high)), 1.0));
#ifdef PRESSED
	vec3 fire = vec3(0.0);
	if (press_how.y > 0.0) press_burns(c, fire, soft_noise(floor(press_to.xz * press_size.xz * 64.0) * 0.21 + floor(press_to.yy * press_size.yy * 64.0) * 0.17 + TIME * 0.25));
#endif
	ALBEDO = c;
	ROUGHNESS = 1.0;
	// what shines by itself is marked in alpha. From the picture at its full size: in a smaller
	// one any texel beside an empty one may come out at the same value, and edges light up
	float mark = textureLod(atlas, UV, 0.0).a;
	float glow = step(0.9, mark) * step(mark, 0.985);
	vec3 a = n * n;
	float face = a.x * 0.74 + a.z * 0.88 + a.y * (n.y > 0.0 ? 1.04 : 0.50);
	vec3 about = light_by(cell_light, n, lamp_from.xyz, wpos) + before_one(n, CAMERA_POSITION_WORLD - wpos, wpos);
	// and what is only lit from behind, as an android's eyes are: one sees it across a dark room, and hardly by day
	glow += step(0.80, mark) * step(mark, 0.895) * mix(0.26, 0.07, smoothstep(0.04, 0.45, max(about.r, max(about.g, about.b))));
#ifdef PRESSED
	glow *= 1.0 - left.a;
#endif
	EMISSION = c * about + c * glow * 2.6 + max(wash.rgb - 1.0, vec3(0.0)) * laid * (0.55 + 0.45 * face);
#ifdef PRESSED
	EMISSION += fire;
#endif
}

void light() {
	float own = LIGHT_IS_DIRECTIONAL ? shadow_relief * lamp_from.w : 0.0;
	float shade = mix(ATTENUATION, 1.0, own) * (LIGHT_IS_DIRECTIONAL ? cloud : 1.0);
	// a slight wrap keeps planes from dropping to black at grazing angles
	float d = clamp((dot(NORMAL, LIGHT) + 0.10) / 1.10, 0.0, 1.0);
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * d * shade;
}
