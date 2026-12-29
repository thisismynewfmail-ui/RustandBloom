# What world_stage said and did, in order (289 steps), until everything was paused on 28 December at 13:59

**12:39** I'll start by reading the binding notes in full.
- 12:39 Bash: List the notes folder and scratchpad
- 12:39 Read: /tmp/claude-0/s/988394540130/scratchpad/notes/30_frame.md
- 12:39 Read: /tmp/claude-0/s/988394540130/scratchpad/notes/36_contract.md
- 12:39 Read: /tmp/claude-0/s/988394540130/scratchpad/notes/41_working_rules.md
- 12:39 Bash: Read interfaces and station building notes
- 12:39 Bash: Read flow, sounds and leftover notes
- 12:39 Bash: Read props and machines note
- 12:39 Bash: Read props note first part
- 12:39 Bash: Read props note rest
- 12:39 Bash: Read android bodies note first part
- 12:39 Bash: Read android bodies note rest
- 12:39 Bash: Read light effects sound note
- 12:39 Bash: Read rest of note 27 and outline of 28, 29
- 12:39 Bash: Read note 28 tests and tools
- 12:39 Bash: Read note 29 section 10 and outline of 35
- 12:39 Bash: Read the light note in full, part 1
- 12:39 Bash: Read the light note in full, part 2
- 12:39 Bash: Read tests/tools note, relevant sections
- 12:39 Bash: Read tests/tools note, rest

**12:40** Now the code. Let me see what's in the tree at the moment.
- 12:40 Bash: Look at the tree state and mill crate
- 12:40 Bash: Look at the bridge crate
- 12:40 Bash: Look at the core's mill files
- 12:40 Bash: Read mill.rs in the bridge
- 12:40 Bash: Read milled.rs
- 12:40 Bash: Read mill_show.rs and mill_ear.rs
- 12:40 Bash: Read heads.rs
- 12:40 Bash: Read heads.rs middle
- 12:40 Bash: Read heads.rs rest
- 12:40 Bash: Read mill_air.rs part 1
- 12:40 Bash: Read mill_air.rs part 2
- 12:40 Bash: Read station/mod.rs
- 12:40 Bash: Read score.rs part 1
- 12:40 Bash: Read score.rs part 2
- 12:40 Bash: Read score.rs part 3
- 12:40 Bash: Read look.rs and mill/mod.rs
- 12:40 Bash: Read course.rs and numbers.rs
- 12:40 Bash: Read rails.rs and mill.rs of the house
- 12:40 Bash: Look at courses and the running part of the simulation
- 12:40 Bash: Find where the house is used
- 12:40 Bash: Read plan.rs
- 12:40 Bash: Read rig.rs part 1
- 12:40 Bash: Read rig.rs part 2
- 12:41 Bash: Read body.rs
- 12:41 Bash: Read check.rs, track.rs, heard.rs
- 12:41 Bash: Read dock, hanger, plain, undoer
- 12:41 Bash: Look at throat.rs public functions
- 12:41 Bash: Read rest of check.rs
- 12:41 Bash: Read track.rs and heard.rs
- 12:41 Bash: Read rest of dock, hanger, plain
- 12:41 Bash: Read undoer.rs
- 12:41 Bash: Read cast.rs part 1
- 12:41 Bash: Read cast.rs part 2
- 12:41 Bash: Read cast.rs part 3
- 12:41 Bash: Read world.rs part 1
- 12:41 Bash: Read world.rs part 2
- 12:41 Bash: Read world.rs part 3
- 12:41 Bash: Read sim.rs, laps.rs, mill_hall.rs, kept.rs
- 12:41 Bash: Read mill crate works.rs part 1
- 12:41 Bash: List functions in works.rs and flow.rs of the mill crate
- 12:41 Bash: Look at the build helpers
- 12:41 Bash: Look at Godot scripts and studio_mill.gd
- 12:41 Bash: See what is running and current load
- 12:41 Bash: See load, memory and recent files
- 12:41 Bash: Read offers in the mill works
- 12:41 Bash: Read rest of works.rs logic and flow types
- 12:41 Bash: See newest changes by others in the bridge
- 12:41 Bash: See newest changes in mill_show and rig
- 12:42 Bash: Find uses of Berth::Line and mills in the core
- 12:42 Bash: See what other builders have in scratch
- 12:42 Bash: Look at Berth and Puppet
- 12:42 Bash: Look at the flow and building builders' scratch copies
- 12:42 Bash: Read how a berth on the line is placed and who is on stage
- 12:43 Bash: Read toy.rs
- 12:43 Bash: Read flow.rs engine
- 12:43 Bash: See what the flow builder has drafted for the core
- 12:43 ToolSearch: {"query": "select:SendMessage"}
- 12:43 ListAgents: {}

