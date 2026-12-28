// Metal that has not set. It creeps; a skin forms on it, breaks into plates and sinks again; between the plates one sees how hot it is. Square by square, in the
// colours that everything hot has here. Wants `soft_noise`, `hash12` (`light.gdshaderinc`) and `glow_of` (`hearth.gdshaderinc`).
//   t      squares of the painting, 32 to the metre
//   h      how hot: 0 it has nearly set .. 1 there is no skin on it at all
vec3 molten(vec2 t, float h, float clock) {
	t = floor(t);
	vec2 flow = vec2(soft_noise(t * 0.030 + clock * 0.023), soft_noise(t * 0.030 + 9.0 - clock * 0.019)) * 30.0;
	float n = soft_noise((t + flow) * 0.085 + vec2(clock * 0.045, 0.0)) * 0.60 + soft_noise((t - flow * 0.6) * 0.21 - clock * 0.03) * 0.27 + soft_noise(t * 0.52 + clock * 0.05) * 0.13;
	float skin = n - mix(0.30, 0.74, h); // above nought it has a skin
	// at the rim of a plate it is orange, and in the middle nearly black
	float heat = skin < 0.0 ? 0.70 + min(-skin * 2.4, 0.30) : 0.60 - skin * 4.2;
	heat += (soft_noise(vec2(clock * 0.8, hash12(floor(t / 11.0)) * 40.0)) - 0.5) * 0.13;
	return glow_of(clamp(heat, 0.14, 0.99));
}
