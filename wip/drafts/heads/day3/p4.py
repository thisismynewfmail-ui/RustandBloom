import sys
def sub(s,a,b,n=1):
    assert s.count(a)==n, '%d times: %s'%(s.count(a),a[:90])
    return s.replace(a,b)
root=sys.argv[1]
p=root+'/rust/crates/bloom_godot/src/heads.rs'; s=open(p).read()
s=sub(s,'''    /// `each`: every one of them by itself, the nearest first (`Heads::each`).
    #[func]
    fn heads_ready(&self) -> VarDictionary {
        let (works, machines) = self.works.count();
        vdict! { "each"''','''    /// `each`: every one of them by itself, the nearest first (`Heads::each`). `used`: what all of those about have done since the world was opened, whether they are drawn or not: make, what, by whom (0 nobody, 1 the player, 2
    /// somebody else), how often.
    #[func]
    fn heads_ready(&self) -> VarDictionary {
        let (works, machines) = self.works.count();
        let used: Option<VarArray> = self.stage(|st| st.used_so_far().into_iter().map(|u| varray![u.0, u.1, u.2 as i64, u.3 as i64].to_variant()).collect());
        // (it is not said while the town is thinking: whoever wants to know asks again)
        let mut d = vdict! { "each"''')
s=sub(s,'''"heaviest" => self.heads.floor.weighs().2.as_str() }
    }
''','''"heaviest" => self.heads.floor.weighs().2.as_str() };
        if let Some(v) = used { d.set("used", &v); }
        d
    }
''')
open(p,'w').write(s)
p=root+'/godot/scripts/drill_attended.gd'; s=open(p).read()
a=s.index("## Hour after hour, from one such place to the next."); b=s.index("# ------------------------------------------------------------- what it costs\n")
s=s[:a]+'''## So often they have been asked for something so far, and by whom: "till sale, somebody" -> 3. (`heads_ready`: all of those about, whether they are drawn or not.)
func _used() -> Dictionary:
	var n := {}
	var r: Dictionary = game.world.heads_ready()
	while not r.has("used"):
		await game.get_tree().process_frame
		r = game.world.heads_ready()
	for u: Array in r["used"]:
		n["%s %s, %s" % [u[0], u[1], ["by itself", "you", "somebody"][u[2]]]] = int(u[3])
	return n


## Hour after hour, from one such place to the next. What nobody has asked for and nobody has told anybody to do is what is counted. In a day (`hours=17`) nine sorts of the eleven at the least are to have been about something, and people are to have
## gone up to the tills, the terminals and the boxes beside the doors many times.
func _attended_day() -> void:
	var w: BloomWorld = game.world
	w.garden(false)
	w.god(true)
	for c: int in _peoples():
		w.live(false, 1.0)
		var all: Array = w.heads_about(c)
		var stops := _tour(all, int(game.args.get("stops", "8")))
		if stops.is_empty():
			d._check("there is a town with some of them in it", false)
			continue
		var many := {}
		for q: Dictionary in all:
			if int(q["place"]) == 0:
				many[q["make"]] = many.get(q["make"], [0, 0, 0])
				many[q["make"]][0] += 1
				many[q["make"]][1] += int(q["who"] != 0)
				many[q["make"]][2] += int(q["on"])
		d._because("in %s (how many there are, with somebody in them, and awake): %s" % [stops[0]["town"], many])
		d._because("we go to %s" % "; ".join(stops.map(func(q): return str(q["near"]))))
		w.set_time(float(game.args.get("from", "7")), 0.8)
		var hours := int(game.args.get("hours", "17"))
		var first: Dictionary = await _used()
		var was := first
		for h in hours:
			var q: Dictionary = stops[h % stops.size()]
			await _before(q, 1.8)
			var until: float = floorf(d._hour()) + 1.0
			var t := 0.0
			while t < 120.0 and (d._hour() < until and d._hour() > until - 1.5):
				await _go(beat * 20.0)
				t += beat * 20.0
			var now: Dictionary = await _used()
			var new := []
			for k: String in now:
				if now[k] > was.get(k, 0):
					new.append("%s %d" % [k, now[k] - was.get(k, 0)])
			was = now
			d._because("%5.2f  at the %s: %d people about; %s" % [d._hour(), q["make"], w.people().size(), ", ".join(new)])
		var n := {}
		var by_make := {}
		var asked := {}
		var keys := was.keys()
		keys.sort()
		for k: String in keys:
			n[k] = was[k] - first.get(k, 0)
			if n[k] > 0 and not k.ends_with(", you"):
				d._because("    %-34s %d" % [k, n[k]])
				by_make[k.get_slice(" ", 0)] = by_make.get(k.get_slice(" ", 0), 0) + n[k]
				if k.ends_with(", somebody"):
					asked[k.get_slice(" ", 0)] = asked.get(k.get_slice(" ", 0), 0) + n[k]
		d._because("gone up to by somebody: %s" % asked)
		var idle := KINDS.keys().filter(func(m): return not by_make.has(m))
		d._check("in %d hours in %s nobody had to be told: %d sorts of eleven, %s%s" % [hours, stops[0]["town"], by_make.size(), by_make, "" if idle.is_empty() else "; and nothing was done at a %s" % ", or a ".join(idle.map(func(m): return KINDS[m]))], by_make.size() >= 9)
		for make: String in ["till", "terminal", "niche"]:
			d._check("people have gone up to a %s many times: %d" % [KINDS[make], asked.get(make, 0)], asked.get(make, 0) >= maxi(1, hours / 2))
	w.live(true, 1.0)


'''+s[b:]
s=sub(s,'''## else goes up to them. `drill=attended_day hours=17`: a day in a town, from place to place, and nobody is told to do anything: how often whom has been about what, and for whom.
''','''## else goes up to them. `drill=attended_day hours=17`: a day in a town, from place to place, and nobody is told to do anything: how often each of them has been about what, and for whom.
''')
open(p,'w').write(s)
print("ok")
