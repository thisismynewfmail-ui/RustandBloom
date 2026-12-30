shader_type canvas_item;
// What one sees the hall through who looks out of somebody else's eyes: their lids, which meet between one place and the next, and the edge of what an eye can see.

uniform float shut = 0.0; // 0 open .. 1 they have met
uniform float edge = 0.0; // 0 one's own eyes .. 1 somebody else's
uniform float right = 1.0; // so much of the width of the picture is to be seen; there is a page before the rest
uniform vec3 skin = vec3(0.10, 0.05, 0.04);

void fragment() {
	vec2 p = vec2(UV.x / max(right, 0.05), UV.y);
	float x = p.x * 2.0 - 1.0;
	float bow = clamp(1.0 - x * x, 0.0, 1.0);
	// (the upper one does nearly all of it)
	float up = mix(-0.10 + 0.16 * (1.0 - bow), 0.60 + 0.03 * bow, shut);
	float low = mix(1.08 - 0.12 * (1.0 - bow), 0.60 + 0.03 * bow, shut);
	float soft = mix(0.050, 0.012, shut);
	float a = 1.0 - smoothstep(up - 0.004, up + soft, p.y) * (1.0 - smoothstep(low - soft, low + 0.004, p.y));
	// lashes, or what they have there
	float lash = step(0.5, fract(p.x * 74.0)) * (1.0 - smoothstep(up + 0.004, up + 0.030, p.y)) * step(up - 0.01, p.y);
	a = max(a, lash * 0.55 * edge);
	float far = length(vec2(x * 0.92, (p.y - 0.5) * 1.9));
	float dim = smoothstep(0.80, 1.45, far) * 0.72;
	a = max(a * max(edge, step(0.001, shut)), dim * edge);
	COLOR = vec4(skin * (0.25 + 0.35 * smoothstep(up - 0.10, up + 0.02, p.y)) * (1.0 - shut * 0.7), clamp(a, 0.0, 1.0));
}