**12:43** The flow builder already drafts `run.rs`. I'll look at how it will hand out its `Look`, so that my side fits.
- 12:43 Bash: Read the flow builder's draft of run.rs
- 12:43 Bash: Read the rest of the draft

**12:44** The simulation side is coming along well. Now I'll check the newest `milled.rs` and `Id`/`Lump` types, then put the skeleton into the tree so that the 'ways' builder can start.
- 12:44 Bash: See the newest changes to held and pressed bodies
- 12:44 Bash: Look at who uses the cast by place, and how droid rigs are built
- 12:45 Bash: Read rig.rs of the bridge
- 12:45 Bash: Read parts.rs
- 12:45 Bash: Read newest milled.rs parts

**12:45** Now I have what I need. First the skeleton for the 'ways' builder: `works.rs` with the shared types and calls, an empty `works_ways.rs`, and the hook-up in `world.rs`.
- 12:45 Bash: How a Make is worked out for a droid
- 12:45 Bash: PersonLook, loose parts and Lump
- 12:46 Bash: Look at pressed seeds, bales and jolts
- 12:46 Bash: You, mill_heard, and the script that plays the sounds

**12:46** Writing the skeleton now: shared types, the call order and an empty `works_ways.rs`.
- 12:46 Write: /home/user/RustandBloom/rust/crates/bloom_godot/src/works_ways.rs
- 12:46 Bash: Check visibility of the modules and helper functions

**12:47** Now `works.rs` itself. I'll write it as the real thing, not as a stub, and hook it in.
- 12:47 Bash: Helpers for bodies with nobody in them, and sight tests
- 12:47 Bash: Look at the core's held bodies
- 12:50 Write: /home/user/RustandBloom/rust/crates/bloom_godot/src/works.rs

**12:50** Now the pieces in the other files that this needs: `Cast` (dolls of nobody, `figure`, `has_piece`), `milled.rs`, `heads.rs` (two helpers, one flush), `sim.rs`, `world.rs`, `lib.rs`.
- 12:51 Bash: Patch works.rs, milled.rs and heads.rs
- 12:51 Bash: Hook the works into cast, sim, world and ask
- 12:51 Bash: Start building the library in the background

**12:51** While that builds, I'll prepare the stand-in: a test works with real androids that runs the real clockwork. First I need to know how a drawn house gets into a world by hand.
- 12:51 Bash: See how the layout builder draws the house by itself
- 12:51 Bash: Look at Exhibit, Overlay and Work
- 12:52 Bash: Read the hall studio script
- 12:52 Bash: Look at Plan, Placed, wilderness; check the build
- 12:52 Bash: How the builder makes a Work; build progress

**12:52** Somebody else's file was mid-change. I'll retry the build in a loop in the background and write the stand-in works meanwhile.
- 12:52 Bash: Set up my build loop and read droid helpers
- 12:53 Bash: Add a few doors to the toy works for looking at it
- 12:54 Bash: Write the test works, hook it into the simulation thread, and start the build

**12:55** While it builds: the clock should find out the pace by itself (hand-stepped pictures, pauses), and I need a studio script to look at the works.
- 12:55 Bash: Let the clock find its own pace, add the studio script, check the build
- 12:55 Bash: Check how the build is going
- 12:55 Bash: See how the furnace names its door, and how bodies can feel a jolt

**12:55** The machine is very busy (load 64), so while the queue moves I'll put everything that needs no screen into the mill crate, where it can really be tested: the clock, the handing over, what is held.
- 12:56 Bash: Move the logic that needs no screen into the mill crate, with tests

