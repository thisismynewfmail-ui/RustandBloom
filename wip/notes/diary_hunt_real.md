# What hunt_real said and did, in order (159 steps), until everything was paused on 29 December at 08:38

**07:53** I'll start by getting my bearings on the machine, the ledger, and the code on the path the user describes.
- 07:53 Bash: Look at the repository state and machine resources
- 07:53 Bash: List the scratchpad and the memory ledger tool
- 07:53 Bash: List the remaining scratchpad folders, leak tools, and shared news
- 07:53 Bash: List the Godot scripts and bridge sources
- 07:53 Bash: Read project settings and the screen base script
- 07:53 Bash: Read the meet page script
- 07:53 Bash: Read the showroom and mirror scripts
- 07:53 Bash: Read the android page and card scripts
- 07:53 Bash: Read the guard tools left by the lead
- 07:53 Bash: Check for display server, Vulkan, sound server, and debug tools

**07:53** Now I'll see whether the validation layers and a real sound server can be had here.
- 07:53 Bash: Check package candidates for validation layers and sound servers
- 07:53 Bash: Look at the helper scripts others use for windowed runs
- 07:53 Bash: Install Vulkan validation layers and a PulseAudio server
- 07:54 Bash: Read the rest of the screen base script
- 07:54 Bash: Read the first part of the game script
- 07:54 Bash: Retry the package installation once the lock is free

**07:55** Both are in. Now my own play folder with the library as handed out, and the worlds.
- 07:55 Bash: Inspect the handed-out project and its library
- 07:55 Bash: Read the middle part of the game script
- 07:55 Bash: Make my own copy of the project and the two worlds
- 07:55 Bash: Read the drill head script
- 07:55 Bash: Read the attended machine drill
- 07:55 Bash: Read the androids drill
- 07:55 Bash: Read the palms drill and list the helpers
- 07:55 Bash: Start a private PulseAudio server with a null sink

**07:55** The sound server runs. Now a check that the engine accepts Vulkan with the validation layer, using a tiny project first to learn the background noise.
- 07:55 Bash: Run a tiny Godot project with Vulkan validation and PulseAudio
- 07:56 Bash: Filter the validation output of the tiny run

**07:56** The whole chain works (Vulkan, validation layer, real sound). Now a launcher for the game itself, going through the ledger.
- 07:56 Bash: Write my launcher and check the memory ledger
- 07:56 Bash: Read palms.rs in the bridge
- 07:56 Bash: Read the first part of cast.rs
- 07:56 Bash: Read the first part of droids.rs
- 07:56 Bash: Read the first half of rig.rs and what changed since the handed-out library
- 07:56 Bash: Read the second half of rig.rs

**07:56** Having the engine's own source at this version would let me follow anything I find to its cause. I'll see if it can be downloaded.
- 07:56 Bash: Look for engine source locally, else download the public release tarball
- 07:57 Bash: Check the ledger and what is running
- 07:57 Bash: Unpack only the engine folders I need and drop the tarball

**07:57** Now I'll queue a first windowed run with an existing drill to see how it behaves under validation, while I write my own.
- 07:57 Bash: Queue the first windowed run with validation and real sound
- 07:57 Bash: Read the meet page in detail
- 07:57 Bash: Read the rest of the meet page
- 07:57 Bash: Read the android page, droid.gd
- 07:57 Bash: Check whether my first run has started
- 07:57 Bash: Read how the attended drill handles each machine
- 07:57 Bash: List the bridge functions for androids and head machines
- 07:57 Bash: Read the drill helpers for pressing and pointing
- 07:57 Bash: Check on the first windowed run
- 07:57 Bash: Read the droid functions of the bridge
- 07:57 Bash: Read the head machine bridge
- 07:58 Bash: Read mill.rs, the machine drawing floor
- 07:58 Bash: Read conversions and every place where nodes or server objects are freed
- 07:58 Bash: Check the ledger queue

