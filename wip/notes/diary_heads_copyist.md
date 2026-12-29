# What heads_copyist said and did, in order (200 steps), until everything was paused on 28 December at 13:59

**10:52** I'll start by reading the binding rules and the design.
- 10:52 Bash: List the notes and scratchpad
- 10:52 Read: /tmp/claude-0/s/988394540130/scratchpad/notes/41_working_rules.md
- 10:52 Read: /tmp/claude-0/s/988394540130/scratchpad/notes/35_head_machines.md
- 10:52 Bash: Read interface, left-behind and station-building notes
- 10:52 Bash: Read the frame note and the user's words
- 10:52 Bash: Read note 29 on today's head machines
- 10:52 Bash: Look at the tree and the mill crate
- 10:52 Bash: See what the predecessor left in the copyist folder
- 10:52 Bash: Read the first part of note 29
- 10:52 Bash: Read the second part of note 29

**10:52** Now the crate itself, in full, since everything rests on it.
- 10:52 Bash: Read lib, station mod, dice, stuff
- 10:52 Bash: Read the first half of score.rs
- 10:52 Bash: Read the second half of score.rs
- 10:52 Bash: Read rig.rs
- 10:52 Bash: Read kit.rs
- 10:52 Bash: Read arm.rs and shapes.rs
- 10:52 Bash: Read body.rs and doll.rs
- 10:52 Bash: Read kit.rs from line 60
- 10:52 Bash: Read the rest of kit.rs
- 10:52 Bash: Read arm.rs from line 40
- 10:52 Bash: Read shapes.rs
- 10:53 Bash: Read phrases.rs, check.rs and fly.rs
- 10:53 Bash: Read draw.rs and the picture tool
- 10:53 Bash: Read undoer, cup, hanger and belt stations
- 10:53 Bash: Read cuber, track and line
- 10:53 Bash: Read phrases.rs in full
- 10:53 Bash: Read check.rs
- 10:53 Bash: Read draw.rs
- 10:53 Bash: Read examples/mill.rs

**10:53** Now the designer's quarry for the copyist, and the pictures.
- 10:53 Bash: Outline the designer's rough rigs
- 10:53 Bash: Find the copyist in the quarry
- 10:53 Bash: Compare the predecessor's copy with the tree
- 10:53 Bash: Read the throat and copyist from the quarry
- 10:53 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/try_heads_copy2.png
- 10:53 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/try_heads_copy3.png
- 10:53 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/u1.png
- 10:53 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/k1.png
- 10:53 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/heads_look.png
- 10:53 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/stuffs.png
- 10:53 Bash: Read fly.rs and the first half of paint.rs
- 10:53 Bash: Read the second half of paint.rs
- 10:53 Bash: Skim the first book of stations
- 10:55 Bash: Find who uses the mill crate
- 10:55 Bash: Read the bridge's drawing of rigs
- 10:55 Bash: Read the build services and the doll exporter
- 10:55 Bash: Read what the dolls contain and dump their paintings
- 10:55 Bash: Lay the face paintings side by side
- 10:56 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/faces.png
- 10:56 Bash: Read the face state and painter
- 10:56 Bash: Find the wash parameter and face painters
- 10:56 Bash: Find the shell's light-through parameter in the bridge
- 10:56 Bash: Read how a head is formed in the game
- 10:56 Bash: Build the picture tool in my working copy
- 10:56 Bash: Picture every doll's head from three sides
- 10:56 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/heads_all.png
- 11:01 Bash: Find the connected pieces of the doll heads
- 11:01 Bash: The same for the other classes
- 11:03 Bash: See what others have changed so far
- 11:03 Bash: Read how people and machines are lit in the game
- 11:03 Bash: Compare my copy with the tree as it is now
- 11:04 Bash: Find the places for my small additions

**11:04** I'll put the few additions I cannot do without into the shared files right away, so everybody has them early.
- 11:04 Bash: Add the few fields and calls the copyist needs to body.rs and score.rs
- 11:04 Bash: Finish the shared additions: mirrored eyes, lamp behind the skull, arms without hoses
- 11:06 Bash: See whether a shared throat exists yet
- 11:06 Bash: Read on in the colleague's throat
- 11:06 Bash: Read the rest of the colleague's throat
- 11:06 Bash: See which shared files the throat builder is changing
- 11:06 Bash: Bring my working copy up to date and take the shared throat
- 11:06 Bash: Look at the new stubs and the format of spoken lines
- 11:06 Bash: Find every mention of the copyist in the other notes
- 11:06 Bash: Read the flow note, the robin and the graft stub
- 11:07 Bash: See how the throat builder extends the picture tool

**11:07** The interfaces page has a new contract. I'll read it before I build anything on assumptions.
- 11:07 Bash: Read the new contract
- 11:07 Bash: See the deeds and voices as they are in the tree now

**11:08** Now I know the contract. Let me check what `phrases`/`score` constants exist (BEAT etc.) and then write the rig.
- 11:08 Bash: Sync again and look for the beat and the newest phrases

