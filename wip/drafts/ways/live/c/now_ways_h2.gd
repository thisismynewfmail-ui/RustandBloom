extends RefCounted
var d: Node
var game: Node
var w: BloomWorld
var l: RefCounted
func run(drill: Node, g: Node) -> void:
	d = drill
	game = g
	w = g.world
	var s := GDScript.new()
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/mill/ways/live/lib.gd")
	s.reload()
	l = s.new(d, g)
	await go()
func go() -> void:
	d._late = 300.0
	game.shut_all()
	game.args["culture"] = "2"
	game.args["pad"] = "1"
	var p: Player = game.player
	var m = l.mill()
	if not await m._down(Vector3(18.0, -46.0, 8.5)): return
	for id in [17337]:
		for go in 10:
			w.player_at(w.settle(w.feet_of(id) + Vector3(1.4, 0.0, 0.0).rotated(Vector3.UP, go * 1.6)))
			await d._until(func(): m._look(w.feet_of(id) + Vector3(0, 0.26, 0)); return int(p.aimed.get("id", 0)) == id, 2.0)
			var a: Dictionary = p.aimed.duplicate()
			var ev := []
			var e := InputEventJoypadButton.new()
			e.button_index = d.Pad.KEYS.find_key("use")
			e.pressed = true
			Input.parse_input_event(e)
			for i in 30:
				await game.get_tree().process_frame
				if i == 1:
					var f := InputEventJoypadButton.new()
					f.button_index = e.button_index
					f.pressed = false
					Input.parse_input_event(f)
				if i < 4 or i % 6 == 0: ev.append("%s%s" % ["P" if Input.is_action_pressed("use") else "-", game.screen.name if game.screen else "."])
			print(">> ", go, " me ", w.works_spot(w.player_spot(), true), " aims ", a.get("id"), " ", a.get("name"), " ", ev, " free ", p.get("free"), " told ", m._told())
			game.shut_all()
			await d._wait(0.6)