**12:56** Now use it in `works.rs`, and try the new module in a copy of the crate of my own (that compiles without waiting for the core).
- 12:57 Bash: Use the shared module in works.rs and compile the crate copy
- 12:57 Bash: Check on the others and the builds
- 12:57 Bash: Look at both build logs

**12:57** While the queue moves I'll proof-read `works.rs` as it stands; compile cycles are expensive here.
- 12:57 Bash: Proof-read works.rs, first half
- 12:57 Bash: Proof-read works.rs, second half
- 12:58 Bash: Fix the problems found by proof-reading
- 12:58 Bash: How a body is washed over with colour; who draws castings
- 12:59 Bash: Add likenesses in iron; check builds
- 12:59 Bash: How a blow moves a body
- 12:59 Bash: Wait a minute, then check the builds
- 13:00 Bash: Let whoever stands there feel the floor shake; see how hard machines jolt
- 13:01 Bash: See what the ways builder does, and the builds
- 13:01 Bash: Check the core's signatures that the stand-in uses
- 13:01 Bash: See who is compiling
- 13:02 Bash: Read how a hold is made of what a machine says
- 13:02 Bash: Check the builds
- 13:02 Bash: Have the test works write down when anybody jumps; check builds
- 13:03 Bash: Find sheets of finished stations to compare with
- 13:03 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/auntie/o1.png
- 13:03 Bash: Check the builds again

**13:03** The simulation builder has just handed in its side, `look.rs` included. Let me see how it hands out the `Look` now.
- 13:03 Bash: See the new producer of the Look in the core
- 13:03 Bash: See how the works is fitted into towns and watched

**13:03** The simulation hands out its `Look` by `Society::look_at` now. I'll hook that up, with the test works first when there is one, and take `Seen::Pair` in.
- 13:03 Bash: How two in one block are kept, and what is remembered of the works
- 13:04 Bash: Check the builds
- 13:04 Bash: Take the Look from the simulation; hide whoever is inside somebody else's block
- 13:04 Bash: Wait and check the builds
- 13:06 Bash: How the running game takes pictures
- 13:06 Bash: Check the builds and the queue

**13:06** The queue is long, so on with what can be written: the studio needs a "you" who stands there and looks, so that the machines take notice.
- 13:06 Bash: Let somebody stand in the test works; check the builds
- 13:06 Bash: Wait for the compilers
- 13:09 Bash: Nobody falls between two hands, and nobody is had by two
- 13:09 Bash: See what failed for others and how mine is going
- 13:09 Bash: Does the frozen copy that is being built have the same faults?
- 13:09 Bash: Read how pictures of the running game are taken
- 13:09 Bash: Wait for the library build
- 13:11 Bash: A trunk is held, unseen, before its head goes off without it

**13:11** The builds come first: what the compilers say by now.
- 13:11 Bash: Check the state of all builds
- 13:12 Bash: See how the library queue works and who is waiting

**13:12** While the builds run, I'll re-read my own file in full: I need every line of it in front of me.
- 13:12 Bash: Re-read works.rs, first part
- 13:12 Bash: Re-read works.rs, second part
- 13:12 Bash: Re-read works.rs, third part
- 13:12 Bash: Check the builds again
- 13:12 Bash: See how far the building is, and what is new in the tree
- 13:12 Bash: See what the ways builder has drafted
- 13:12 Bash: See others' latest changes in the bridge
- 13:12 Bash: Skim the ways builder's drafts
- 13:12 Bash: Check the builds, and what 'slim' is
- 13:13 Bash: See how far my own crate copy is, and which modules my tests need

