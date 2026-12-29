func go() -> void:
	w.live(true, 1.0)
	var a = w.me().get("t")
	for i in 12:
		await d._wait(0.5)
		print("t ", w.me().get("t"), " spot ", w.works_spot(Vector3.ZERO, false), " there ", w.works_there().size(), " faces ", w.faces(30.0).size())
