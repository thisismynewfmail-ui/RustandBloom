//! What stands in the boxes of a great works as long as a machine has not been given a shape of its own: a plinth with its name on it, as `station/plain.rs` puts one up. It has every option that the machine is going to have,
//! takes as long over it, and says the right thing at the right second ([`Deed::Serve`]); so the whole house runs from the first day, and whoever builds one of them finds here what is asked of it.
//!
//! Nobody has to take anything out of here: [`station::by_id`] looks into [`station::ALL`] first, and a machine that has got its line there takes the place of its plinth by itself.

use crate::kit::Bench;
use crate::rig::{Pose, Rig};
use crate::score::{Deed, Score, Voice};
use crate::station::plain::{self, Door};
use crate::station::{cradle, takes, Choice, Job, Make, Now, Sort, Spec};

/// The second at which it comes to that in every machine of the right wall: beat twenty-seven of its job. These are seconds of the house; a score is written in seconds of its own ([`crate::score::BEAT`]), in which a beat is a little
/// shorter, and drawn out to the beat of the house when it is played.
pub const MOMENT: f32 = 31.5;
const OWN: f32 = crate::score::BEAT / (crate::pulse::LONG as f32 / 1000.0);

/// How long an option takes, in seconds as it is written; and when the moment is, if it is not [`MOMENT`].
type Long = (f32, f32);
/// One of them: its options with their names, how long each takes, and which stop of a road it is that it serves. (`table`: what is worked on stands on a table for two, and the time that takes to come and to go is not in it.)
fn plays(rig: &Rig, j: &Job, long: &[Long], table: bool) -> Score {
    let mut s = Score::new(rig, j.seed);
    let (comes, goes) = if table { (cradle::COMES, cradle::GOES + cradle::beats(1.4)) } else { (0.0, 0.0) };
    let (secs, moment) = long.get(j.option as usize).copied().unwrap_or((if table && j.much > 0.0 { j.much } else { 20.0 } / OWN * cradle::BEAT, MOMENT));
    // (a little longer or shorter each time: nobody does the same thing twice in the same second)
    let k = OWN * (1.0 + 0.04 * ((j.seed >> 9 & 0xFF) as f32 / 255.0 - 0.5));
    let end = secs * k;
    if j.awake { s.say(comes + 2.0, Voice::Victim, "here"); }
    let at = if moment > 0.0 && moment * OWN < end { moment * OWN } else { end * 0.6 };
    s.deed(comes + at, Deed::Serve(if table { j.place } else { j.kind }));
    s.end(comes + end + goes);
    s.done()
}
macro_rules! plinths {
    ($($id:literal $name:literal $room:expr, $takes:expr => $([$o:literal $n:literal $long:expr $(, $at:expr)?])+;)+) => {
        /// All that are only a plinth yet.
        pub const ALL: &[Make] = &[$(Make {
            id: $id,
            name: $name,
            sort: Sort::Station,
            room: $room,
            options: &[$(Choice { id: $o, name: $n, about: "", takes: $takes }),+],
            build: |k: &mut Bench, s: &Spec| plain::build(k, s, $name, $room, Door::Own),
            habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, Door::Own),
            score: |r: &Rig, _: &Spec, j: &Job| plays(r, j, &[$(($long, [$($at,)? MOMENT][0])),+], !matches!($id, "tower" | "stand" | "old" | "hat" | "two" | "points" | "regulator" | "pickup" | "control" | "matron" | "tailor" | "tuner")),
            view: [1.2, 0.0, 8.0, 7.0],
        }),+];
    };
}
use takes::{BODY, CUBE, HEAD, LOAD, NOTHING, TRUNK, WORK};
plinths! {
    // ---- the Knife Edge
    "usher" "the usher" [6.4, 5.2, 5.8], BODY | WORK => ["sit" "Take a seat" 64.0] ["slow" "Let her guess" 82.0, 50.1] ["asleep" "Off first" 58.0] ["brisk" "In a hurry" 38.0, 14.0] ["back" "Somebody has thought better of it" 60.0] ["again" "Would you get up, please" 36.0, 21.0];
    // ---- what stands on the roads
    "husk" "the heron" [4.8, 3.6, 5.4], WORK => ["back" "The back" 40.0] ["all" "Back, shins, forearms" 56.0] ["caps" "The shoulders" 32.0] ["spine" "What holds it up" 34.0] ["show" "Let her see it" 82.0];
    "last" "the cobbler" [6.2, 4.6, 4.8], WORK => ["suit" "Back, shins, cuffs" 62.0] ["flank" "A flank" 48.0] ["arc" "A little roof" 46.0] ["helm" "A shoulder over either ear" 48.0] ["blank" "On to the new one" 52.0] ["spare" "A plain one" 30.0, 11.7];
    "clasp" "the handshake" [5.6, 4.6, 5.0], WORK => ["grip" "Shake hands" 52.0] ["open" "Give me your hand" 46.0] ["fold" "Fold your hands" 64.0] ["blade" "Hold this" 46.0] ["pinch" "Hold it up to the light" 36.0] ["bolt" "Open. Shut. Open." 44.0] ["shelter" "Would you mind the draught" 48.0] ["cuff" "Laced over" 34.0];
    "rasp" "the cricket" [4.4, 4.0, 4.2], WORK => ["bit" "Which door was that?" 58.0] ["edge" "An edge" 36.0] ["point" "A point" 38.0] ["foot" "A foot" 32.0] ["trigger" "A kilo and a half" 48.0] ["governor" "It holds, or it is out" 46.0] ["gloss" "For the window" 36.0];
    "crossing" "the crossing" [6.4, 5.4, 5.2], WORK => ["one" "One eye" 76.0, 37.3] ["both" "Two eyes" 80.0, 37.3] ["oil" "In oil" 76.0, 37.3] ["but" "But one" 72.0, 37.3] ["dark" "While she sleeps" 52.0] ["home" "Back again" 58.0];
    "fitting" "the fitting room" [8.0, 5.6, 5.8], WORK => ["hers" "On her own arms" 72.0] ["ordered" "What has been ordered" 50.0] ["try" "Three to choose from" 108.0] ["back" "Off again" 40.0];
    "harp" "the harp" [5.4, 4.4, 5.8], WORK => ["wheel" "Two wheels" 72.0] ["lash" "Fourteen on a cord" 36.0] ["true" "Tuned again" 30.0, 25.6];
    "saddler" "the saddler" [4.8, 4.0, 4.4], WORK => ["saddle" "A plain saddle" 50.0] ["canopy" "The same coat" 54.0] ["straps" "Straps and felt" 40.0] ["cap" "Under the helm" 36.0] ["baskets" "Two baskets" 48.0] ["net" "Tied down" 32.0, 25.6] ["bag" "Six dressings" 38.0] ["grip" "Something to hold" 34.0];
    "parlour" "the show house" [6.9, 5.6, 5.4], WORK => ["step" "At the door" 76.0] ["garden" "In the garden" 72.0] ["bench" "At the bench" 70.0] ["shelf" "On the shelf" 64.0] ["burglar" "Once more" 82.0];
    // ---- the proving floor, and what is behind the little doors
    "round" "the round" [6.9, 5.6, 5.8], WORK => ["walk" "Round and round" 54.0] ["ride" "With a load on" 60.0] ["load" "A sack at a time" 60.0] ["fly" "Nine metres out" 58.0] ["tire" "Until it stops" 110.0];
    "proof" "the proof" [6.9, 5.6, 5.8], WORK => ["picture" "Whoever has ordered it" 46.0] ["far" "Who is that?" 50.0] ["plate" "What it holds" 34.0] ["strike" "Eleven strokes" 32.0, 25.6] ["stair" "Up and down" 42.0] ["locks" "Five doors" 36.0] ["dark" "It gets dark" 44.0] ["names" "Where is she?" 40.0];
    "graver" "the hand that signs" [4.6, 4.6, 4.8], WORK => ["ask" "What are you?" 38.0] ["once" "Only the plate" 22.0, 18.6] ["name" "She keeps hers as well" 44.0, 40.8] ["number" "Only the number" 12.0, 7.0] ["blank" "Nothing engraved" 8.0, 4.7];
    "pickup" "the little doors" [9.0, 4.6, 5.6], WORK => ["over" "Hand it over" 28.0, 23.3] ["show" "Only look" 14.0, 7.0] ["wrong" "Not that half" 12.0, 7.0] ["late" "You are late" 20.0, 9.3] ["lost" "No half at all" 36.0] ["back" "Take her out of it" 40.0];
    // ---- the great ones
    "tower" "Monday and Tuesday" [13.0, 9.0, 19.0], BODY | TRUNK | LOAD => ["brick" "A brick" 56.0, 37.3] ["bar" "A bar" 56.0, 37.3] ["rest" "What is left over" 32.6, 18.6] ["lean" "By inches" 62.0, 46.6] ["egg" "Look what was in there" 51.3, 37.3];
    "stand" "the rolls" [6.4, 5.6, 5.8], CUBE | LOAD => ["roll" "Once through" 28.0, 14.0] ["twice" "And back" 70.0, 35.0] ["iron" "Only iron" 28.0, 14.0];
    "old" "the old lady" [9.6, 9.6, 28.0], HEAD => ["slot" "By the slot" 9.3, 4.7] ["tap" "Tap" 46.6, 9.3] ["blast" "Blow" 23.3];
    "hat" "the hat" [6.0, 6.0, 5.0], BODY | TRUNK => ["lid" "Shut one, open the other" 32.6, 26.8] ["turn" "Not today" 23.3, 14.0];
    "two" "the Two" [3.6, 3.6, 5.0], BODY | TRUNK => ["hold" "Hold on" 67.6, 65.2] ["let" "Go on" 5.8, 4.7] ["look" "Look" 11.7, 4.7];
    "points" "the Pointsman" [4.0, 4.0, 4.6], NOTHING => ["call" "Call one" 9.3, 4.7] ["all" "All of them" 10.5, 4.7] ["ask" "Ask first" 17.5, 14.0] ["bell" "The bell" 9.3, 4.7] ["dial" "The dial" 8.2, 4.7];
    "regulator" "the Tongue" [3.2, 1.6, 4.0], BODY => ["beat" "There and back" 74.6, 37.3] ["on" "On" 32.6, 28.0] ["off" "Off" 28.0, 14.0] ["slip" "The ring" 30.3, 16.3] ["motor" "Nobody" 37.3, 18.6];
    "control" "the Foreman" [11.0, 11.0, 6.0], NOTHING => ["look" "Look" 9.3, 4.7];
    // ---- those who ride on rails of their own
    "matron" "the Matron" [1.8, 1.8, 1.9], NOTHING => ["tuck" "Straighten a collar" 9.3, 4.7];
    "tailor" "the Tailor" [1.5, 1.5, 1.6], NOTHING => ["measure" "Take a measure" 9.3, 4.7];
    "tuner" "the Tuner" [1.4, 1.4, 1.7], NOTHING => ["tune" "Tune" 9.3, 4.7];
}
