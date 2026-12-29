extends RefCounted
var names := ["one", "two"]
var kept := {}
func part(tree: SceneTree, n: int) -> int:
	var v := []
	for i in n:
		await tree.process_frame
		v.append(str(i) + names[i % 2])
	return v.size()
func until(tree: SceneTree, ok: Callable, most: int) -> bool:
	for i in most:
		if ok.call(): return true
		await tree.process_frame
	return false
func all(tree: SceneTree) -> int:
	var a := await part(tree, 2)
	var n := [0]
	var yes := await until(tree, func(): n[0] += 1; kept[n[0]] = names[0]; return n[0] > 3, 9)
	return a + int(yes)
