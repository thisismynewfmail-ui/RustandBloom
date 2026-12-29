import re
p='/tmp/claude-0/s/988394540130/scratchpad/copy/entry/rust/crates/bloom_mill/src/station/interview.rs'; t=open(p).read()
def r(a,b,n=1):
    global t
    assert t.count(a)>=1,('missing',a[:90]); 
    if n: assert t.count(a)==n,(a[:90],t.count(a))
    t=t.replace(a,b)
r("k.cube_r([0.0, 1.035, -0.712], [0.70, 0.175, 0.020], [-21.0, 0.0, 0.0], S::OIL.polish(0.6))","k.cube_r([0.0, 1.045, -0.700], [0.70, 0.185, 0.030], [31.0, 0.0, 0.0], S::OIL.polish(0.6))")
# ---- whoever is not at home does not answer. It asks all the same
r('''        s.say(t, Voice::Victim, about);
        if !self.wakes { return; }
''','''        if !self.wakes { return; }
        s.say(t, Voice::Victim, about);
''')
i=t.index("impl Interview<'_> {")
head,body=t[:i],t[i:]
n0=body.count("Voice::Victim")
body=re.sub(r"s\.say\(([^;]*?), Voice::Victim, ([^;]*?)\);",r"self.cries(s, \1, \2);",body)
body=body.replace("self.cries(s, t, about);","s.say(t, Voice::Victim, about);",1)
t=head+body
print(n0,'said by victims;',t.count('self.cries('),'now only by those who can')
r("    /// They say something, and it goes on so long.\n",'''    /// Something that is not an answer.
    fn cries(&self, s: &mut Score, t: f32, about: &'static str) {
        if self.wakes { s.say(t, Voice::Victim, about); }
    }
    /// They say something, and it goes on so long.
''')
r('''        s.say(b + 0.9, Voice::Staff, "ask");
''','''        s.say(b + 0.9, Voice::Staff, "ask");
        // (whoever does not answer is asked everything all the same)
        if !self.wakes { let w = s.dice.range(6.0, 9.0); s.say(b + w, Voice::Head, "silent"); }
''')
# ---- the lamp comes as near to you as it can
r('''    let (at, to) = (at.lerp(rest(q.near)''','''    let stands = there(STANDS);
    let (at, to) = (at.lerp(rest(q.near)''')
r('''    p.slide(q.at, at - rest(q.at));''','''    let at = stands + (at - stands).clamp_length_max(2.12);
    p.slide(q.at, at - rest(q.at));''')
j=t.index('    // ---- whoever has the lever\n')
L=[("Any","No answer."),("Exact","No answer. That is entered as an answer."),("Fond","You needn't, if you don't like to. I'll put: shy."),("Sour","It doesn't say anything. Those are the quickest."),("Soft","There's nobody in there. I still have to ask it."),("Keen","It won't say! In the end they all say something!")]
t=t[:j]+''.join('    Line { who: Voice::Head, about: "silent", temper: Temper::%s, text: "%s" },\n'%x for x in L)+t[j:]
open(p,'w').write(t)
