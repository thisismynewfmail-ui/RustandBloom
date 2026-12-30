# The master desk of a great works

**Code:** the machine itself: `rust/crates/bloom_mill/src/station/control.rs`. What is done from there: `life/mill/control.rs`; what stands on its tube: `life/mill/board.rs`. The page asks for it in
`rust/crates/bloom_godot/src/works_board.rs`; the glasses in the room are `rust/crates/bloom_godot/src/works_tubes.rs`, the lamp on the roof `rust/crates/bloom_godot/src/works_beam.rs`. The page is
`godot/scripts/ui/works_control.gd`, its tube `godot/scripts/ui/works_tube.gd`, the eye that goes out of it `godot/scripts/ui/works_eye.gd`.
**Seen in the game:** in either of [the two great works](great-works.md), in the cabin over the middle of the hall; one goes up to it from the bridge on −28.

## The idea

Every machine there has a desk of its own, and whoever stands before one has to look somebody in the face. Up in the cabin there is a desk from which one has hold of all of them, and nobody. That is what is
horrible about it, and why it is a second way and not a better one: nothing can be done from there that could not be done down there, and the desks on the floors stay as they are.

It is somebody, twice. The Foreman hangs over it from a rail (`neck.0`), goes from window to window, and lets one or does not. She who types sits in the middle of her type bars (`neck.1`) and says nothing but
what stands on the paper.

## How it works

**A command takes effect at once.** The page calls a function of `Stage` in `life/mill/control.rs`; that asks him (`has_leave_up_there`), pulls the same lever that anybody down there would pull
(`has_the_lever_down`), has a line typed (`Paper`) and asks the machine to show it (`Shows`). What the machine then does, a shoe that comes down on a wheel, a plug that goes from one number to another, a pipe that speaks,
is a job like any other with a score of its own, one for each sort of command (`Does`), and comes a beat later. Nobody waits for it. As long as something is still to be shown the machine is told how the desk stood
before (`Mill::desk_stands`), so that no lever has gone over before the hand is on it.

**What can be done.**

| | function | what it is |
|---|---|---|
| a station | the functions of its own desk (`life/mill/own_hands.rs`) | whoever stands up there stands at all of them (`is_at_the_master_desk`); instead of whoever has the lever he is asked (`asks_him_instead`) |
| a row, a road, a wheel, a ring, a way, the brake | `holds_from_the_desk` | `Lever::{Gang, Wheel, Ring, Way, Brake}`: a place in a list that never changes |
| a main | `throws_a_main_up_there` | as at the wall of drums |
| the beat | `turns_the_beat` | `Pulse::turn`, and from the next beat on everything that has begun is drawn out with it (`the_beat_is_set`) |
| the lamps of the hall | `blacks_out` | nothing else stands still for that |
| everything | `stops_everything` | the brake, and the mains but for that of the hooks |
| somebody | `sends_from_the_desk` | it is written on their docket; `Paper::sent` says it again until they are there |
| somebody, home | `lets_go_from_the_desk` | up by the express and out by the door; it has to balance, so somebody else is called |

Who may: `has_leave_up_there`. Whoever has been shown out today, or has let people down while he cares, is refused (`no`: ribs close over the keys, and that is written down as well). Three things he wants to hear twice.
If nobody is awake up there nobody is asked.

**When nobody stands there** things go on: every minute and a half or so he does something himself (`he_sees_to_it`), on the same paper. As long as somebody does stand there nobody down in the hall turns anything on again that they
have turned off (`keeps_the_hours`).

**At the end of a shift** she reads out how many (`the_desk_goes_on`, `read_out`), and one can tear it off (`tears_off_the_paper`): a slip like those of the desks, that lies in one's bag.

**The drawing.** The house is folded out like a box that has been opened, for whoever stands at the desk and looks at the street: the right wall on the left hand, the left wall on the right one, the wheels between them, the rooms by
the street above, the floor and the fires below. `spot` puts any place of the house on it, and so everybody has a point where they are; `Drawing` is what never moves, `Board` what does. Nobody has to choose a storey first.
The great tube in the room shows the same (`works_tubes.rs`), drawn from what the picture has been told already, eight times a second and only from near by.

**The eye** leaves one's head through the tube and looks out of whoever runs the station that has been chosen (`Stage::lens_of`). Between two of them it blinks: what comes into the picture there needs a few pictures until it
stands. Some look away, and have to be told.

## Adding to it

*Something new that can be done from there:*

1. A word in `Does`, at the end, and the same word as an option of the machine at the same place, with a score (`station/control.rs`). A test compares the two lists.
2. A function in `life/mill/control.rs`: ask him, do it by a function that there is already, say `is_done_up_there`.
3. One line in `works_board.rs`, and a key on the page. Whatever cannot be done says why not in a whole sentence.
4. What it is called when it is read out (`Does::counted`), and a line for him (`LINES`).

*A new station* is there by itself, as soon as it stands in the plan. If it stands in no wall, say in `board.rs` where its box is to lie if there is something there already (`apart`); a test says whether two lie on each other.

## Do not

* Do not call `works_hold` from anything that shows more than one station: as long as somebody has hold of one the house begins nothing there.
* Do not let anything on that page that runs by itself wait for the world (`BloomWorld::stage`). It asks with `glance`; if nothing comes back, what was there before is good enough.
* Do not send the eye out without somebody who brings it home. `finish` is called however a page is shut, and the eye goes home by itself if it is taken away.
* Do not reckon a beat as so many thousandths. Ask `Pulse`; there is a wheel now.

## Tests

* `cargo test -p bloom_mill -- station::control`: every box of both walls has a hole of its own on the boards, he never hangs the wrong way up, and what is heavy falls on the beat.
* `cargo test -p bloom_core -- life::mill::control life::mill::board`: every command does what it says and nothing besides; the beat is turned and nobody jumps; everybody lies on the drawing where they are.
* `godot --headless --path godot -- play open=works5 drill=control_all seed=5 culture=2` in the running game (`godot/scripts/drill_control.gd`): every station of the house from the desk, and something with each.
