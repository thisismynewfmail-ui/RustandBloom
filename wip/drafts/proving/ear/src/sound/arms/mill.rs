//! What one hears of the works.
//!
//! | Name | What it is |
//! |---|---|
//! | `arm.mill.<what>` | heard once: [`ONCE`] |
//! | `arm.on.mill.<what>` | goes on until it is told to stop: [`ON`] |
//! | `arm.mill.head.<what>`, `arm.on.mill.head.<what>` | the same of a small machine with somebody's head in it; and `copy.` of the one where heads are made twice. Whatever has no way of its own there sounds as it does elsewhere |
//! | `arm.mill.far.<what>` | from the street, or from eight floors up ([`FAR`]) |
//!
//! The house is one animal, and one is to hear that. Everything that is cast in it stands in the same proportions (`CAST` in `mill/bench.rs`); whatever is loud goes through
//! the same bones; the iron lies half a note under what the current hums, so that the two are never quite at peace; and everything is exact. A pawl falls after forty
//! thousandths of a second, not after about forty. Nothing in here is in a rage. It has all been done ten thousand times.
//!
//! How loud each of them is, is said in decibels where it is made (`told`, `round`), as an ear counts them, and it is said of the loudest moment: a finger
//! that taps on somebody lies at -22, a gate that shuts at -14, a press that comes home at -10, Old Tom at -9. So whoever plays them need not know what they are.
//!
//! `mill/bench.rs` is what they are put together from, `mill/once.rs` and `mill/going.rs` are the sounds, `mill/air.rs` the music of the place.
//!
//! To add one: an arm in `mill/once.rs` or `mill/going.rs`, its name in the list here, and look at the test at the end: it says if it is too much like another.

mod air;
mod bench;
mod going;
mod once;

pub use air::tune;

