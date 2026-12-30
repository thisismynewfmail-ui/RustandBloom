# my own play folder: `try porter:one,magpie:eye` sends somebody before each of them, in a town
p='/tmp/claude-0/s/988394540130/scratchpad/play_intake/godot/scripts/studio_live.gd'
s=open(p).read()
if '"try":' not in s:
    a='''				"sight":
'''
    assert s.count(a)==1
    s=s.replace(a,'''				"try":
					var g := GDScript.new()
					g.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/mill/intake/people.gd")
					g.reload()
					g.new().go(at, w, a, q[1])
'''+a)
    open(p,'w').write(s); print('patched')
