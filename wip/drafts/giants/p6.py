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
sub("## Do not\n","""## Looking at them

`rust/crates/bloom_mill/examples/great.rs` draws them without the game: `great out.png tower:1#brick t=24.9 beside=-3,0,-5.6,150` is Monday, somebody
who sits under her, and somebody who stands beside it, by whom one sees how large that is. Several names are several machines on one beat
(`tower:1 tower:2@16,0,0`), `house=1` is the black house, `seed=` somebody else, `grain=0.13` what one sees from far off. It wants a folder of
dolls in `DOLLS`; the example `doll` of `bloom_core` makes them.

It also says things: with `cues=1` what is heard and done, and on which beat; with `through=1` which part of a machine goes through whoever is in
it, and from when to when. What holds them is among that. Whatever else is there has to be mended: `mill check` does not look for it.

## Do not
""")
sub("**Seen without the game:** `great`, an example of the same crate, see below.","**Seen without the game:** `great`, an example of the same crate; see \"Looking at them\".")
open(f,'w').write(t); print("page")
