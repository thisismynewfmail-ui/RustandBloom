C='/tmp/claude-0/s/988394540130/scratchpad/copy/music/godot/scripts/'
def edit(p, subs):
    s=open(p).read()
    for a,b in subs:
        assert a in s, (p, a[:140])
        assert s.count(a)==1, (p, s.count(a), a[:80])
        s=s.replace(a,b,1)
    open(p,'w').write(s)
s=open(C+'sounds.gd').read()
i=s.index('## (Every word about how loud a player is that is playing is laid aside by the engine')
j=s.index('## Weather, insects, the hum of a crowd', i)
s=s[:i]+'''## How loud a player is that is playing. As the engine is written it lays aside the word it had about that whenever it is told another, and throws it away two pictures later, whether whoever mixes has read it to the end or not;
## and if they are held up in the middle of it, that is the end of the game. So it is told only while nobody mixes, and only what has changed. (That holds for `AudioStreamPlayer`. One that has a place, `AudioStreamPlayer3D`, only
## makes a note of it.)
static func _so_loud(p: AudioStreamPlayer, db: float) -> void:
	if absf(p.volume_db - db) > 0.0005:
		AudioServer.lock()
		p.volume_db = db
		AudioServer.unlock()


'''+s[j:]
open(C+'sounds.gd','w').write(s)
edit(C+'mill_noise.gd',[
 ("""		# (the engine is told what has changed, and not the same in every picture: `_so_loud` in `sounds.gd` says why)
		if absf(p.volume_db - linear_to_db(maxf(now, 0.0005))) > 0.0005:
			p.volume_db = linear_to_db(maxf(now, 0.0005))
""","""		# (the engine is told what has changed, and while nobody mixes: `_so_loud` in `sounds.gd` says why)
		if absf(p.volume_db - linear_to_db(maxf(now, 0.0005))) > 0.0005:
			AudioServer.lock()
			p.volume_db = linear_to_db(maxf(now, 0.0005))
			AudioServer.unlock()
"""),
])
edit(C+'arms_noise.gd',[
 ("""		p.volume_db = linear_to_db(maxf(q["now"], 0.001))
		if p is AudioStreamPlayer3D:
			p.max_db = p.volume_db
			p.global_position = p.global_position.lerp(q["at"], 1.0 - exp(-dt * 25.0))
""","""		var db := linear_to_db(maxf(q["now"], 0.001))
		if p is AudioStreamPlayer3D:
			p.volume_db = db
			p.max_db = db
			p.global_position = p.global_position.lerp(q["at"], 1.0 - exp(-dt * 25.0))
		elif absf(p.volume_db - db) > 0.0005:
			# (while nobody mixes: `_so_loud` in `sounds.gd` says why)
			AudioServer.lock()
			p.volume_db = db
			AudioServer.unlock()
"""),
])
print('done')