**11:08** Now the rig. I'm writing it in one piece, then I'll look at it from every side.
- 11:13 Write: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/src/station/copyist.rs
- 11:14 Bash: Fix slips, add a stub score, and compile
- 11:14 Bash: Sync, fix closures, compile, and see what changed in the how-to
- 11:15 Bash: See the colleague's face masks in doll.rs and the change in draw.rs
- 11:15 Bash: Read the newest changes in kit, check and the picture tool
- 11:15 Bash: Rework my sync into take-then-patch, and compile

**11:16** It compiles. First look at the rig.
- 11:16 Bash: Picture the idle rig in plain light and run the check
- 11:16 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/r1.png
- 11:16 Bash: Count triangles by part
- 11:17 Bash: Slim the rig, correct shapes, and look again in the light of the works
- 11:18 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/r2.png
- 11:18 Bash: Time the making of the rig in its two halves
- 11:19 Bash: Trim more corners, brighten the lamps, look from near and from the side
- 11:19 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/r3.png
- 11:19 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/r4.png
- 11:22 Write: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/patch/doll_more.rs
- 11:22 Bash: Add hair roots, component-wise locks, a viewer for pieces and faces, and compile
- 11:23 Bash: Picture the pieces and the faces
- 11:23 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/p1.png
- 11:23 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/f1.png

**11:24** The skulls and the lamp behind the face work very well. I'll fix the seams (cut by planes instead of by triangles), the eyes' places, the fembot's crown and streak, and the skin sample.
- 11:25 Bash: Cut shells by planes, sort by connected parts, mend eyes and skulls, and picture again
- 11:25 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/p2.png

**11:29** That fifth column (hair on a head without a face) is exactly the beat I was hoping for. Small repairs to the eyes' depth, then I hook the pieces into the picture tool.
- 11:30 Bash: Hook the pieces into the picture tool and rebuild

**11:32** Now the heart of it: the score. I write it beat by beat as the design's table has it.
- 11:32 Bash: Reshape the cup so that it holds plates and a pair of eyes
- 11:41 Write: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/src/station/copyist_score.rs
- 11:41 Bash: Compile the score
- 11:42 Bash: See how the list of makes looks now
- 11:42 Bash: Adapt my patch to the new list and compile
- 11:43 Bash: Fix the borrows, sync again and compile
- 11:44 Bash: Check the length of my file and the clash in score.rs

**11:45** While the tree settles, the words. They are what makes it terrible, so I write them properly, topic by topic.
- 11:46 Bash: Write the station's lines, sync and compile
- 11:47 Bash: See who uses the doubled name
- 11:47 Bash: Work round the clash in my own copy and compile

**11:49** It compiles. First film strip of `true`: thirty-six moments from the front.
- 11:50 Bash: Picture the true copy at thirty-six moments
- 11:50 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/s1.png

**11:53** It runs from end to end, and the big beats already read: the lamp behind the face, the skull, the shell, the hair. Now the faults. First the maker, which strays to the middle.
- 11:53 Bash: Trace the maker while it fetches eyes
- 11:53 Bash: Reorder the building, tighten the tempo, dim the beads, and compile
- 11:55 Bash: Close strip of the first two beats
- 11:55 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/a1.png
- 11:58 Bash: Close strips of the next beats
- 11:58 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/a2.png
- 11:58 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/a3.png
- 12:02 Bash: Run the check on the copyist
- 12:05 Bash: Rig and score: lining, strings, drawing in the glass, longer arms, clean beginnings
- 12:06 Bash: Drawing in the glass, breathing that stops, strings, eyes on the tray; compile
- 12:10 Bash: Make my working copy lean so it compiles faster
- 12:11 Bash: Keep what the throat needs, compile, and look again
- 12:11 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/b1.png

**12:19** The glass drawing her while she is traced is exactly right, and the lining gives the ribs something to stand against. Now larger pictures of the key moments, from where somebody would stand.
- 12:19 Bash: Large pictures of the skull rising and getting its eyes
- 12:20 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/c1.png
- 12:20 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/c2.png
- 12:24 Bash: Large pictures of the later beats
- 12:24 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/c3.png
- 12:24 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/c4.png

**12:29** The story reads from end to end now. Next, the check again after the changes, and a look at what has moved in the tree and the notes meanwhile.
- 12:29 Bash: See the state of the tree, notes and machine
- 12:29 Bash: Run the check on the copyist again

**12:30** "Nothing wrong" with the real score, for all fifteen options. Now the notes, in case they have moved on.
- 12:30 Bash: List the notes and read the interfaces page again
- 12:30 Bash: Find every mention of the copyist in the notes
- 12:30 Bash: Read the page on sounds and the copyist's design once more
- 12:30 Bash: Rest of the copyist's design

**12:30** The sounds page is new and binds me: names must be words the sound builder has made. Let me see how `copy.` words are resolved and what my station's line says.
- 12:30 Bash: See how the copyist's sounds are named in the tree
- 12:31 Bash: Count the sounds my score uses