/// Heard once. In a score: `s.sound(t, "arm.mill.clamp", at, loud, pitch)`, at the moment at which the thing touches.
pub const ONCE: &[&str] = &[
    "tap", "clamp", "slip", "bolt", "screw", "latch", "unlatch", "hook", "hook_home", "unhook", "plug", "unplug", "skull", "collar", "cuff", "unclip",
    "clip", "strap", "pin", "peg", "button", "finger", "knuckle", "felt", "petal", "unstick", "comb", "snip", "key", "keyturn", "tick", "groan",
    "strain", "tear", "joint", "lean", "taut", "give", "cord", "twang", "whip", "chain", "drop", "press", "press_home", "stroke", "ram", "ram_back",
    "bite", "bitebig", "crack", "snap", "crunch", "jaw", "tooth", "toggle", "shred_catch", "take", "chew", "stall", "reverse", "hammer", "blow",
    "anvil", "roll", "stamp", "stampdown", "platen", "fold", "saw_start", "saw_stop", "needle", "drain", "vent", "valve", "hiss", "gush", "drip_big",
    "sink", "dinner", "breath", "swallow", "slosh", "wring", "jet", "quench", "strike", "roar", "stove", "spark", "arc_start", "fuse", "breaker_off",
    "breaker_on", "relay", "magnet_on", "magnet_off", "solder", "eye", "scan", "test", "stop", "start", "hooter", "bell", "bell_line", "threebells",
    "door_steel", "gate", "tube", "semaphore", "switch_rail", "carrier_stop", "hoist", "step", "sole", "run", "glide", "forkout", "ladle_tip",
    "pour_start", "slag", "spit", "lip", "bail", "dropload", "petals", "ringout", "ram4", "cube_out", "cube_drop", "stack", "set", "knock", "tap3",
    "chute", "slide", "tumble", "stripfall", "clang", "hop", "let", "lift", "coins", "coin", "flapdown", "lid", "drawer", "zing", "bars", "ring3",
    "ring1", "ticket", "tag", "print", "type", "home", "slot", "strip", "pen", "chalk", "punch", "leaf", "carbon", "note", "carry", "drum", "points",
    "spool", "wind", "thread", "filament", "rustle", "snick", "stick", "wipe", "lullaby", "last", "copy_wake", "fork", "lens", "whisper", "hush",
    "needles", "ribs", "haul", "root", "pitch", "rivet", "tape", "talon", "pawl", "ratchet", "blade", "seal", "squeak", "poise", "treadle", "rose",
    "trial", "beat", "door", "in", "turn", "dry", "ring", "port", "draw", "drip", "bar", "plate", "pane", "gut", "arc", "feel", "pot", "reed",
    "brush", "bead", "knot", "weep", "index", "roller", "copy.eye", "still", "alarm", "crackle", "label", "socket_turn", "switch",
    "bell_one", "paper", "crumble", "cut", "glass", "heart", "hose", "root_in", "squelch", "vein",
    "ear", "jolted", "pocket", "lastone", "sounding", "wrongkey", "rightkey", "unfolds", "toad", "weighed", "tongue",
    "desk_bell", "glove", "prise", "lining", "chatter", "peck", "glint", "knives", "caught", "perch", "hoard",
    "beak", "envelope", "bones", "umbrella", "furl", "sheeted", "tack", "stroke1", "spoke", "clicked", "awl", "gore",
    "tock", "monday", "tuesday", "teeth", "gulp",
    "littledoor", "halves", "hat", "card", "burin",
];
/// The same from a long way off, at half the rate.
pub const FAR: &[&str] = &[
    "far.thud", "far.fall", "far.groan", "far.hooter", "far.saw", "far.chain", "far.vent", "far.door",
];
/// What goes on. In a score: `s.hum(t, secs, "arm.on.mill.saw", at, loud, pitch)`.
pub const ON: &[&str] = &[
    "belt", "rail", "chainrun", "crane", "hoistmotor", "capstan", "key", "saw", "bite", "drill", "grind", "weld", "ram", "strain", "servo", "jaws",
    "flywheel", "shredder", "shafts", "growl", "shake", "hum", "mains", "magnet", "fan", "pump", "furnace", "roar", "pour", "bath", "oven", "steam",
    "steamwait", "boil", "gasring", "winder", "reels", "wheel", "drain", "vein", "drip", "water", "wash", "pendulum", "ticker", "pen", "drums",
    "cams", "clockwork", "paper", "ringgear", "ring", "screws", "frames", "chainsway", "lungs", "tongue", "throat", "murmur", "whisper", "song",
    "organ", "choir", "heart", "bridge", "winch", "carrier", "rollers", "mast", "wires", "simmer", "lamp", "lampgas", "needles", "breath",
    "head.breath", "gut", "arc", "wire", "stir",
    "cord", "hums", "lift", "screw", "brush", "pitch", "neck",
    "tremble", "keys", "riddle",
    "watches",
    "coals",
    "turntable", "rainpane",
];
/// Other words for the same.
const ALSO: &[(&str, &str)] = &[
    ("on", "magnet_on"), ("off", "magnet_off"), ("out", "cube_out"), ("pour", "pour_start"), ("wheel", "ratchet"), ("grab", "take"), ("back", "reverse"),
    ("breathe", "breath"), ("uncuff", "unclip"), ("whip2", "whip"), ("drawer2", "drawer"), ("copy.tear", "weep"), ("thud", "set"), ("catch", "shred_catch"), ("key_turn", "keyturn"),
    ("beat_missed", "beat"), ("bulb", "socket_turn"), ("burst", "glass"), ("clank", "clang"), ("clink", "zing"), ("clip_on", "clip"), ("creak", "joint"), ("crease", "fold"),
    ("drum_home", "drum"), ("figures", "index"), ("flaps", "flapdown"), ("gives", "give"), ("lever", "toggle"), ("measure", "tape"), ("page", "leaf"), ("pluck", "cord"),
    ("switch_off", "switch"), ("tin", "plate"), ("scrape", "wipe"),
];
const ALSO_ON: &[(&str, &str)] = &[
    ("collar", "ringgear"), ("gantry", "crane"), ("field", "magnet"), ("coil", "magnet"), ("gas", "lampgas"), ("spindle", "wheel"), ("chain", "chainrun"), ("hoist", "hoistmotor"), ("last", "hums"),
    ("cart", "rollers"), ("drag", "strain"), ("lung", "lungs"), ("ratchet", "winder"), ("rattle", "shake"), ("reel", "reels"), ("roll", "rollers"), ("slide", "brush"), ("rub", "brush"),
];

/// Every name there is, whole.
pub fn all() -> Vec<String> {
    ONCE.iter().chain(FAR).map(|w| format!("arm.mill.{w}")).chain(ON.iter().map(|w| format!("arm.on.mill.{w}"))).collect()
}
/// By its own name; or by the word for it that is used elsewhere; or, if it is part of something small, as the same thing sounds in a large one.
fn find(what: &str, also: &[(&str, &str)], make: impl Fn(&str) -> Option<Vec<i16>>) -> Option<Vec<i16>> {
    let one = |w: &str| make(w).or_else(|| also.iter().find(|q| q.0 == w).and_then(|q| make(q.1)));
    one(what).or_else(|| what.strip_prefix("head.").or(what.strip_prefix("copy.")).and_then(one))
}
/// Make one that is heard once, by its whole name; nothing, if there is none.
pub fn make(name: &str, seed: u64) -> Option<Vec<i16>> {
    find(name.strip_prefix("arm.mill.")?, ALSO, |w| once::make(w, seed))
}
/// Make one that goes on.
pub fn going(name: &str, seed: u64) -> Option<Vec<i16>> {
    find(name.strip_prefix("arm.on.mill.")?, ALSO_ON, |w| going::make(w, seed))
}