**07:58** While the queue is waiting for memory I'll read the engine's own code for the paths that only exist with a real renderer: skeletons, mesh instances, instance uniforms, viewport teardown.
- 07:58 Bash: List skeleton handling in the engine's mesh storage
- 07:58 Bash: Find instance uniforms and skeleton attachments in the scene cull
- 07:58 Bash: Read the engine's mesh instance code
- 07:58 Bash: Read dependency handling and instance uniforms in the engine
- 07:58 Bash: Check where the engine tests for non-finite numbers, and what headless skips
- 07:58 Bash: Check the queue again
- 07:58 Bash: Read the frame loop and the transform checks in the engine
- 07:58 Bash: Look at the blow that used to divide by zero for heads
- 07:59 Bash: Read how the engine frees a viewport
- 07:59 Bash: Read viewport texture teardown and check the queue
- 07:59 Bash: Read the simulation thread and library entry points
- 07:59 Bash: Read the player script
- 07:59 Bash: Check the queue and read what the meet page keys do
- 07:59 Bash: Read the rest of the player script on hands and doing
- 07:59 Bash: Find the exact labels for picking up a head
- 07:59 Bash: Check the queue and view older history
- 07:59 Bash: Read the lift keys of the android page
- 08:00 Bash: Read the lift in the core

**08:00** While waiting for room, I'll write my drill: the exact things the user does, with real mouse and key events, random moments, and a line of memory and object counts after each round.
- 08:00 Write: /tmp/claude-0/s/988394540130/scratchpad/play_hunt_real/godot/scripts/drill_real.gd
- 08:00 Bash: Hook my drill into my copy of the self-test and check the queue
- 08:01 Bash: Test how the real renderer copes with non-finite cameras
- 08:08 Bash: See what is running and how far the experiments are
- 08:08 Bash: Find out who else wrote into my folder
- 08:08 Bash: Look at log times and the state of the first run

**08:08** Interesting: the `cam_inf` case has been spinning for a while and its memory looks large. I'll check whether it hangs and grows.
- 08:08 Bash: Watch the infinite-camera case and my first run

**08:08** Non-finite cameras all survive in the engine. The game itself is now running under validation; watching it.
- 08:08 Bash: Watch the first run's output for validation lines and errors
- 08:09 Bash: Read the sound script
- 08:09 Bash: Read the art and sound bridge
- 08:10 Bash: Read how the engine mixes WAV streams
- 08:10 Bash: Look at the first run again
- 08:10 Bash: Locate the WAV stream code in this engine version
- 08:10 Bash: List the functions of the WAV stream code
- 08:10 Bash: Read start, seek, decode and mix of the WAV playback

**08:10** The sound code checks out for one-shot sounds. Back to the run.
- 08:10 Bash: Watch the first run and confirm it plays real sound

**08:10** First windowed run is clean: no validation line, no crash. Now my own drill, starting with the showroom.
- 08:11 Bash: Queue the showroom rounds under validation and real sound
- 08:11 Bash: Read engine paths for freeing skeletons and changing instance bases
- 08:12 Bash: Read how our threads are made and how large their stacks are
- 08:12 Bash: Measure how much of each thread's stack a running game has touched
- 08:12 Bash: Check the queue and the engine's stack size on Windows
- 08:14 Bash: Write and try the engine-only page stress test
- 08:15 Bash: Start a longer engine-only stress in the background and check the queue
- 08:15 Bash: Read how dolls are made, kept and let go in cast.rs
- 08:15 Bash: Watch the stress run and the queue
- 08:15 Bash: Read how parts and icons get drawn in slots
- 08:17 Bash: Read how the canvas renderer deals with textures that are gone
- 08:17 Bash: Read texture freeing, proxies and updates in the engine

**08:17** I notice something worth following in the engine: a proxy texture keeps a raw `render_target` pointer. I'll read exactly what happens when the viewport goes and the proxy is still drawn.
- 08:17 Bash: Read render target teardown and the was_used writes
- 08:17 Bash: Find every place where the game holds a viewport's texture
- 08:17 Bash: Look for loops in the game's shaders
- 08:17 Bash: Read the shader every body is drawn with
- 08:18 Bash: Read the two loops whose length depends on numbers
- 08:18 Bash: Read the body and light shader includes, and check the queue

**08:18** While waiting for memory, I'll check whether crashes of this kind are already known for this engine version (a generic search, nothing about the game).
- 08:18 ToolSearch: {"query": "select:WebSearch,WebFetch"}

**08:18** Checking for known faults of this engine version.
- 08:18 WebSearch: {"query": "Godot 4.8 stable crash SubViewport freed Vulkan Windows regression github issue", "mode": "standard"}
- 08:18 WebSearch: {"query": "Godot 4.8.1 maintenance release changelog rendering crash fix skeleton viewport texture", "mode": "standard"}
- 08:18 Bash: Check the queue