**12:31** Two colleagues are already building on my station: `droid/pieces.rs` (the game's kit) and `life/double.rs` (the simulation of the copy). I read what they expect of it, so that the names fit.
- 12:31 Bash: Read the head of the game's own kit of pieces
- 12:31 Bash: Read the head of the simulation of the copy
- 12:31 Bash: Find where the simulation leans on the station
- 12:31 Bash: Read what goes wrong and the order in the simulation
- 12:31 Bash: Read how it answers the cues and the words

**12:31** The numbers of what goes wrong need an eighth (`Torn` = 7), and piece 9 of the game's kit is the cap the hair is sewn to. I look at how my score treats both.
- 12:31 Bash: Outline of my score file
- 12:31 Bash: Read the beginning of my score
- 12:31 Bash: Read how the work begins and how the frame falls back
- 12:31 Bash: Read the hair beat
- 12:31 Bash: Read how the game's kit sorts pieces
- 12:31 Bash: See what the simulation does with each piece that is fitted
- 12:31 Bash: Where the hair goes in, and which words the score asks for
- 12:31 Bash: Read how sound names are resolved
- 12:31 Bash: Read what the station is heard to do by itself
- 12:31 Bash: Read what stations are heard to do, and how stillness is played
- 12:31 Bash: See what the plan of the works asks of my sockets
- 12:32 Bash: Look at how the small sounds are made
- 12:32 Bash: Look at how the going sounds are made and stillness is played

**12:32** Names of sounds, the eighth thing that goes wrong, the two sockets, and the stillness that the player knows how to play.
- 12:32 Bash: Contexts of the unclear sounds, and the moment itself
- 12:32 Bash: How sockets are made and what the contract says of them
- 12:32 Bash: Put in the sounds' names, the eighth fault, the sockets, the stillness
- 12:33 Bash: Quiet at the moment; sync with the tree; compile
- 12:38 Bash: Run the four tests of my station
- 12:38 Bash: Check, and a strip of the second option's end
- 12:45 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/g1.png
- 12:45 Bash: Keep what the tests need and run them
- 12:51 Bash: Read my tests
- 12:51 Bash: Print how long each beat takes for many throws

**12:57** Two finds: at six seconds something says `Serve(0)`, which the simulation takes for "it is over"; and the slowest throws are longer than three minutes.
- 12:57 Bash: Find the early Serve and read the first beat
- 12:58 Bash: Read the list of deeds and who runs the copy
- 12:58 Bash: Read the order of the beats and what comes after
- 12:58 Bash: Read the station's own words
- 12:58 Bash: Read the two other ways of beginning
- 12:58 Bash: No early Serve, a little quicker, marks for each step

**12:58** Now the marks inside the beats themselves (so `other` and `voice` have them as well), then a look at both ends of the works.
- 12:58 Bash: Marks inside the beats; compile; lengths
- 13:03 Bash: Run all of the crate's tests in my own copy
- 13:12 Bash: Check once more, and see how the shared compiler is asked

**13:14** Nothing wrong. Before the first hand-in, a quick look at the options I have not yet seen: moved, other, voice, turn.
- 13:14 Bash: Strips of moved and of the other head
- 13:14 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/m1.png
- 13:14 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/o1.png

**13:24** Both tell their story. Time for a first hand-in, so that the others who lean on it have it; I go on improving afterwards.
- 13:24 Bash: Make a whole copy of the crate with my station in it, to compile before anything goes into the tree
- 13:24 Bash: Check that the whole crate compiles with my station in it

**13:30** It compiles whole. Into the tree with it (my two files, and my few lines in four files of others).
- 13:30 Bash: Put the first version of the copyist into the tree
- 13:30 Bash: See that the whole tree still compiles, through the shared compiler

**13:40** The shared compiler has a queue. I ask for it in the background and go on with the pictures meanwhile.
- 13:40 Bash: Wait for the shared compiler to say whether the tree compiles
- 13:40 Bash: Strips of the voice, the turn, and the way out in moved, from the side
- 13:46 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/v1.png
- 13:47 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/u1.png
- 13:47 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/m2.png
- 13:47 Bash: Read how lamps are made, drawn and dimmed
- 13:47 Bash: Read the picture tool's options and its light
- 13:47 Bash: See how the shared build is doing

**13:47** Machines are busy (4 cores, load 50), so I gather many pictures in one go and look at them together.
- 13:47 Bash: Render the way out from the side and all shared options
- 13:47 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/m3.png

**13:55** The way out in `moved` is as I had hoped: she looks round, goes dark, and is tipped into the mouth, while the other smiles at the customer. Now the seven that all machines have.
- 13:55 Read: /tmp/claude-0/s/988394540130/scratchpad/mill/copyist/look/shared.png
- 13:56 Bash: Read the beat in which the skull comes up
- 13:56 Bash: Read the word and the nine sentences
- 13:56 Bash: Read the pane and the habit
- 13:57 Bash: Read the trace beat and how the loose eyes look
- 13:57 Bash: See whether the shared build has come through
- 13:57 Bash: See whose error stopped the shared build

**13:57** It compiles in the tree with my station in it (what stopped that build was somebody else's line in `bargain.rs`). Now the batch.
- 13:57 Bash: Look up the axes there are, the struggle, and the green pen
- 13:58 Bash: Write the batch: voices in the glass, pilot flame, eyes that look, her struggle; compile
