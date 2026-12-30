# lays the sentences about the rail into the book (run in motion/work)
def ed(p, reps):
    s=open(p).read()
    for a,b in reps:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(p,'w').write(s)
ed('docs/systems/scrap-works.md',[
('''does something, if it is only nothing (`Does`): pulls at the cuff,''','''does something, if it is only nothing (`Does`), and it is seen (`Look::does`: the rail, the cups and the belts ask it of their body, each does it in [a way of its own](androids-moving.md#nobody-is-only-their-class)): pulls at the cuff,'''),
('''a dozen of them are one model. Whoever comes near has a face of their own again in the same picture |''','''a dozen of them are one model, and their heads go on looking about and shutting their eyes, each as long and as far as is its way. Whoever comes near has a face of their own again in the same picture |'''),
])
s=open('docs/systems/scrap-works.md').read()
a='`bloom_godot/src/works_ways.rs` does the same beside it for everything that is under way or put away.'
assert s.count(a)==1
i=s.index(a); j=s.index('\n',i)
s=s[:j]+'''
   A frame swings, and a cuff gives, because of what whoever hangs there does (`Animator::tug`): there is one cause for both. What goes on about them it tells them (`Animator::hears`): who looks on, who hangs before and after them, where it is
   warm, and in how many seconds something is done to somebody near by (`Look::next`); some of them know what to do with that second and a half.'''+s[j:]
open('docs/systems/scrap-works.md','w').write(s)
