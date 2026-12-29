#!/usr/bin/env python3
"""The table of the stations for docs/systems/scrap-works.md and the one of the head machines, out of table.txt (that comes out of the crate: ./gen table). What a station does is written here by hand; who it is,
where it stands, who runs it and what can be asked of it is not."""
import sys, re
HERE = '/tmp/claude-0/s/988394540130/scratchpad/mill/docs/'
makes, order = {}, []
cur = None
plan = True
for line in open(HERE + 'table.txt', encoding='utf-8'):
    line = line.rstrip('\n')
    if line.startswith('---'): plan = False; continue
    if line.startswith('@'):
        f = line[1:].split('|')
        cur = f[0]; order.append(cur)
        makes[cur] = dict(name=f[1], plan=plan, rest=f[2:], options=[])
    elif line.startswith('  '):
        makes[cur]['options'].append(line[2:].split('|'))
SHARED = ['in', 'out', 'torn', 'dark', 'wake', 'mend', 'wiped']

DOES = {
 'weigh': "Whoever is given up stands on one pan. They are weighed, given a number and a page in the ledger, and paid for; then they go down through the wall behind them. It is the only station at which anybody who was born signs anything.",
 'receive': "The plate has let them down before it. It takes them on its tongue and swallows them, as far as the cloakroom.",
 'hang': "The wheel with the empty frames. Whoever lies on the couch is stood up, measured, and closed into a frame; the same one lets somebody down again who is fetched.",
 'strip': "Takes off them what they have on them and about them. All of it goes up to the Store along a wire, under their number.",
 'sorter': "Looks at every part of them and says the letter. What becomes of them follows from that and from nothing else.",
 'gills': "The rail runs through a dip, and they with it. Soil comes off, and paint; whoever is to be sold whole is polished.",
 'interview': "One in three of them is asked something first: who else is at home, whether they are quite well. Whoever has an S on them goes there before they are offered anything.",
 'tally': "The counting-house. Nobody is ever in it. It is asked where somebody is; it hears objections, sets what is due in a shift, and stops floors.",
 'undoer': "The careful bay. Arms and legs come off somebody who is worth it, in order, one grade the worse and no more. (`remake` it can do, but there is no lever for it: what comes off is gone by the belt at once, and people are put together two floors down.)",
 'pull': "The same for whoever is not worth it, with four chains. What comes off goes straight down the mouth.",
 'header': "Takes the head off. The head is who they are, and goes on to a cup; what stays in the frame is a trunk. It can also set one on again.",
 'drain': "Takes the oil out of somebody, or out of what is left of them. Every ram in the house is driven by it.",
 'lamps': "Takes what is left in their cell, and lights the bay with it. What nobody reads by goes into the lamps of the house.",
 'unwind': "Winds the wire out of their limbs, and out of a trunk. Whatever has no wire in it any more hangs.",
 'headline': "First thing for every head: rinsed, brushed, dried, a chart, a price. It keeps eight at a time, and every job is one step for all of them.",
 'exam': "Looks into a head, tries its eyes and its voice, and asks what it remembers best. That goes ahead of it to the comb.",
 'wipe': "Combs memories out of a head, on to a reel that is for sale. A reel can be wound back.",
 'quiet': "Switches a head off, half off, or on again.",
 'vault': "The wall of faces. Puts away, fetches, reads, turns to the wall, puts apart.",
 'scullery': "Washes arms, legs and trunks, and hangs them on the line: up to the Store, or next door on to a peg.",
 'rebuild': "Puts somebody together out of a head, a trunk and whatever hangs on the pegs; puts one new limb on somebody; or offers somebody a post in the house.",
 'graft': "Plants a head in whatever it has been ordered for: a till, a lantern, a signal. It can take one out again.",
 'copyist': "Makes a second one out of a head, and the first one watches ([its own page](machines-with-heads.md)).",
 'hopper': "The crop. What nobody wants on a peg falls in here, and is let down to the belts under it, by sorts. Now and then there is somebody among it.",
 'shredder': "Two shafts of hooks, and two heads that run them, who were sold as a pair. It is the end of whoever goes through.",
 'jaws': "Teeth, one stroke to a beat. It takes whoever is too large for anything else, and is the end of them.",
 'book': "Takes a mould of somebody in sand, in which nothing happens to them, and pours it full: a likeness, for the Store.",
 'mangle': "Two rolls. Whoever goes through is as flat as a door afterwards, and is somebody, and awake.",
 'cuber': "The press. Whoever has been in it is half a metre each way, and is somebody, and awake. So is nearly everybody in the stack.",
 'furnace': "Melts what is put in. It is the end of whoever goes in by the door, and the beginning of whatever the house casts.",
 'ladle': "Carries the iron from the furnace to the wheel or, where there is one, to the book, or empties itself into the pit.",
 'cast': "Twelve moulds on a wheel. What falls out has the numbers stamped on it of all who are in it.",
 'forge': "Hooks for the Line, plates for the rolls, a hoop round a cube, a bent limb made straight; and the egg, which is a joke of his.",
 'stacker': "Lays the cubes in a wall with their faces outward, and draws one out of it when it is asked for.",
 'magnet': "Carries what lies on the heap to the furnace or, in a basket, up to the crop.",
}
WHO = {
 'weigh': 'Cashier', 'receive': 'Usher', 'hang': 'Slip', 'strip': 'Attendant', 'sorter': 'Auntie', 'interview': 'Registrar', 'tally': 'Clerk', 'undoer': 'Valet, and Dresser at the second', 'pull': 'Lever', 'header': 'Barber', 'drain': 'Count', 'lamps': 'Sister',
 'unwind': 'Seamstress', 'exam': 'Doctor', 'wipe': 'Reader', 'quiet': 'Nurse', 'vault': 'Librarian', 'rebuild': 'Outfitter', 'graft': 'Gardener', 'hopper': 'Cook', 'shredder': 'the Twins', 'book': 'Pattern', 'mangle': 'Laundress', 'cuber': 'Packer', 'furnace': 'Stoker',
 'ladle': 'Kettleman', 'forge': 'Smith', 'stacker': 'Mason', 'magnet': 'Crane',
}
def low(s): return s[:1].lower() + s[1:] if not s.startswith(('I ', 'B:')) else s
def takes(o): return o[3]
def options(m, shared=True):
    v = [f"`{o[0]}` {o[1].rstrip('?.') + ('?' if o[1].endswith('?') else '')}" for o in m['options'] if shared or o[0] not in SHARED]
    return ' · '.join(v)
