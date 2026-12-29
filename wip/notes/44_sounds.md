# 44 · The sounds there are (for scores: `s.sound(t, "arm.mill.<x>", at, loud, pitch)`, `s.hum(t, secs, "arm.on.mill.<x>", at, loud, pitch)`)

In the tree now: `rust/crates/bloom_core/src/sound/arms/mill.rs` (lists `ONCE`, `ON`). A name that nobody has made fails a test there; if you need one that is not here, use the nearest and tell the sound builder.
**Say `loud` as how hard it is done, not how large the thing is** (1 = as it should be; .3 to .8 is usual): a tap already lies 12 dB under a press. `pitch` 1 = as made; smaller things 1.1 to 1.3, larger .75 to .9. Give the time at which the thing TOUCHES.
**Not yours to write**: arms that move (servos), steam, arcs, pours, water, fire and crackle of `fx` are heard by themselves (`bloom_mill/src/heard.rs`), and so is what a station does all day while nobody is in it (`rests` there: pump, flywheel, murmur, drip ..: look at your line, change it if it is wrong).

**Once**
- hands, small: tap tap3 clamp slip bolt screw latch unlatch hook hook_home unhook plug unplug skull collar cuff unclip clip strap pin peg button finger knuckle felt petal kiss comb snip snick key keyturn tick feel needle needles eye scan index roller lick root ribs
- pulled at, giving: groan strain tear joint lean taut give cord twang whip chain drop thread seal knot
- presses, jaws, hammers: press (it rests on them) press_home (the last of the stroke) stroke ram ram_back fold platen stamp stampdown bite bitebig crack snap crunch jaw tooth toggle shred_catch take chew stall reverse hammer blow dry anvil roll rivet blade ring1 ring3 ram4
- under pressure, wet: vent valve hiss gush drip drip_big sink (let down by oil, 1.9 s) dinner breath swallow slosh wring jet quench drain gut draw rose spit pitch
- current: spark arc arc_start fuse relay breaker_off breaker_on magnet_on magnet_off solder test
- the house: stop start hooter bell bell_line threebells trial door_steel gate door tube semaphore switch_rail carrier_stop hoist run glide forkout step sole points pawl ratchet talon squeak
- fire and iron: strike roar stove ladle_tip pour_start slag lip bail dropload petals ringout in turn
- saws: saw_start saw_stop (only if you hum no `saw`: `cuts` does)
- small machines: ring port
- goods: cube_out cube_drop stack set knock chute slide tumble stripfall clang hop let lift coin coins flapdown lid drawer zing bars bar plate pane pot
- paper: ticket tag print type home slot strip pen chalk punch leaf carbon note carry drum poise treadle tape
- reels and minds: spool wind filament rustle stick wipe lullaby last copy_wake fork lens whisper hush reed brush bead weep beat still
- `still`: nothing moves; the player lets everything that goes on sink to a third for 4.5 s x pitch

**Goes on**
belt rail chainrun crane(gantry) bridge hoistmotor winch capstan carrier mast rollers wires · key saw bite drill grind weld ram strain servo · jaws flywheel shredder shafts growl shake · hum mains magnet fan pump furnace breath roar pour bath oven steam steamwait boil simmer gasring lamp lampgas · winder reels wheel drain vein drip water wash stir · pendulum ticker pen needles drums cams clockwork paper ringgear(collar) ring screws · frames chainsway lungs tongue throat murmur whisper song organ choir heart gut arc wire

`arm.mill.head.<x>`, `arm.on.mill.head.<x>`, `arm.mill.copy.<x>`: the same words in small machines (their own: head.breath, copy.eye, copy.tear).
