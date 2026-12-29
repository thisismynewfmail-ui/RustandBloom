#!/usr/bin/env python3
"""heads.py <copy>: puts right, in somebody's copy of the sources, the heads of nine files (their //! and ## paragraphs) that say what is not so any more. Not a line of code is touched.
Says of each whether it has been done; does nothing to a file that has been put right already."""
import sys, os
R = sys.argv[1]
C, M, G = 'rust/crates/bloom_core/src/', 'rust/crates/bloom_mill/src/', 'rust/crates/bloom_godot/src/'
DO = [
 (C+'life/mill/fitted.rs',
  "those who work in it, and those whose heads run its stations; fifteen to\n//! twenty on the Line, a wall of faces,",
  "those who work in it, and those whose heads run its stations; forty\n//! and more on the Line (in a small house thirty), a wall of faces,"),
 (C+'life/mill/mod.rs',
  "//! * `desk.rs`, `shop.rs`: the two counters upstairs, for the player and for everybody else;\n",
  "//! * `desk.rs`, `shop.rs`: the two counters upstairs, for the player and for everybody else; `bargain.rs`: the same for whoever has a form before them; `wall.rs`: the counting-house;\n//!   `slips.rs`: what is printed there; `brought.rs`: somebody brings one of their own to have it made a second time;\n"),
 (C+'civ/own/mill.rs',
  "`mill/decay.rs`: what has\n//!   become of all this since.\n",
  "`mill/decay.rs`: what has\n//!   become of all this since; `mill/growth.rs`: where something has grown through it.\n"),
 (C+'civ/own/mill/course.rs',
  "//! `courses.txt`: `cargo run --example courses` lays it anew when a machine has been given its mouth somewhere else. The last metre at either end is fitted to the machines as they are.\n",
  "//! `courses.txt`: [`lay_all`] lays it anew, through the bare house, when a machine has been given its mouth somewhere else, and gives back the lines for that file. The last metre at either end is\n//! fitted to the machines as they are.\n"),
 (C+'life/double.rs',
  "need know nothing else about it. Until there is one, a house in which\n//! androids are made does it in the frames where heads are woken",
  "need know nothing else about it. Where a town has none, the house in which\n//! androids are made does it in the frames where heads are woken"),
 (M+'ways.rs', "//! A house has a hundred and twenty ways. All that belong together", "//! A house has a hundred and seventy ways. All that belong together"),
 (M+'flow.rs', "The Line is a ring with four places for every frame;", "The Line is a ring with two places for every frame;"),
 (G+'works_trial.rs',
  "//! As long as the simulation does not say itself what goes on in a works, this is where `works.rs` hears of it ([`looks`]). When it does, everything here can go, and with it what\n//! speaks of `works_trial` in `sim.rs`, `works.rs` and `world.rs`.\n",
  "//! In a town the simulation says what goes on in a works (`life/mill/look.rs`); here, where there is no town, `works.rs` hears of it from [`looks`]. It is only there for whoever looks at a machine, a lamp\n//! or a floor, and would not wait for a whole world.\n"),
 ('godot/scripts/ui/works_page.gd', "(`life/mill/lever.rs`, `desk.rs`,", "(`life/mill/own_hands.rs`, `desk.rs`,"),
]
bad = 0
for f, a, b in DO:
    p = os.path.join(R, f); t = open(p, encoding='utf-8').read()
    if a in t: open(p, 'w', encoding='utf-8').write(t.replace(a, b, 1)); print('put right ', f)
    elif b in t: print('is so      ', f)
    else: print('NOT FOUND ', f); bad = 1
sys.exit(bad)
