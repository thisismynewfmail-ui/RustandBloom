# puts the hooks for black_box.gd into the scripts of a checkout: patch.py <checkout>
import sys,shutil,os
C=sys.argv[1]+'/godot/scripts/'
shutil.copy('/tmp/claude-0/s/988394540130/scratchpad/leak/bb/black_box.gd',C+'black_box.gd')
def edit(p,pairs):
    s=open(C+p).read()
    for old,new in pairs:
        assert s.count(old)==1,(p,s.count(old),old[:120])
        s=s.replace(old,new)
    open(C+p,'w').write(s)
edit('game.gd',[
("""	get_tree().auto_accept_quit = false
""","""	get_tree().auto_accept_quit = false
	if not args.has("shot"):
		BlackBox.begin()
"""),
("""	screen = s
	layer.add_child(s)
	s.begin(o)
""","""	screen = s
	BlackBox.note("opens %s %s" % [n, _of_whom(o)])
	layer.add_child(s)
	s.begin(o)
"""),
("""func shut(s: Screen) -> void:
	s.finish()
""","""func shut(s: Screen) -> void:
	BlackBox.note("shuts %s" % s.name)
	s.finish()
"""),
("""func shut_all() -> void:
""","""## What a page is about, for `black_box.gd`: numbers only.
static func _of_whom(o: Dictionary) -> String:
	var v := PackedStringArray()
	for k in ["id", "lot", "tab", "page", "box", "bench", "station", "st"]:
		if o.has(k):
			v.append("%s=%s" % [k, o[k]])
	return " ".join(v)


## Where one is, for `black_box.gd`.
func _where() -> String:
	var p := player.cam.global_position if player and player.is_inside_tree() else Vector3.ZERO
	return "%d %d %d, %s" % [p.x, p.y, p.z, screen.name if screen else "no page"]


func _exit_tree() -> void:
	BlackBox.farewell()


func shut_all() -> void:
"""),
("""	world.frame(dt, player.cam.global_position)
	fx.take(world.happenings())
""","""	BlackBox.beat(dt, _where)
	world.frame(dt, player.cam.global_position)
	fx.take(world.happenings())
"""),
])
s=open(C+'ui/screen.gd').read()
assert s.count("				hit[2].call()\n")==3
s=s.replace("				hit[2].call()\n","				_press(hit[1], hit[2])\n")
a="""				alt.call()
"""
assert s.count(a)==1
s=s.replace(a,"""				_press(String(hit[1]) + " (right)", alt)
""")
b="""## Clicked on nothing. Whatever the cursor carries is thrown out.
"""
assert s.count(b)==1
s=s.replace(b,"""## Do what that key is there for; and have it written down first, for whoever's game ends in the middle of it.
func _press(id: String, fn: Callable) -> void:
	BlackBox.note("%s: %s" % [name, id])
	fn.call()


"""+b)
open(C+'ui/screen.gd','w').write(s)
edit('ui/droid_page.gd',[("""				h[2].call()
			break
""","""				_press(h[1], h[2])
			break
""")])
edit('ui/title.gd',[
("""	worlds = Worlds.all()


func finish() -> void:
""","""	worlds = Worlds.all()
	if BlackBox.lost and word == "":
		word = "The last game ended in the middle of something. What it was doing is written down in %s. Press here to see where that is." % BlackBox.LOST.get_file()


func finish() -> void:
"""),
("""	for i in n:
		UI.text(self, r.position + Vector2(50, 26 + i * 21), v[i] + ("..." if i == n - 1 and v.size() > n else ""), 15, Color("ffe2b0"))
""","""	for i in n:
		UI.text(self, r.position + Vector2(50, 26 + i * 21), v[i] + ("..." if i == n - 1 and v.size() > n else ""), 15, Color("ffe2b0"))
	if BlackBox.lost and word.contains(BlackBox.LOST.get_file()):
		hot("lost", r, func(): BlackBox.show(); word = "")
"""),
])
s=open(C+'player.gd').read()
for old,new in [("			game.outcome(world.act(0))\n","			_does(verbs[0])\n			game.outcome(world.act(0))\n"),
 ("				game.outcome(world.act(2 if Input.is_key_pressed(KEY_SHIFT) and verbs.size() > 2 else 1))\n","				_does(verbs[2 if Input.is_key_pressed(KEY_SHIFT) and verbs.size() > 2 else 1])\n				game.outcome(world.act(2 if Input.is_key_pressed(KEY_SHIFT) and verbs.size() > 2 else 1))\n"),
 ("## What somebody is put together out of.\nfunc made_of(id: int) -> void:\n","## That is what one is about to do, and to what (`black_box.gd`).\nfunc _does(verb: String) -> void:\n	BlackBox.note(\"does: %s, to %s %s\" % [verb, aimed.get(\"kind\", \"none\"), aimed.get(\"id\", aimed.get(\"key\", \"\"))])\n\n\n## What somebody is put together out of.\nfunc made_of(id: int) -> void:\n")]:
    assert s.count(old)==1,old[:80]
    s=s.replace(old,new)
open(C+'player.gd','w').write(s)
