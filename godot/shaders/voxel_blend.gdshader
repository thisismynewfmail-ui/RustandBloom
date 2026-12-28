shader_type spatial;
render_mode cull_disabled, specular_schlick_ggx, ambient_light_disabled, depth_draw_never, shadows_disabled;
#include "res://shaders/voxel.gdshaderinc"
uniform sampler2D depth_tex : hint_depth_texture, filter_nearest, repeat_disable;
uniform sampler2D seen : hint_screen_texture, filter_linear, repeat_disable;

float behind(vec2 uv, mat4 inv) {
	vec4 p = inv * vec4(uv * 2.0 - 1.0, texture(depth_tex, uv).r, 1.0);
	return -p.z / p.w;
}

// Follow a ray over the picture that is already there until it goes behind something.
vec4 mirror(vec3 from, vec3 dir, mat4 proj, mat4 inv, float jitter) {
	float t = 0.30 + jitter * 0.25;
	float last = 0.0;
	for (int i = 0; i < 22; i++) {
		vec3 q = from + dir * t;
		if (q.z > -0.05) break;
		vec4 c = proj * vec4(q, 1.0);
		vec2 uv = c.xy / c.w * 0.5 + 0.5;
		if (any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))) break;
		float d = behind(uv, inv);
		float past = -q.z - d;
		if (past > 0.0 && past < 0.8 + (t - last) * 1.6) {
			float a = last, b = t;
			for (int k = 0; k < 4; k++) {
				float m = (a + b) * 0.5;
				vec3 w = from + dir * m;
				vec4 e = proj * vec4(w, 1.0);
				uv = e.xy / e.w * 0.5 + 0.5;
				if (-w.z > behind(uv, inv)) b = m; else a = m;
			}
			vec2 rim = smoothstep(vec2(0.0), vec2(0.12), uv) * smoothstep(vec2(0.0), vec2(0.12), 1.0 - uv);
			return vec4(texture(seen, uv).rgb, rim.x * rim.y);
		}
		last = t;
		t *= 1.27;
	}
	return vec4(0.0);
}

