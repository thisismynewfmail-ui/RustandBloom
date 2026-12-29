extends RefCounted
const P := "/tmp/claude-0/s/988394540130/scratchpad/mill/desks/pics/"
func run(m) -> void:
	var p = await m.page("works_desk", {"st": "header"})
	await m.wait(0.6)
	await m.shoot(P + "desk_a.png")
	m.press("lever:draw")
	p.slow = 0.95
	m.over("lever:draw")
	await m.wait(0.6)
	m.press("go")
	await m.wait(2.6)
	m.over("slip")
	await m.shoot(P + "desk_b.png")
