func go() -> void:
	var c := GDScript.new()
	c.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/mill/screens/src/drill_desks.gd")
	c.reload()
	var m = c.new(d)
	await m._come()
	print("before ", await m._before("tally"), " ", game.player.aimed.get("name"), " ", game.player.aimed.get("verbs"), " ", game.player.aimed.get("dist"))
	for go in 3:
		await d._press("use")
		for i in 12:
			await game.get_tree().process_frame
			print(go, " ", i, " ", game.screen.name if game.screen else "none", " age ", game.screen.age if game.screen else 0.0, " hot ", game.screen._hot.size() if game.screen else 0, " aimed ", game.player.aimed.get("name"), " toast ", game.hud.toasts.back() if "toasts" in game.hud and game.hud.toasts.size() > 0 else "")
		if game.screen:
			break
	game.shut_all()
	# (and this world is written down, so that it can be opened again)
	var dir := ProjectSettings.globalize_path("user://worlds/desks1")
	DirAccess.make_dir_recursive_absolute(dir)
	w.save(dir, "desks1", game.lore)
	var t := Time.get_ticks_msec()
	while w.saving() == "busy":
		await game.get_tree().process_frame
	print("written down in ", Time.get_ticks_msec() - t, " ms: ", DirAccess.get_files_at(dir))