void fragment() {
	if (cut_off(wpos, (flags & MODEL) != 0)) discard;
	vec3 n = normalize(wnrm) * (FRONT_FACING ? 1.0 : -1.0);
	vec3 view = normalize(CAMERA_POSITION_WORLD - wpos);
	float cloud_now = under_clouds(wpos);
	// (it has no shadows cast on it, so it goes by how much of the sky there is over it: none in a cave, none behind a pane)
	sunny = smoothstep(0.80, 0.93, cell.a) * cloud_now;
	if ((flags & WATER) != 0) {
		vec4 clim = textureLod(climate, wpos.xz / map_size, 0.0);
		vec3 body = mix(vec3(0.020, 0.080, 0.112), vec3(0.014, 0.140, 0.158), smoothstep(0.4, 0.9, clim.r));
		body = mix(body, vec3(0.16, 0.018, 0.016), clim.a * 0.85);
		vec3 around = light_on(cell, vec3(0.0, 1.0, 0.0), 1.0) + sun_colour * sun_state.w * max(sun_state.y, 0.0) * 0.30 * cloud_now * cell.a;
		float clock = TIME;
		if (abs(n.y) > 0.5) {
			// swell in whole texels: two trains of ripples crossing
			vec2 t = floor(wpos.xz * 16.0) / 16.0;
			float gust = 0.35 + 0.65 * clamp(wind.z, 0.0, 1.6);
			vec2 a = t * 0.9 + wind.xy * clock * 0.55, b = t * 2.3 - vec2(wind.y, -wind.x) * clock * 0.42;
			float e = 0.12;
			float h0 = soft_noise(a) * 0.65 + soft_noise(b) * 0.35;
			float hx = soft_noise(a + vec2(e * 0.9, 0.0)) * 0.65 + soft_noise(b + vec2(e * 2.3, 0.0)) * 0.35;
			float hz = soft_noise(a + vec2(0.0, e * 0.9)) * 0.65 + soft_noise(b + vec2(0.0, e * 2.3)) * 0.35;
			vec3 m = normalize(vec3((h0 - hx) * 0.55 * gust, 1.0, (h0 - hz) * 0.55 * gust)) * sign(n.y);
			if (weather.w > 0.04) {
				vec2 id = floor(wpos.xz * 1.8);
				vec2 at = (id + 0.2 + 0.6 * vec2(hash12(id), hash12(id + 9.0))) / 1.8;
				float age = fract(clock * 1.2 + hash12(id + 3.0));
				vec2 d = wpos.xz - at;
				float ring = 1.0 - smoothstep(0.0, 0.04, abs(length(d) - age * 0.30));
				m = normalize(m + vec3(d.x, 0.0, d.y) * ring * (1.0 - age) * 3.0 * weather.w);
			}
			float here = -VERTEX.z;
			float thick = max(0.0, behind(SCREEN_UV, INV_PROJECTION_MATRIX) - here);
			vec2 bent = SCREEN_UV + m.xz * vec2(1.0, -1.0) * min(thick, 1.5) * 0.16 / max(here * 0.18, 0.6);
			float deep = behind(bent, INV_PROJECTION_MATRIX) - here;
			if (deep < 0.02) { bent = SCREEN_UV; deep = thick; }
			vec3 under = texture(seen, bent).rgb;
			// light that the surface gathers on the bottom
			if (finery > 1.5 && here < 40.0) {
				vec4 fp = INV_PROJECTION_MATRIX * vec4(bent * 2.0 - 1.0, texture(depth_tex, bent).r, 1.0);
				vec3 floor_at = (INV_VIEW_MATRIX * vec4(fp.xyz / fp.w, 1.0)).xyz;
				float drop = max(wpos.y - floor_at.y, 0.0);
				vec2 cq = floor(floor_at.xz * 16.0) / 16.0;
				float ca = abs(soft_noise(cq * 1.5 + clock * 0.35) - soft_noise(cq * 1.7 - clock * 0.31 + 4.0));
				under *= 1.0 + 0.40 * pow(1.0 - clamp(ca * 2.6, 0.0, 1.0), 5.0) * sun_state.w * max(sun_state.y, 0.0) * cloud_now * exp(-drop * 0.35) * smoothstep(0.05, 0.4, drop);
			}
			vec3 soak = exp(-(deep + 0.25) * mix(vec3(0.62, 0.23, 0.19), vec3(0.5, 0.9, 0.9), clim.a));
			vec3 c = under * soak * (1.0 - 0.18 * smoothstep(0.0, 0.5, deep)) + body * around * (1.0 - exp(-deep * 0.34)) * 1.45;
			float f = mix(0.022, 1.0, pow(1.0 - max(dot(view, m), 0.0), 5.0));
			vec3 r = reflect(-view, m);
			r.y = abs(r.y);
			vec3 sky = mix(sky_horizon, sky_zenith, smoothstep(0.0, 0.55, r.y)) * (0.12 + 0.88 * cell.a * cell.a);
			if (finery > 2.5 && FRONT_FACING) {
				vec3 rv = normalize((VIEW_MATRIX * vec4(r, 0.0)).xyz);
				vec4 hit = mirror(VERTEX, rv, PROJECTION_MATRIX, INV_PROJECTION_MATRIX, hash12(FRAGCOORD.xy));
				sky = mix(sky, hit.rgb, hit.a);
			}
			if (!FRONT_FACING) f = 0.25 + 0.75 * f;
			c = mix(c, sky, f);
			// a rim of foam where it laps against something, and white horses in a gale
			float lap = 0.11 + 0.10 * soft_noise(wpos.xz * 1.3 + clock * 0.5);
			float fleck = hash12(floor(wpos.xz * 16.0) + floor(clock * 2.0));
			float foam = thick < lap && fleck > 0.30 ? 0.72 : 0.0;
			foam = max(foam, step(0.80, h0) * step(1.05, wind.z) * step(0.45, fleck) * 0.6 * step(3.0, thick));
			c = mix(c, vec3(0.76, 0.80, 0.84) * around * 0.9, foam);
			ALBEDO = vec3(0.0);
			EMISSION = c;
			ALPHA = FRONT_FACING ? 1.0 : 0.86;
			ROUGHNESS = 0.10 + 0.6 * foam;
			NORMAL = normalize((VIEW_MATRIX * vec4(m, 0.0)).xyz);
		} else {
			// falling: strands that hurry, white where they tear
			float along = abs(n.x) > 0.5 ? wpos.z : wpos.x;
			vec2 t = floor(vec2(along * 16.0, wpos.y * 16.0 + floor(clock * 96.0)));
			float strand = soft_noise(vec2(t.x * 0.55, t.y * 0.045)) * 0.6 + soft_noise(vec2(t.x * 1.3, t.y * 0.11) + 5.0) * 0.4;
			float white = smoothstep(0.42, 0.72, strand);
			vec3 c = mix(body * 3.0, vec3(0.90, 0.95, 0.98), white) * around;
			ALBEDO = vec3(0.0);
			EMISSION = c;
			ALPHA = mix(0.55, 0.94, white);
			ROUGHNESS = 0.4;
		}
	} else {
		float shine;
		vec4 t = look(UV, wnrm, shine);
		vec3 c = t.rgb * dye;
		float f = pow(1.0 - abs(dot(view, n)), 4.0);
		vec3 r = reflect(-view, n);
		vec3 sky = mix(sky_horizon, sky_zenith, smoothstep(-0.1, 0.6, r.y)) * cell.a * cell.a;
		// panes answer the sky a little differently from one to the next
		float pane = 0.75 + 0.5 * hash12(floor(wpos.xz * 1.0 - n.xz * 0.5) + floor(wpos.y));
		ALBEDO = c;
		EMISSION = c * (lit + fires(n) + shine * 2.0) + sky * (0.05 + 0.50 * f) * pane;
		ALPHA = clamp(t.a + (0.06 + f * 0.40) * dot(sky, vec3(0.4)), 0.0, 1.0);
		ROUGHNESS = 0.12;
	}
}

void light() {
	float s = ATTENUATION * (LIGHT_IS_DIRECTIONAL ? sunny : 1.0);
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * max(dot(NORMAL, LIGHT), 0.0) * s;
	// the one thing here that has the sun itself in it
	vec3 h = normalize(LIGHT + VIEW);
	SPECULAR_LIGHT += LIGHT_COLOR * pow(max(dot(NORMAL, h), 0.0), mix(420.0, 30.0, ROUGHNESS)) * s * 0.8;
}
