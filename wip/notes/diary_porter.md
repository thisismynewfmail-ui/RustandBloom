# What porter said and did, in order (85 steps), until everything was paused on 29 December at 08:38

**08:23** I'll start by reading the contract and the binding notes.
- 08:23 Bash: Read the contract for the intake set
- 08:23 Bash: Read the gate rules, latest news and file ownership
- 08:23 Bash: Read the gate rules in full
- 08:23 Bash: Read the last thirty lines of news
- 08:23 Bash: Read file ownership and open asks
- 08:23 Bash: Read the workshop scripts for copy, handin, takein and mem
- 08:23 Bash: Check the time, memory, disk and state of the tree
- 08:23 Bash: Create my copy of the sources and list the machine crate
- 08:23 Bash: Read the older contract for the works
- 08:23 Bash: Read the interface notes and working rules
- 08:24 Bash: Read how machines that move are made
- 08:24 Bash: Read the page on the scrap works
- 08:24 Bash: Read the table of stations
- 08:24 Bash: Read the first part of the score module
- 08:24 Bash: Read the second part of the score module
- 08:24 Bash: Read score.rs lines 450 to 700
- 08:24 Bash: Read score.rs lines 700 to 940
- 08:24 Bash: Read score.rs lines 940 to the end

**08:24** Now the bench, rig, shapes and arm modules.
- 08:24 Bash: Read the first half of the bench
- 08:24 Bash: Read the second half of the bench
- 08:24 Bash: Read the arms, hoses, chains and rams module
- 08:24 Bash: Read the larger shapes module
- 08:25 Bash: Read the first half of the rig module
- 08:25 Bash: Read the second half of the rig module
- 08:25 Bash: Read the body module
- 08:25 Bash: Read the phrases module
- 08:25 Bash: Read phrases.rs lines 44 to 310
- 08:25 Bash: Read phrases.rs lines 310 to the end
- 08:25 Bash: Read the checker, the dock and the idle scores
- 08:25 Bash: Read the stuffs, paint and dice
- 08:25 Bash: Read the checker in detail
- 08:25 Bash: Read the dock and the idle module
- 08:25 Bash: Read how the picture tool is used
- 08:25 Bash: Check memory ledger, news and decisions so far
- 08:25 Bash: Build the machines' picture tool in the background
- 08:25 Bash: Read the first part of strip.rs
- 08:25 Bash: See who is queued for memory
- 08:25 Bash: Stop my own waiting build and write a small build script
- 08:25 Bash: Build the picture tool in the background
- 08:25 Bash: Read strip.rs lines 20 to 200
- 08:25 Bash: Read strip.rs lines 200 to 420
- 08:25 Bash: Read strip.rs lines 420 to 760
- 08:25 Bash: Read strip.rs lines 760 to 1080
- 08:25 Bash: Check the build and the dolls
- 08:25 Bash: See what the intake builder has so far
- 08:25 Bash: Read strip.rs lines 1080 to 1400
- 08:25 Bash: Check the build queue
- 08:25 Bash: Ask the intake builder for the shared interface first
- 08:25 Bash: Read strip.rs lines 1400 to 1760
- 08:26 Bash: Read how strip opens a hand
- 08:26 Bash: Look for answers and the state of the others
- 08:26 Bash: Look at the core's layout and its things
- 08:26 Bash: Skim the shape of undoer.rs
- 08:26 Bash: Read what things there are in the game
- 08:26 Bash: Read stacks and bags
- 08:26 Bash: Find whether people wear a bag, and what strip really does
- 08:26 Bash: Check the queue and any answers
- 08:26 Bash: Read the whole of what the other builder proposes
- 08:26 Bash: Agree on the plate and tell the others my option ids
- 08:26 Bash: Read the diary of the hands group
- 08:26 Bash: Read the diary of the taking-apart group
- 08:27 Bash: Read how to build a station
- 08:27 Bash: List notes and pictures of existing stations
- 08:27 Bash: Check the queue, answers and new commits

**08:27** Let me look at the visual standard of the existing stations before designing mine.
- 08:27 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/entry/strip.png
- 08:27 Bash: List existing pictures of machines
- 08:28 Bash: Check the time, the queue, the answers
- 08:29 Bash: Read how the machines' sounds are listed
- 08:29 Bash: Read how one sound is made and the notes on sounds
- 08:31 Bash: Check the time, the queue, the answers
- 08:31 Bash: Read the plate as the other builder has it so far
- 08:31 Bash: See whether the interface has been settled
- 08:31 Bash: Look at what the other two are preparing
- 08:31 Bash: Read the patch the other builder works from
- 08:31 Bash: Check the newest form of the shared interface
- 08:31 Bash: Apply the shared interface to my copy
- 08:31 Bash: Read how the picture tool draws people and things
- 08:31 Bash: Read how the picture tool sets up a picture
- 08:31 Bash: Tell the others which shared pieces I will hand in
- 08:31 Bash: Check the queue
- 08:31 Bash: Add where a thing is kept and how dear it is to the shared interface
- 08:32 Bash: Draw stand-ins for things in the picture tool and let the check run with things
- 08:32 Bash: Let the trace run the same job as the check
- 08:34 Bash: Read the table of all things in the game
- 08:34 Bash: Check the queue and the tree

