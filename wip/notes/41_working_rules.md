# 41 · How we work: one tree, one compiler, many hands

**Tree**: /home/user/RustandBloom (branch claude/keen-planck-53i3h2). `S` = /tmp/claude-0/s/988394540130/scratchpad. Everybody edits the one tree; a helper commits every eight minutes. You never commit, push, stash, reset, checkout, switch branches or run `cargo fmt`.
You own the files your brief names. In anybody else's file you may add the lines your work cannot do without (a match arm, a field with a default, a call), after reading that place again, and you say so in your report. Never undo what you did not write. If something does not compile that is not yours, wait two minutes and try again.

**What the user said on 28 December, 10:55** (binding): leftovers of other sessions about this area are not looked for and not taken into account; where one runs into them they are wholly replaced by ours, and in conflicts ours wins. So: do not look for it; if you run into something about the scrap works, the recycling centre or the reclamation yard that does not come from these notes, it is replaced by ours, wholly, unfinished code as well.

**Compiler**: 4 cores, 15 GB. ONE compiler of bloom_core at a time: only through these, never `cargo` by hand on bloom_core or bloom_godot:
* `$S/bin/tb --check` builds the core's tests (1.5 to 5 min; whoever asks meanwhile gets the same build). `$S/bin/tb life::mill anim::held` builds and runs every test whose name contains one of the words, once per build, results shared. `THREADS=2 LIMIT=900`. `$S/bin/res` says what has failed lately.
* `$S/bin/lb <yourname>` builds the game's library (quick profile) and lays out a copy of the project in `$S/play_<yourname>` with the newest scripts. Then pictures: `cd $S/play_<yourname> && SHOT_TIMEOUT=80 tools/shot.sh /abs/out.png 1400x800 [scene] -- words` (real renderer, Vulkan on the processor: 15 to 60 s a picture; no more than one at a time each; put `timeout` round everything). A script or shader alone needs no build: copy the file into your play folder.
* `bloom_mill` alone compiles in two seconds: work in a copy of your own, `mkdir -p $S/mill/<yourname> && cp -r rust/crates/bloom_mill/. $S/mill/<yourname>/` with literal `version = "0.1.0"`, `edition = "2021"`, `glam = { version = "0.30", features = ["serde"] }`, `serde = { version = "1", features = ["derive", "rc"] }`, `rustc-hash = "2"`, an empty `[workspace]` and `[profile.quick]` as in rust/Cargo.toml; build there with its own target folder; hand in by copying YOUR files back into the tree.
* `sleep` in the foreground is not for waiting on builds of your own: run them in the background and go on reading or writing.
Disk: about 25 GB free. Delete what you made in /tmp and your old pictures. Write pictures into `$S/mill/<yourname>/`.

**Rules of the house** (docs/EXTENDING.md, docs/WRITING_DOCS.md): the simulation decides, the screen shows; what is saved by number grows at the end (then `ledger`); new saved fields have `#[serde(default)]`; nobody is told what they could not know; on the stage and off it are the same life; no scripts: change what somebody senses, feels, wants or knows and give them one more thing they could do about it, with a weight;
the main thread never waits (`try_lock`). Whoever was born must not change by a hair unless an android is involved: dice of your own (`Rng::new(hash(..))`, `other_dice`), never `self.rng`.
Comments and names are plain British prose, short, no jargon, no names of tools or models anywhere; tests are named as sentences and say what is so (`fn whoever_is_pressed_is_still_somebody`). Every new `.rs` of bloom_core and bloom_godot has to be named in backticks on a page in docs/ (the lead writes the pages at the end: put a line about each new file into your report). New `#[func]`s change the EDITION mark: the lead does that at the end.
Never: sexual content, nudity, anyone under 18 in the works. The user's human models are not touched.

**Look at everything you make.** Pictures with the Read tool, more than one, from where a player would stand. If it is not frightening, or not true, it is not finished. Do it again.

**Report** (your answer): what is done and how it was checked (test names seen green, pictures seen), what is not done or not seen, every change in files that are not yours, new names others need (signatures), new files with one sentence each, traps.

**The processor** (11:20: twenty of us on four cores). Be sparing: pictures at 360x320 and n=4 while you are trying things, large ones only to judge; `light=plain` is quicker; `mill check` once a station is whole, not after every line; no loops that make dozens of pictures; `CARGO_BUILD_JOBS=2`; put `nice -n 5` before anything that takes longer than ten seconds. Read and think while something runs.
