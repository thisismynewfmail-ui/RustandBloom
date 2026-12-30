# motion: how all androids move (29 December)

## 1. What is there now

**Every model is somebody.** All 103 have a row (`anim/habit.rs`; the rows by class in `anim/habit/basic.rs`, `fembot.rs`, `nandroid.rs`, `labour.rs`, `service.rs`) and one thing that only it does, told beside the row in a few lines (`anim/own.rs` is the language for it). The row says: pace and size, what it would rather do about it when something has it, how it hangs and how still, what it has eyes for and how long, what fear makes of it (freezes, shakes, fights, turns to whoever is there, goes on as always, grows calm), how it walks, stands, blinks, idles, sleeps, goes dark, and how the frame hangs that it hangs in. The first model of every class changes nothing but its gesture.

**Where it is seen.** On the rail (a good third of all that they do, the likelier the longer it has not been done), as a head alone in a cup or on a shelf (every ten seconds or so), standing with nothing to do (`Act::Own`, in `Make::idles`, so in chores and between two jobs; the works' staff has it too), and by whoever stands about anywhere with no act at all, once in 12 to 40 s: shops, kerbs, kitchens. Broken parts stick half way and begin again. An arm that comes off goes on for eight seconds with what its hand always did (Rosalind types).

**New efforts for everybody** (`anim/common.rs`): a hand towards the next one, a look behind, a held breath before a gate, going slack and coming to with a start, one ear to something, holding tight, leaning out to see past the one in front. And what can be asked for: `Held.asks` (`bloom_mill::body::Ask`, 23 of them; in a score `Score::asks`), done at once, once, each in a way of their own, a head alone too.

**One cause.** `Animator::tug`: what somebody does to their cuffs and their frame. The rail draws the cuff that gives and the frame that swings by that; the dice of its own are gone. Whoever swings far enough holds against it (about 15 degrees).

**They know what goes on** (`Animator::hears`, `own::About`): who looks on, who hangs before and after them, what is being done near by, where it is warm, and in how many seconds the next blow falls. Cordelia opens her eyes a second and a half before it, T5 makes himself fast, of the others one in three holds their breath or holds on. A switch is thrown, and heads turn to it one after another down the rail, eight metres in a second (`Ways::clack`).

**The books are seen.** `Look::does`: what `Inside.last` says somebody has done is done by their body on the rail, in the cups and on the belts.

**Far off** (beyond 17 m, heads beyond 13): the head of each has a line of its own on the sheet and goes on looking about and blinking, by its row (`works_many.rs`).

**At work, asleep, dark.** Everybody gets from one stroke to the next in a way of their own, and strikes when it is heard (`Works::feels`). Asleep on the mains the lids come down after the head and what burns behind them goes up and down slowly. What floats comes down when the current goes.

**On belts and trays.** Nobody's head is in the belt any more, whoever is one to make themselves small lies on their side (`Habit::lies`), and on the tray of a hoist whoever wears a skirt kneels and sits on their heels; before, their legs hung through it.

**For the great works**: `Held.play` (a cuff on a chain, `Score::gives`), `Held.lifts`, and on table's side `bent`, `palm`, `sits` are carried out in `anim/held.rs`; `Shed::holds` keeps an arm in the shape it was set in.