**08:36** Now I write the porter's body. First its geometry in one go.

**13:35** Where porter and magpie stand (for whoever goes on, should this one stop):
- In the shared tree: porter whole (6b36da9), magpie whole with eleven sounds and one that goes on (1d23624). Private trial crate: `mill/porter/try` (b.sh builds, t.sh tests, pic.sh one picture or strip, near.sh what it does with a visitor); sounds alone: `mill/porter/stry` (t.sh).
- Not handed in yet (in the trial crate, station/magpie*.rs): the glass away from them at their right pocket (`at_pocket`), where they look, what it does with a visitor laid over what it is about (`Bird::over`).
- Next: library (`lb porter`), both in the running game with `WITH=row` in both houses, then the last hand-in, delete `copy/porter/target`, report.

**15:25** Where porter and magpie stand:
- In the shared tree: everything up to f1f3ba8 (things fall on the grating so that the arm that fetches them has its elbow out to the side). `mill/porter/try` is ahead of that by two small things, not handed in yet: porter_score.rs `dismisses` (whoever is let go walks out only when the rail has all but come to rest; the docs of `lies_there`/`holds` put right), magpie_score.rs `finds_nothing` (they look down at the empty pocket as well).
- `ptry every porter|magpie` (private): both houses, all three of a kind, ten people each, all five options: nothing wrong (15:12).
- Seen in the running game: the house by itself (mill/porter/live/w1, y1, y2, x1); a blind walk through a METRO town (mill/porter/walk/blind.log): Marigold through all five of the row, awake, "all" 11 s, "eye" 13 s.
- Waiting: `t.sh crosses` (x.out), the walk with pictures through a KURO town (mill/porter/walk/kuro.png/.log). Then hand in, delete copy/porter/target, report.

**16:40** What I found when I measured the motion instead of looking at stills (`ptry seams|flips|speeds|elbow`, private): 
- both jumped out of an idle act at the start of a job, up to 4 m in one picture (mended: `plate::plays`, in the tree since a97980e; my fuller version of it is mill/porter/plays.rs);
- the joints of the bird's neck and of the porter's spine turned about themselves (mended in rig.rs `fn string` for arms that stand in `Rig::shortest`: they lie by the left and right of the place the neck grows out of, all along; both of mine say `k.shortest.push(n)` for that arm);
- the porter's elbows turned over within one picture (1 to 2 m) whenever a hand passed right under (or over) its own shoulder: mended by `Porter::round_itself` (a hand goes round that on a bow), `greets` (the cap is taken by the brim half way to the front, and the hand rides on the cap), the spine goes up in a bow to the back.
- Next: build (base crate changed: MB=1300 ./b.sh), `flips`, `speeds`, `every`, `t.sh crosses rattle_plate tests`, new strips of all options, hand in porter*.rs, magpie*.rs, rig.rs; then `lb porter`, a window `mode=works try=porter:hold`; delete copy/porter/target; report.

**17:32** Handed in at 17:22, waiting at the gate behind heads (the lead's upload has the machine): porter.rs, porter_score.rs, porter_idle.rs (new), magpie.rs, magpie_score.rs, rig.rs (`fn string`: `own`/`lies`), one line in station/mod.rs. What it does:
- `porter_idle::plays`: at rest and busy with its own affairs are worked out both, and mixed (both machines; the row's own `rattle_plate::plays` lays an act over as a difference, which is at rest twice for parts that are `mine`);
- `Porter::round_itself`/`swing`: a hand goes round what is right under its own shoulder, and those on the rail over whoever stands there; `ring_at`, `hung_in` say where a shoulder is while the rail goes on and he leans;
- `minds`: the cap turns to one thing after the other, from behind him to before him by the side;
- the spine is a bow to the back; `greets`: the cap is lifted by its brim, the hand rides on it; `looks_out`: the hand before the brim.
Measured (`ptry speeds|flips|seams|crosses|every|writes`, as the running game works it out): elbows 2.1 m a picture before, 0.5 now; joints of necks turning about themselves 560 and 44 before, 0 (porter) and some 130 small ones in quick swings (magpie) now; beginnings of jobs 4 m before, not quicker than the picture before now; nothing of the rail passes before anybody but the glove that opens a fist; a job is written in about 1 ms.
- Next: TAKEN, then `lb porter`, then a window: mode=works house=metro|kuro at=porter try=porter:hold (and all the others), pictures; then delete copy/porter/target; report.

**19:32** Through. Everything is in the tree (e83ca44) and in the upload of 18:45 (3a447a6, fb0b980).
- rig.rs compared before and after: all 55 makes the same to the bit (mill/porter/sums_old.txt, sums_new.txt).
- Seen in the running game with somebody on the plate (library 3a447a6, METRO, by day, `mode=works try=porter:hold,magpie:magnet alone=1`): mill/porter/lg/p02..p04.png (porter, "hold"), m01, m02.png (magpie, "magnet"), sheet.png. The window ended by its time limit (1500 s) after 9.5 s of the job; the machine was very busy.
- The build folder copy/porter/target is deleted. The trial crate stands (mill/porter/try, `ptry1` is its last program): `ptry1 speeds|seams|flips|crosses|writes|every|sums|elbow|own` measure motion; to build it again: MB=1300 ./b.sh.
