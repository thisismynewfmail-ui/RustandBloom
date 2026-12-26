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
| Left mouse | strike, dig, fire | N, P | prices and shares, handset |
| Right mouse | place, eat, aim | F2 | look into the person you are facing |
| F | second thing to do with it | F5, F12 | see yourself, take a picture |
| R, T | reload or change block shape, turn it | **F6** | the gardener's view (admin) |
| 1 to 9, Q | belt, drop | **F7** | under the skin (debug) |

**F6** stops time and looks down from above: drag people about, pose them, tie ropes and
chains, set ages and moods, dress them, raise buildings, lay blocks, change the hour and the
weather. **F7** shows how the simulation is running; press it again for the full view, with
each person's nerves, plans and cone of sight.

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
machines are in `tools/blender/`. `docs/ARCHITECTURE.md` explains how it fits together. Tests:
`cd rust && cargo test -p bloom_core`.

## What was left out

* **No sexual content or nudity.** Everybody has an under-layer that does not come off, and
  there are no scenes built on sexual touching or humiliation. Romance, marriage and children
  exist; what happens in between is off screen, between willing adults.
* **Under-18s** take no part in romance, clothing toggles, imported skins or the harvest
  horror. The simulation itself enforces this, not the menus.
* **Androids.** This repository had no android code to connect to, so nothing was added or
  changed.

## Not yet tried

It was built and tested on a machine without a graphics card. It has never run on a real GPU,
on Windows or on a Mac, and the language model features were tested against a stand-in server,
not a real model.
