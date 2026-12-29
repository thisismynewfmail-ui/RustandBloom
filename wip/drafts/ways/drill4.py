p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/godot/scripts/drill_mill.gd'; s=open(p).read()
s=s.replace('''var _black := false

''','''var _black := false
var met: Array[int] = []  # whom one has had under one's arm last, for whoever takes a picture of them

''',1)
s=s.replace('''	await _bare_floor()
	await _press("alt")
	d._check("they can be set down,''','''	met = [id]
	await _bare_floor()
	await _press("alt")
	d._check("they can be set down,''',1)
s=s.replace('''	if not d._check("and a second one: %s" % w.person(on).get("name", "nobody"), on > 0):
		return
''','''	if not d._check("and a second one: %s" % w.person(on).get("name", "nobody"), on > 0):
		return
	met.append(on)
''',1)
s=s.replace('''	if not d._check("somebody is under one's arm", id > 0 and p.bears() == id):
		return
''','''	if not d._check("somebody is under one's arm", id > 0 and p.bears() == id):
		return
	met = [id]
''',1)
open(p,'w').write(s)
