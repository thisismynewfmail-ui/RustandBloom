// The windows of a coach. From outside they have the sky in them; from inside there is the rain.
shader_type spatial;
render_mode cull_disabled, ambient_light_disabled, specular_disabled, depth_draw_never, shadows_disabled;
#include "res://shaders/carts.gdshaderinc"

void fragment() {
	bool within = !FRONT_FACING;
	vec3 n = normalize(wnrm) * (within ? -1.0 : 1.0);
	vec2 px = floor(UV2);
	float edge = min(min(px.x, floor(size.x) - px.x), min(px.y, floor(size.y) - px.y));
	vec3 tex = whole_texel(wpos, UV2, dFdx(wpos), dFdy(wpos), dFdx(UV2), dFdy(UV2));
	vec3 v = normalize(tex - CAMERA_POSITION_WORLD);
	float fres = 0.10 + 0.62 * pow(1.0 - clamp(-dot(v, n), 0.0, 1.0), 3.0);
	float sky = cell_light.a * cell_light.a;
	vec3 c = mirrored(reflect(v, n)) * sky;
	float a = fres * (within ? 0.22 : 0.90);
	vec3 tint = dye * room_light(n) * 0.35;
	c = mix(tint, c, a / (a + 0.16));
	a = a + (within ? 0.03 : 0.16);
	if (edge < 1.0) { // putty
		c = vec3(0.012) + 0.02 * room_light(n);
		a = 0.96;
	}
	// dirt in the corners, off the road
	float d = worn.y * smoothstep(5.0, 0.0, edge) * 0.7 + worn.y * 0.12;
	if (grain(px, panel) < d) {
		c = vec3(0.10, 0.075, 0.05) * room_light(n);
		a = max(a, 0.62);
	}
	if (worn.z > 0.05) {
		float g = grain(px * vec2(1.0, 0.4), panel + 3.0);
		if (g < worn.z * (1.0 - smoothstep(0.18, 0.44, seat.y)) * 0.62) {
			c = vec3(0.20, 0.006, 0.008) * (0.25 + room_light(n));
			a = 0.86;
		}
	}
	float rain = weather.w * smoothstep(0.80, 1.0, cell_light.a);
	if (rain > 0.02) {
		// drops land, sit, and run
		float run = floor(TIME * 5.0 * (0.4 + hash12(vec2(px.x, panel))));
		float drop = hash12(vec2(px.x, px.y - run) + floor(TIME * 0.5 + hash12(px) * 9.0));
		if (drop < rain * 0.10) {
			c = (sky_horizon * 0.9 + 0.05) * (0.3 + sky);
			a = 0.62;
		}
	}
	if ((marks & INSIDE) != 0) {
		// a star, and cracks that run out from it to the frame
		vec2 at = size * vec2(0.34 + 0.3 * hash12(vec2(panel, 1.0)), 0.55);
		vec2 q = px + 0.5 - at;
		float r = length(q), th = atan(q.y, q.x);
		float ray = abs(fract(th * 1.75 + sin(r * 0.9 + panel) * 0.06) - 0.5);
		float ring = abs(fract(r / (4.0 + panel * 0.01)) - 0.5);
		if (ray < 0.030 + 0.10 / max(r, 1.0) || (ring < 0.09 && hash12(floor(vec2(th * 1.75, r / 4.0))) < 0.55) || r < 1.6) {
			c = vec3(0.80, 0.86, 0.90) * (0.12 + room_light(n));
			a = 0.80;
		}
	}
	ALBEDO = vec3(0.0);
	EMISSION = c;
	ALPHA = clamp(a, 0.0, 1.0);
}