**13:13** My full copy of the crate would block a core for another ten minutes. A slim copy (small stand-ins for the big stations) is enough for my tests, so I'm stopping my own compile and making one.
- 13:13 Bash: Confirm that this compile is mine, and read the slim script
- 13:13 Bash: Stop my own heavy compile, make a slim copy and test it in the background
- 13:13 Bash: Read how the shared check works
- 13:13 Bash: Check visibilities that the bridge leans on
- 13:13 Bash: Re-read the stand-in works
- 13:14 Bash: Find who draws blocks and loads that are nobody's; check builds
- 13:14 Bash: See how blocks made of nobody's parts are drawn
- 13:14 Bash: See whether the failing borrow is being mended, and what ways has in the tree
- 13:14 Bash: Re-read bodies and holds; check builds
- 13:14 Bash: Read how loose parts get their look, to give blocks one too
- 13:14 Bash: How blocks of nobody's parts are kept, and what the Look says of them
- 13:14 Bash: Check builds; see how stations hold blocks
- 13:15 ListAgents: {}
- 13:15 Bash: See what wares are, and what a loose thing is made of
- 13:15 Bash: How something that is being pressed, or has been, is placed by a score
- 13:15 Bash: Check builds; which stations hold blocks
- 13:15 Bash: How plates are told from cubes
- 13:15 Bash: Check the builds
- 13:16 Bash: See whether the borrow error has been mended
- 13:16 Bash: Re-read what a job says of limbs that are its bodies
- 13:16 Bash: How machines have limbs that come by themselves
- 13:16 Bash: How the mangle and the shredder play limbs that nobody is on
- 13:16 Bash: Read the job, and how the picture tool draws limbs by themselves
- 13:16 Bash: See how the picture tool draws things and limbs
- 13:16 Bash: Check builds

**13:17** Now the shared pool for things that are nobody's: one node per limb or block, whoever has it just now, so nothing is taken away and hung up again between station and belt.
- 13:17 Bash: Write the pool for loose limbs and blocks, with small additions to the parts file
- 13:17 Bash: Draw limbs and blocks from the shared pool in the stations
- 13:18 Bash: Finish the pool, leave a note for the ways builder, check builds
- 13:18 Bash: Re-read my studio script and what it calls

**13:18** While waiting, another known weak point: scores are still written on the main thread, which would be a hitch when one walks in. I'll give that a thread of its own.
- 13:19 Bash: Write scores on a thread of their own; check builds
- 13:19 Bash: Let the end of one job and the beginning of the next not mix
- 13:19 Bash: Wait for the slim tests
- 13:21 Bash: How the front end finds the place of whoever speaks
- 13:21 Bash: Check builds
- 13:21 Bash: Re-read where the cast says somebody's head, face and top are
- 13:21 Bash: Re-read how everybody is drawn, with my additions
- 13:21 Bash: Look at how skulls are measured; check builds
- 13:21 Bash: Words hang straight up over whoever is in a machine
- 13:21 Bash: How the core has victims and heads speak, and where
- 13:21 Bash: Find a finished picture tool to compare with; check builds
- 13:21 Bash: Usage of the picture tool
- 13:21 Bash: Check builds again

**13:22** My tests have compiled and run for the first time, and at least one fails.
- 13:22 Bash: Read the first test run of my own part
- 13:22 Bash: Re-read shown.rs
- 13:23 Bash: Steadier pace of the clock; run the tests again in the background
- 13:23 Bash: Re-read the sheet of the machines
- 13:23 Bash: Check builds
- 13:23 Bash: Check builds
- 13:24 Bash: Have the test works write down each job in the words of the picture tool
- 13:25 Bash: Find the dolls for the picture tool and list its stations
- 13:25 Bash: Check builds
- 13:27 Bash: Draw a reference sheet of the undoer without the engine
- 13:27 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/stage/ref_undoer.png
- 13:27 Bash: Check builds; see how the building goes
- 13:27 Bash: How long it takes to work out where every part of each machine is
- 13:28 Bash: See what there is for sharing work between threads; check builds
- 13:28 Bash: Tell me when my library build is through
- 13:28 Bash: Re-read the head of the air file meanwhile
- 13:28 Bash: See what the noise of the house asks for
- 13:28 Bash: What the noise of the house does with it
- 13:29 Bash: Where the noise of the house learns how much of the works runs
- 13:29 Bash: How the beat of the house and the beat of the machines go together
- 13:29 Bash: Tell the noise of the house how much of it runs, and its heart's clock
- 13:29 Bash: Check the library build
- 13:31 Bash: Re-read how a picture is put together
- 13:31 Bash: What a solve is made of
- 13:31 Bash: Check the library build
- 13:33 Bash: Proof-read my file as a compiler would, first part
- 13:33 Bash: Proof-read, second part
- 13:33 Bash: Check two signatures my code leans on, and the build

