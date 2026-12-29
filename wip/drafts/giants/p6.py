f='/tmp/claude-0/s/988394540130/scratchpad/copy/giants/docs/systems/great-machines.md'
t=open(f).read()
def sub(x,y):
    global t
    assert t.count(x)==1,(t.count(x),x[:90]); t=t.replace(x,y)
sub("| three blows, eight beats apart; a brick,","| two blows or three, eight beats apart, and turned in between; a brick,")
sub("| `hat` | on her throat,","| `lantern` | beside her neck | burns; shuts its leaves while she is tapped | |\n| `hat` | on her throat,")
sub("## Do not\n","""5. Let something go wrong in it now and then: a hand that slips, a bolt that sits fast, somebody who goes up with the die and is let fall.
   The dice of the score say so (`Score::dice`), and nothing heavy leaves its beat for it. Whoever stands there for a quarter of an hour sees
   eight people go through it; a test wants at least three ways among them.

## Do not
""")
open(f,'w').write(t); print("page")
