# Rust & Bloom

A first-person immersive sim for adults, set in a world that was planted. Nine peoples from
different times share one map, with six centuries of history behind them. Everybody in it
lives a whole life whether you are watching or not. Something is farming them.

**18+.** Horror, violence and gore.

![A town at dusk](docs/img/town.jpg)

## Play

Get the whole repository (about 400 MB on disk), then:

* **Windows:** double-click `godot_editor_files\run_windows.bat`
* **Linux:** `./godot_editor_files/run_linux.sh`

The first start unpacks the engine and imports the art, which takes a minute or two. Both
the engine and the compiled simulation are included; there is nothing to install. Linux needs
glibc 2.35 or newer (Ubuntu 22.04 or later). It wants a graphics card with Vulkan.

On the title page choose **New world**, pick a people and a place, and press **Begin**.

## Keys

Everything can be rebound, with two keys each, in Settings.

| | | | |
|---|---|---|---|
| W A S D, Space, Shift | walk, jump, run | Tab | bag, crafting, clothes |
| Ctrl | crouch; at a one-block gap, crawl | M | map, with each place's history |
| E | use, talk, pick up | J, K, O | people you know, your standing, your party |
| Left mouse | strike, dig; with a weapon in hand, fire or swing (hold to wind up) | N, P | prices and shares, handset |
| Right mouse | place, eat; with a weapon in hand, aim or ward off | F2 | look into the person you are facing |
| F | second thing to do with it | F5, F12 | see yourself, take a picture |
| R, T | load or clear a weapon (hold: look it over), or change block shape; turn it | **F4** | creative mode |
| 1 to 9, Q | belt, drop | **F6**, **F7** | the gardener's view (admin), under the skin (debug) |

**Talking.** E on somebody opens the talk window: the page of everything you have said to one
another (it is kept, and saved with the world), topics, a line to type on, and what you can do.
What is offered depends on them: nobody lets a stranger, or somebody who frightens them, hug them.
The bubbles over people's heads can be switched off in Settings, *Play*.

![The talk window](docs/img/talk.jpg)

**On the screen.** What you need is round the dial on the left: green is well, amber is getting
low, red is trouble. On the right is your body, part by part; what is wrong with it is spelled
out above. The face in the dial shows how you look and feel, not where you are standing.

![The bag, the map, the market and somebody's file](docs/img/interface.jpg)

**F4, creative mode.** Hunger, thirst, stamina, health and the rest stay full. **J** draws the
person you look at into a capsule in the jar on the right (Shift+J picks another capsule), and J
again sets them down where you point. They will want to know what happened.

![Creative mode, with four people in the jar](docs/img/creative.jpg)

**The NPC collar** is in slot 8. Right mouse on a grown person closes it round their neck; the
chain runs to your hand. Hold the left button to haul, tap it to jerk, Q lets go of the end or
picks it up, and right mouse on them again takes it off. What they do about it, then and
afterwards, is up to them. Other people have eyes.

![The collar and its chain](docs/img/chain.jpg)

**Weapons.** The one in slot 7 is a Shock Stick, for cattle. With a weapon in your hand both mouse buttons belong
to it: the left lets it off or swings it, and winds it up if you hold it; the right aims, or wards off a blow. R loads it,
or clears it when it has stuck; hold R to turn it over and look at it. What is in it, and what you have left, stands beside the belt.
A weapon on the ground lies there until you bend down for it. Look at one, there or in any bag or shop, and a card
says whose work it is, what it does and what you make of it, held against the one in your hand: green is better, red is worse.

**F6** stops time and looks down from above: drag people about, pose them, tie ropes and
chains, set ages and moods, dress them, raise buildings, lay blocks, change the hour and the
weather, and have any weapon made that anybody makes, for yourself, for the ground or for their hands.
Each person has three switches there, and there is one of each for everybody:

* **God Mode**: they are hurt like anybody and mend a point a second, never fall below one, and never faint.
* **Paused**: their meters stand still. Nothing else about them changes, and they do not know.
* **No hunger**: food and water stop running down, and nothing else does.

**F7** shows how the simulation is running; press it again for the full view, with
each person's nerves, plans and cone of sight.

## What they do by themselves

None of this is scripted. Each is something people sense, remember or feel, weighed with the rest:

* They **remember where things are**: water, work, shops, friends, places something bad happened.
  What they go back to they know better; what they do not use, they forget; they tell each other.
* A crime is only known to **whoever saw it**. Somebody has to find a guard and say so, or ring if
  their people have handsets, and until then nobody comes.
* They can work out that they are **being held**: no way out, a small room, walls somebody has just
  put up, others in the same clothes, how long it has been. Then they look for a way, call, try the door,
  dig if it can be dug, and lose hope or do not.
* They can have **too much company, or too little**. How fast depends on who they are. After a day
  alone most will go looking for somebody, and some will shout.
* What they feel **shows**, in posture, walk, face and gesture, from dancing on the spot to going
  down on all fours.

## A language model

The game talks without one. To give people a model's voice, open Settings, *Language model*,
and point it at any server that speaks the OpenAI chat protocol. It starts out set to
`http://10.0.0.125:5080/v1`. **Connect** reads the sampling settings, context size and chat
template from the server if it offers them.

* *Let a language model speak for people*: conversations, letters, books.
* *True LLM Mode*: it also decides what they do.
* *Language model writes the lore* (on the New world page): it adds to the world's history.

Nobody waits for the model. Until it answers, people fall back on their own words.

## Your own skins

Press E at any mirror and choose *Add your own*: it opens a folder. Any 64x64 Minecraft-style
skin put there can be worn, slim or classic. The same shelf is in the F6 view, for other
grown-ups, and F6 can also put a mirror wherever you like.

## Building it yourself

Install [Rust](https://rustup.rs), then run `tools/build.sh` (or `tools\build.bat`). The
simulation is in `rust/`, the Godot project in `godot/`, and the scripts that made the
machines are in `tools/blender/`. Tests: `cd rust && cargo test -p bloom_core`.

**To add to it, start at [`docs/README.md`](docs/README.md).** There is a page for every system, a
recipe for every kind of thing you might add, and the rules that keep saved worlds working.

## What was left out

* **No sexual content or nudity.** Everybody has an under-layer that does not come off, and
  there are no scenes built on sexual touching or humiliation. Romance, marriage and children
  exist; what happens in between is off screen, between willing adults.
* **Under-18s** take no part in romance, hugs, collars, clothing toggles, imported skins or the
  harvest horror. The simulation itself enforces this, not the menus.
* **Romance ends where fear or a chain begins.** Nobody who is bound, collared, held or afraid
  can be courted, hugged or asked for children.
* **Androids.** This repository had no android code to connect to, so nothing was added or
  changed.

## Not yet tried

The latest changes were built and tested on a machine without a graphics card: how fast they
run on a real one is not known, and the Windows library was compiled but not started. The
language model features were tested against a stand-in server, not a real model. There is no
ready-made library for Macs; `tools/build.sh` should make one, but nobody has tried.