**13:33** The bridge has been compiled now, with two errors. Whose are they?
- 13:33 Bash: Read the two errors of the bridge
- 13:33 Bash: Mend my borrow error; see whether the other one has been mended
- 13:33 Bash: Mend the one character that stops everybody's build; see the queue
- 13:34 Bash: Has the next build taken my fix along?
- 13:34 Bash: Let one picture run visit several stations; look anew when the camera is moved
- 13:35 Bash: Tidy the studio script; see whether the next build has begun
- 13:35 Bash: What will change in the building's interface soon
- 13:35 Bash: See how far the building builder is
- 13:35 Bash: Measure what a picture of a station costs in release, in my own slim copy
- 13:35 Bash: Check the cost measurement and the queue
- 13:37 Bash: List where everything stands; read the house's numbers for camera places
- 13:37 Bash: Check the cost measurement and the queue
- 13:38 Bash: Is what I have written in this build?
- 13:38 Bash: Check the cost measurement
- 13:40 Bash: Do heads and works get in each other's way on the sheet or in the air?
- 13:40 Bash: Check the cost measurement
- 13:42 Bash: Read what stopped the library build
- 13:42 Bash: Have the others mended their errors by now?
- 13:43 Bash: Do all the functions exist that my studio script calls?
- 13:43 Bash: Look up the exact calls
- 13:43 Bash: Mend a format and have the engine check the script's grammar
- 13:43 Bash: No stray files left; check builds
- 13:43 Bash: What the field with the hoses is called
- 13:43 Bash: Measure again

**13:44** In release, a station costs about 50 µs per picture (undoer with 361 parts), so ten of them half a millisecond. No helper threads needed for that.
- 13:44 Bash: Check the queue and whether the others have mended their errors
- 13:44 Bash: Reference sheet of the cube press
- 13:45 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/stage/ref_cuber.png
- 13:45 Bash: Check the queue
- 13:45 Bash: Tell me when my library is there, or when it is my own fault that it is not
- 13:45 Bash: Read how the Line and the stations meet
- 13:45 Bash: How strongly the camera is shaken by a jolt
- 13:46 Bash: What else a jolt does; check the queue
- 13:46 Bash: Reference sheet of the pour
- 13:47 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/stage/ref_ladle.png
- 13:47 Bash: Check the queue
- 13:47 Bash: Which error is left, and is it in the frozen copy?
- 13:47 Bash: Is my use of the air still right after the latest changes?
- 13:47 Bash: Read what the others have changed in the shared files
- 13:47 Bash: Check the library build
- 13:49 Bash: A small helper for my own pictures
- 13:49 Bash: Look for a finished test binary with all the real stations in it
- 13:49 Bash: Check the library build
- 13:50 Bash: Run my sentences over all the real stations, in a finished full build
- 13:50 Bash: Let free fall be free fall in my test; which copies have all real stations?
- 13:50 Bash: Check the library build
- 13:52 Bash: Is the frozen copy of one piece?
- 13:52 Bash: Compare how the heads' machines do the same things
- 13:52 Bash: Re-read what the ear wants to be told
- 13:52 Bash: How a station goes from idling into a job
- 13:52 Bash: Check the library build
- 13:53 Bash: What happens to somebody who is held when they are dressed anew
- 13:53 Bash: Re-read how somebody in a machine is drawn
- 13:54 Bash: Order limbs and blocks before they are needed
- 13:54 Bash: Mend a double borrow before a compiler sees it
- 13:54 Bash: Check the library build
- 13:54 Bash: See whether the building has come into the tree

**13:56** The building is in the tree now, drawn into real towns, so I can soon take pictures in the real game too. How does one get into such a house there?
- 13:56 Bash: How to stand in front of, or inside, the real one
- 13:56 Bash: How time goes in the running game when pictures are taken
- 13:57 Bash: See how such a script hooks into the running game

**13:57** The building is now drawn into towns, so I can photograph inside the real game. I'll write a small tour script for it (same camera places as in my studio), hooked in like the existing `range=` one.
- 13:57 Bash: Let the works say what stands where in it, in a real town too
- 13:58 Bash: A tour through the works of a real town, with the same camera places as in the studio
- 13:58 Bash: Check the library build
- 13:59 Bash: Check the library build