FLOORS = [
 ('In the street, and on Receiving (-7)', ['weigh', 'receive', 'hang', 'strip', 'sorter', 'gills', 'interview', 'tally']),
 ('Taking apart (-14)', ['undoer', 'pull', 'header', 'drain', 'lamps', 'unwind']),
 ('Heads (-21)', ['headline', 'exam', 'wipe', 'quiet', 'vault']),
 ('Making (-28), and the Crop', ['scullery', 'rebuild', 'graft', 'copyist', 'hopper']),
 ('The breaking deck (-40, in Kurogane -41)', ['shredder', 'jaws', 'book', 'mangle', 'cuber']),
 ('The foundry (-47)', ['furnace', 'ladle', 'cast', 'forge', 'stacker', 'magnet']),
]
def stations():
    done = []
    out = []
    for title, ids in FLOORS:
        out += [f'**{title}**', '', '| | where | who runs it | what it does, and to whom | what can be asked of it |', '|---|---|---|---|---|']
        for i in ids:
            m = makes[i]; done.append(i)
            metro, kuro, runs = m['rest'][0], m['rest'][1], m['rest'][2]
            where = metro.replace(' x2', ', two of them') if metro == kuro else f"{metro.replace(' x2', ', two of them')}; Kurogane {kuro if kuro != 'none' else 'has none'}"
            if metro.replace(' x2', '') == kuro and 'x2' in metro: where = f'{kuro}; Meridian has two'
            who = {'nobody': 'nobody', 'staff': f"{WHO.get(i, '')}, of the staff"}.get(runs) or (WHO.get(i, '') + (', two heads' if 'x2' in runs else ', a head'))
            out.append(f"| `{i}`, *{m['name']}* | {where} | {who} | {DOES[i]} | {options(m, shared=(i != 'copyist'))} |")
        out.append('')
    missing = [i for i in order if makes[i]['plan'] and i not in done]
    assert not missing, missing
    n = sum(len(makes[i]['options']) for i in done)
    sys.stderr.write(f"{len(done)} stations, {n} options\n")
    return '\n'.join(out)
if False:
    print(stations())

LIMB = {
 'lamp': ("one street lamp in five or so", "a neck, and lids. The light is struck behind her skull and comes out through her eyes and between the leaves that shut over her"),
 'signal': ("where two streets cross", "two arms with blades at the end of them, folded before the chest when nobody comes"),
 'post': ("markets, squares", "one finger, that tells the truth, and a needle that goes over a map"),
 'terminal': ("libraries, offices, banks, the watch", "a mouth: forty type bars for teeth. What they strike comes out under her chin"),
 'till': ("shops", "one hand, that turns things over, rings a coin and counts change. The drawer goes right through her every time it opens"),
 'niche': ("beside a front door, of whoever can afford it", "a face that is let see out: ribs that open when somebody rings, two ears, a flap for everybody who may be at home"),
 'fortune': ("arcades, casinos, the pavement of a night street", "two hands that hold her from behind and shut her eyes for her; and a card"),
 'bell': ("rich houses, museums, any people", "breath, so that the glass mists; and two wires to the corners of her mouth, drawn for as long as somebody looks"),
 'rack': ("the factory, the scrap works, evidence rooms, pawnbrokers", "none of theirs. What runs along before them with a lamp and one long finger is the house's. Six to a chest"),
 'frame': ("where they are made", "none either. Something like a heron stands behind each of the three and lifts their lids"),
 'heap': ("the yard of a scrap works, behind a pawnbroker's, on ground that is nobody's", "none. Eight leads look for whichever neck they can find"),
}
def heads():
    out = ['| | where it stands | what it has been given back | what is its own (besides the seven they all share) |', '|---|---|---|---|']
    for i in ['lamp', 'signal', 'post', 'terminal', 'till', 'niche', 'fortune', 'bell', 'rack', 'frame', 'heap']:
        m = makes[i]
        out.append(f"| `{i}`, *{m['name']}* | {LIMB[i][0]} | {LIMB[i][1]} | {options(m, shared=False)} |")
    have = {i for i in order if not makes[i]['plan'] and makes[i]['rest'][0] == 'Head'}
    assert have == set(LIMB), have ^ set(LIMB)
    return '\n'.join(out)
