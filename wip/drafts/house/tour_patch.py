p='/tmp/claude-0/s/988394540130/scratchpad/copy/house/godot/scripts/studio_tour.gd'
t=open(p).read()
def edit(a,b,n=1):
    global t
    assert t.count(a)==n,(t.count(a),a[:100]); t=t.replace(a,b)
edit('''## sees besides. `culture=2` is the municipal one, `culture=3` the black one; `of=` a town of that people wherever one began.
''','''## sees besides. `culture=2` is the municipal one, `culture=3` the black one; `of=` a town of that people wherever one began. `great=1`: the great one of their capital, and `at=v3` one of its views (`studio_hall.gd`).
''')
edit('''	for n in ["recycling centre", "reclamation yard"]:
''','''	for n in (["great reclamation works", "great reclamation yard"] if a.has("great") else ["recycling centre", "reclamation yard"]):
''')
open(p,'w').write(t); print('done')