**08:18** My showroom run has been let in. It has printed a script error of my drill; I'll look.
- 08:18 Bash: Read the script error of my drill

**08:18** The helper object was let go of too early (my drill's fault). I'll fix it and restart in the same place in the line.
- 08:18 Bash: Fix my drill hook and find my own process
- 08:18 Bash: Restart my showroom run with the mended drill
- 08:18 Bash: See what the engine does when a card is lost or reads out of bounds
- 08:19 Bash: Read how per-instance shader values are allocated and what happens when there are too many
- 08:19 Bash: See how the shader uses the per-instance offset
- 08:19 Bash: Look at the showroom run
- 08:19 Bash: Follow the showroom run
- 08:20 Bash: Count which kinds of things use per-instance shader values
- 08:20 Bash: Look at the script error of the stress test and follow the showroom
- 08:21 Bash: Add a count of per-instance shader users to my drill
- 08:21 Bash: Look at the picture settings and how the game adapts them
- 08:21 Bash: See which threads are busy and how deep their stacks have been

**08:21** Stacks are not the cause: none of our threads has ever used more than about 50 KB of 2 MB. Following the showroom further.
- 08:22 Bash: Follow the showroom run
- 08:22 Bash: Read which device features the engine asks for, and how instance data is filled
- 08:23 Bash: Restart the showroom rounds with cheap picture settings
- 08:25 Bash: Follow the cheaper showroom run
- 08:25 Bash: Look at what is new in this engine version's renderer
- 08:26 Bash: Check that my showroom run is still alive
- 08:26 Bash: Read layer mask changes and pairing in the scene cull
- 08:26 Bash: Read how instances are updated and paired again
- 08:27 Bash: Read the build profiles of the library
- 08:27 Bash: See when godot-rust ends the whole program
- 08:27 Bash: Follow the showroom rounds
- 08:27 Bash: Follow the showroom rounds and read how the final libraries are built
- 08:27 Bash: List the functions of the clustered renderer
- 08:29 Bash: Read how the clustered renderer keeps and frees per-surface data and pipelines
- 08:29 Bash: Find every other place that makes or drives sound
- 08:29 Bash: Follow the showroom rounds
- 08:30 Bash: Check which driver, threads and accessibility the engine uses on Windows by default
- 08:30 Bash: Read what the HUD shows about whoever one points at, and list unusual node types
- 08:30 Bash: Read how real lamps are made in the game
- 08:30 Bash: Read the shadow atlas code of the engine
- 08:30 Bash: Follow the showroom rounds and the shared news
- 08:31 Bash: Chain the heads run behind the showroom run in the same slot
- 08:31 Bash: Read how whoever is held gets shown and what follows
- 08:32 Bash: Start the wider engine-only stress under the guard
- 08:32 Bash: Read the threaded culling of the engine

**08:33** The lead has stopped my showroom run at round 21 and left a note in its log. I'll read all of it.
- 08:33 Bash: Read the lead's note and see what is running

**08:33** My chained heads run took the room the lead's larger run is waiting for. I'll look at what that one does before deciding which goes first.
- 08:33 Bash: See what the lead's larger run is going to do

**08:33** The lead's larger run (the player's own viewing distance) is meant to go now, and mine is what holds it up. I'll stop my own heads run and queue it again behind.
- 08:33 Bash: Stop my heads run so that the larger one can begin
- 08:34 Bash: Set up pattern-filled memory and try it on the engine-only pages
- 08:34 Bash: Follow the larger run and my small one
- 08:34 Bash: See how large the painted pictures of androids are
- 08:35 Bash: Look up the picture sizes and follow the runs
- 08:35 Bash: List the functions of the rendering device
- 08:36 Bash: Follow the larger run and read how the machines' sheet goes to the card
- 08:36 Bash: Read how the engine updates textures through its staging buffers

**08:37** The staging path is sound. I'll look at our own lock between picture and simulation, since a hang would also look like a crash to somebody playing.
- 08:37 Bash: Read the lock between the picture and the simulation
- 08:37 Bash: Follow the larger run
- 08:37 Bash: Read what the game takes away when pictures come slowly
- 08:37 Bash: Let my drill run with the game's own slowing-down measures on
- 08:37 Bash: Queue the heads run with pattern-filled memory and slowing-down measures
- 08:38 Bash: Read how the engine goes through its viewports in a frame
