shader_type canvas_item;
// The glass of the great tube: it bows a little, its lines run across it, a brighter band goes down it now and then, and at its edges it is darker.

uniform vec4 glow : source_color = vec4(0.45, 1.0, 0.66, 1.0);
uniform float lit = 1.0;

void fragment() {
	vec2 p = UV * 2.0 - 1.0;
	float line = 0.5 + 0.5 * sin(FRAGCOORD.y * 3.14159 * 0.9);
	float band = exp(-pow((fract(UV.y - TIME * 0.11) - 0.5) * 9.0, 2.0)) * 0.035;
	float edge = pow(abs(p.x), 5.0) + pow(abs(p.y), 5.0);
	float a = 0.10 * line + clamp(edge * 0.55, 0.0, 0.62) + (1.0 - lit) * 0.75;
	vec3 c = glow.rgb * band / max(a, 0.02);
	// (a lamp of the room, in the glass)
	float shine = exp(-(pow((p.x + 0.62) * 3.0, 2.0) + pow((p.y + 0.80) * 7.0, 2.0)));
	COLOR = vec4(c + vec3(0.9, 0.95, 0.9) * shine * 0.5, clamp(a + band + shine * 0.10, 0.0, 1.0));
}
