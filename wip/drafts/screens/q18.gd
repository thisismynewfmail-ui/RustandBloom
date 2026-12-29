func go() -> void:
	game.open("help", {"page": 6})
	await d._until(func(): return game.screen.age > 0.35, 3.0)
	var s = game.screen
	for p in s.PAGES.size() - 1:
		s.page = p
		await game.get_tree().process_frame
		await game.get_tree().process_frame
		var q: Rect2 = s.middle(1180, 690)
		var width := 0.0
		var need := -6.0
		var lines := []
		# (as it is worked out in `paint`)
		for l in s.PAGES[p][2]:
			var n: int = UI.flow(s._filled(l[2]), 16, 1180.0 - 214.0 - 24.0 - 108.0).size()
			lines.append(n)
			need += n * 22.0 + 48.0
		print(s.PAGES[p][0], ": ", s.PAGES[p][2].size(), " cards, needs ", need, " of ", q.size.y, " lines ", lines)
	game.shut_all()
