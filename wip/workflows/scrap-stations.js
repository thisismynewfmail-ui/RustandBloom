export const meta = {
  name: 'scrap-stations',
  description: 'Eight builders make the stations of the scrap works, three or four each: machine, movement, words, pictures',
  phases: [{ title: 'Build', detail: '29 stations, every option, every ending' }],
}
const S = '/tmp/claude-0/s/988394540130/scratchpad'
const R = '/home/user/RustandBloom'
const COMMON = `
You are a MACHINE BUILDER AND CHOREOGRAPHER on "Rust & Bloom" (${R}), an adult (18+) immersive sim. A huge scrap works for androids is being built: more than thirty stations, all connected, in which real androids of the game are hung up, sorted, taken apart, drained, pressed, melted, and sometimes put together again; most of them awake.
The measure is what was asked for: see notes/50_asked_for.md
(Giger here means ribs, vertebrae, tendons, tubes, wet black hose, bone grown into iron. Never anything sexual, no nudity, nothing that suggests it; everybody is a grown adult; only outer things come off; under an android there is moulded plate and seams.)

READ FIRST, whole: ${S}/notes/36_contract.md (binding), 41_working_rules.md (binding), 40_how_to_build_a_station.md (how the kit works), 42_interfaces.md, all in the same folder; 30_frame.md quickly; then, for each of your stations, BOTH entries in 31_stations_a.md and 32_stations_b.md (and their common pages: A sections 0 and 2, B section A).
Then the code: rust/crates/bloom_mill/src/station/{undoer,cuber,dock,robin,plain}.rs, phrases.rs, shapes.rs, kit.rs (signatures), score.rs (signatures), and your own files as they stand in.
Rough sketches exist: code ${S}/try_b/bloom_mill/src/station/b.rs, b2.rs and ${S}/try_a/mill (older kit: take measures and ideas, not files); pictures ${S}/mill/try_a_*.png, try_b_silhouettes.png, try_b_silhouettes2.png, try_b_heads.png.
WORK IN A COPY of the crate (41 says how), hand in your files by copying them back into the tree as soon as a station is good, one after another, so that others see them; never copy mod.rs or anybody else's file over the tree's: small edits there, after reading it again. Take the newest kit files from the tree into your copy now and then.

FOR EACH STATION, in this order:
1. The machine: silhouette first (from 9 m, in the dark: would one know it again? would one want to turn round?), then weight and joints, then the grown parts, then what has been mended and hung on. Something living moves in it all the time. Look at it in both houses.
2. Its habits, and its NOTICE: it knows that you are there.
3. The scores: every option, whole. The victim's face is what one looks at. Dice for order, side, tool, tempo, accident; what goes wrong and how they put it right; waiting; the small cruelties and the small kindnesses of whoever works it (cruel 0 and cruel 1 must look like two different people at the lever). Four seeds beside each other must differ in what one sees, not only in time. Bodies with limbs missing, trunks, tall ones (2.4 m), those who are off, must come through without nonsense.
4. Sounds, fx, cues, deeds, words (LINES: at least 24 a station).
5. 'mill check <id>' says: nothing wrong. Then pictures again: n=12 of each option; the moment itself close up (far=2.5, high= at the face); 'cruel=0' against 'cruel=1'; 'near=1' for the notice; house=1. LOOK at them with the Read tool, be merciless, do it again. At least three rounds of looking and improving for every station: the first version is never the good one. If in doubt between more parts and better movement: better movement.
The files are as long as they need to be (undoer.rs is 230 lines; a great one may have 600). Comments and names plain British prose.
Report at the end: for each station what it does in its best moment, what is not as you wanted, sockets that differ from the contract, sounds you used by name that are new, what you had to change in files that are not yours.
`
const JOBS = [
  ['street', 'weigh, tally, receive, hang', 'These four are what everybody sees first, the player and the townspeople: polite, municipal, exact, and one understands too late. `tally` has nobody in it but the Clerk\'s head on its long neck: make the search for somebody by name (`find`) a small opera of drums, tubes and paper.'],
  ['entry', 'strip, sorter, gills, interview', '`sorter` is THE main machine of the user\'s request ("the main recycling center machine sorts the androids based on parts and overall quality, all extensively animated and practically done"): it must be the most impressive of all, take a real minute, bend every limb, let six figures fall, and give a verdict that one dreads. Begin with it.'],
  ['apart', 'undoer (exists: make it better and add `drawing`, `asleep`, `remake`), pull, header', 'The three that take somebody apart. The undoer is the lead\'s and stands: look at it with fresh eyes, improve its silhouette, its hands and its choreography, keep its ids. `drawing` and `pull` are two of the great images of the whole works, and "And how is that at the back?" is the third.'],
  ['veins', 'drain, lamps, unwind, scullery', 'The Heart is the pulse of the house: it is seen from every floor. The lamps burn on whoever hangs there. The loom plays them like a puppet by the thread that leaves them. The Missus is a pair of hands.'],
  ['skulls', 'headline, exam, wipe, quiet', 'Heads only; the quietest floor and the worst. Faces at arm\'s length: lids, gaze, lips (`lid`, `eyes`, `lips`, `power`, `shows`), what they see, what they read as it goes past. `headline` keeps eight at once (`places`): every job is one step of the roundabout.'],
  ['hands', 'vault, graft, rebuild, hopper', 'What becomes of them that is not death: a place on a wall, a till, somebody else\'s hands, a funnel. `vault`: the wall is furniture, you build brows, rails, mast, claw, librarian. `hopper` keeps up to 24: a funnel in which somebody sits among other people\'s arms and sits a little lower with every swallow.'],
  ['break', 'jaws, shredder, cuber (exists: move it back behind the dock, add `bits`, `pair`, the Packer; make it better), mangle', 'The user\'s "CRUSHERS AND SHREDDERS" and "TRASH COMPACTOR". Read how `chamber`, `wall`, `jaws`, `drives`, `melts`, `moves_room` press a real body (squash.rs, body.rs Crush): a colleague is making squash.rs and the game\'s shader better at this moment, the calls in the score stay as they are. Whoever is cubed or rolled flat is still awake afterwards. Show the moment, and the moment after.'],
  ['fire', 'furnace, ladle, magnet, forge', 'The user\'s "HOT MOLTEN METAL", and what one sees of the works from every floor when one looks down. Great machines: up to 13 m high and 9 m wide. Light is made by them: `Dof::Heat`, lamps, `Fx::{Pour, Slag, Embers, Fire, Steam}`; doors that open and turn a hall orange. The mood pictures of the user: /tmp/claude-0/-home-user-RustandBloom/4bd6f8f5-744e-56f9-a1dd-56cfed2339a6/images/23.jpg to 26.jpg (mood only, copy nothing).'],
]
phase('Build')
const out = await parallel(JOBS.map(([key, ids, more]) => () => agent(`${COMMON}\nYOUR STATIONS: ${ids}.\n${more}`, { label: `stations:${key}`, phase: 'Build' }).then(r => ({ key, report: r }))))
return out.filter(Boolean)
