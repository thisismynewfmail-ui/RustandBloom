//! What people say to one another, and to you.
//!
//! Lines are built from who is speaking, to whom, how they feel and what they remember.
//! When a language model is connected it speaks for them instead; this is what it falls
//! back to, and what most of the town uses.

use super::patter;
use super::after;
use super::clockwork::{self, Cog};
use super::coax::{Coax, Come};
use super::folk;
use super::item::{self, Piece, Skill};
use super::leash::Bearing;
use super::person::{Id, *};
use super::say;
use super::society::Society;
use crate::civ::history::Kind as Size;
use crate::civ::style::*;
use crate::droid::Seat;
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq)]
pub enum Topic {
    Greet, Bye, Weather, Work, Tale(Memory), Need, Feeling, Compliment, Insult, Flirt, Thanks, Refuse, Fear, Threat, Order(String), Price(String, f32), Small, Joke, Dream, Town, Family, Alarm,
    Pain, Yield, Sorry, Calm, Beg, Pray, Sell, Barter, Empty, Closed, Halt, Shock, Naked, Blood, Lost, Agree, Laugh, Comfort, Hunger,
    // ---- alone, or not alone enough
    Lonely, Mutter, Answer, Hush, Space, Stare, Tail, Leave,
    // ---- held somewhere: how sure they are of it, 1 to 3
    Held(u8),
    /// the same with nothing shut about it, only a rope or a chain; 4 is a call for help
    Tethered(u8),
    Shut, Plea, Confer, Beseech, Freed, Whoses, Safe, Hold, Fetching, Collared(Bearing), Loosed(u8), Adrift,
    // ---- fetching help
    Report(String), Coming, NoAnswer, WhereWatch, Bell,
    /// somewhere worth knowing: its name, what for, and which way
    Where(String, &'static str, String),
    Avoid(String), Nobody, Found(String), Gone,
    /// taken in, what one was just told; was it a warning
    Noted(bool),
    /// a feeling getting out: which, and is it at its worst
    Burst(&'static str, bool),
    /// held, or touched on the arm; and were they glad of it
    Touched(bool, bool),
    // ---- shutting up shop (`hours`)
    /// it is time to go: how often one has been told, 0 for the first warning
    Shutting(u8),
    /// come for nothing, and what the board by the door says
    TooLate(String),
    /// one of the watch, at a door that ought not to have opened: on somebody, or on nobody
    WhoIsThere, Ajar,
    // ---- a night out (`nights`)
    InLine, SeeHome, GoodNight,
    /// what is being kept today, and what one says of it
    Feast(&'static str, &'static str),
    // ---- what somebody has on (`attire`)
    /// said across the street: 0 of too little, 1 of the state it is in
    Dress(u8),
    /// by whoever thinks it is their business
    Decent,
    LendMe, TakeMyCoat, NoCoat, Brazen,
    /// to somebody in uniform, and to somebody in a uniform that is not theirs
    Officer, NotYours,
    /// at the door of a good house
    NotLikeThat(&'static str),
    /// an animal: its name; 0 get away from it, 1 look at that, 2 get out of there
    Beast(String, u8),
    /// strangers in the shops at night
    Raiders,
    /// somebody has come in from outside, where nobody ever has (`civ::fallen`)
    Outside,
    /// something in the ground, or against the sky: what, and which way it is; nothing, if one is standing before it
    Sight(String, String),
    /// about a weapon: what is being said of it, and what it is called
    Arms(Say, String),
    /// said by one of those who were made, or to one, or of them: what, and about which part of it
    Droid(Cog, Option<Seat>),
    /// to somebody who will not keep their distance (`touch`): 0 would they mind .. 2 get away from me
    Room(u8),
    /// by somebody whom something has hold of (`fast`)
    Fast(super::fast::Say),
    /// about those from the nest: which, `nest::words::of_them`
    Hatched(u8),
}

/// What people say about weapons, and to them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Say {
    /// with one pointed at them
    Covered,
    /// and they know what it does, from the last time
    Again,
    /// and they have no idea what it is
    What,
    /// pointed at them by somebody they like
    Elsewhere,
    /// shown to somebody, so that it need not be used
    Warn,
    /// a fine one, on somebody else
    Nice,
    /// they would not be seen dead with it
    Ugly,
    /// just picked up, and pleased with it
    Mine,
    /// just picked up, and no idea
    Puzzle,
    Dry,
    Jam,
    /// it went off
    Oops,
    /// a limb that will not do as it is told
    Numb,
    /// on fire
    Burning,
    /// it is a while ago, and it still hurts
    Still,
    /// what they dreamt of
    Dreamt,
    /// one of the watch, to somebody walking about with one in their hand
    PutAway,
    /// selling one, and buying one
    Offer,
    Want,
    /// on their feet again, to whoever did it
    After,
    /// the moment it is done to them
    Struck,
    /// said in their sleep
    Asleep,
    /// would they mind putting it away
    Away,
    /// at the sight of whoever did it
    Flinch,
    /// not for sale; too much; too little; done
    Kept,
    Dear,
    Low,
    Done,
    /// their own: praised, and defended
    Boast,
    Huff,
    /// what it is, to somebody who asked; or no idea; and what one says to that
    Explain,
    Dunno,
    Oh,
    /// one they cannot get out of their head, and what their friends say to that
    Covet,
    Tease,
    /// from those who know about such things
    Advise,
    /// what it has come to, in this town
    Unrest,
    /// to somebody it was done to; and by somebody it was done to as well
    Console,
    Same,
    /// asked what they know of weapons, and it is nothing
    Never,
}
impl Say {
    pub const ALL: [Say; 40] = {
        use Say::*;
        [Covered, Again, What, Elsewhere, Warn, Nice, Ugly, Mine, Puzzle, Dry, Jam, Oops, Numb, Burning, Still, Dreamt, Offer, Want, Struck, Asleep, Away, Flinch, Kept, Dear, Low, Done, Boast, Huff, Explain, Dunno, Oh, Covet, Tease, Advise, Unrest, Console, Same, Never, PutAway, After]
    };
}

type Lines = &'static [&'static str];

fn greeting(c: u8, hour: f32) -> Lines {
    let early = hour < 11.0;
    let late = hour > 18.0;
    match c {
        CROWN => if late { &["Good evening, {you}.", "Ah, {you}. A fine evening for it.", "{you}! Do sit."] } else { &["Good day, {you}.", "{you}, how well you look.", "Ah, good morning."] },
        METRO => &["Hey, {you}.", "Hi! How's it going?", "{you}. Long time.", "Hey, what's up?"],
        KURO => &["Yo.", "{you}. You're still alive, then.", "Hey. Keep walking with me.", "Evening. If it is evening."],
        GRAU => &["Well met, {you}.", "God keep you, {you}.", "Hail.", "You walk late, {you}."],
        YUKI => if early { &["Good morning, {you}.", "Cold this morning, isn't it?"] } else { &["{you}. Please, come in out of the wind.", "Good evening, {you}.", "Ah, {you}."] },
        DEEP => &["Mind your head, {you}.", "Morning. Or whatever it is up there.", "Oi, {you}.", "Still breathing? Good."],
        SALT => &["Ahoy, {you}!", "{you}, you old gull.", "There you are.", "Watch the boards, they're slick."],
        OSSU => &["Peace on your house, {you}.", "The sun finds you well, {you}.", "Sit, sit. You are welcome."],
        _ => if early { &["Morning, {you}!", "You're up with the hens, {you}.", "Morning, love."] } else if late { &["Evening, {you}.", "Long day?", "Evening, {you}. Kettle's on."] } else { &["Hello, {you}!", "Oh, it's you, {you}.", "Hello there."] },
    }
}

/// Slots: {you} given name or a polite nothing, {me}, {role}, {place}, {town}, {tale},
/// {thing}, {price}, {need}, {dream}, {kin}, {sky}.
fn pool(t: &Topic, a: &Person, warm: f32) -> Vec<&'static str> {
    let has = |x: &str| a.has_tag(x);
    let mut v: Vec<&'static str> = vec![];
    let mut add = |l: Lines| v.extend_from_slice(l);
    match t {
        Topic::Bye => add(&["Well. I should get on.", "See you, {you}.", "Mind how you go.", "I've kept you long enough.", "Until next time."]),
        Topic::Weather => add(&["{sky}", "{sky} My knees knew yesterday.", "{sky} It'll turn, it always does.", "{sky} I've the washing out, too.", "{sky} You'd think somebody was in charge of it."]),
        Topic::Work => {
            add(patter::trade(a.role));
            if a.post.is_some() { add(&["Long day at it already.", "I'm getting better at it. Slowly.", "You'd think a {role} would be paid more."]) }
            if has("diligent") { add(&["I like it best when it's finished and right.", "Nobody notices good work. That's how you know it's good."]) }
            if has("careless") { add(&["Nobody checks, you know.", "It'll hold. Probably."]) }
        }
        Topic::Tale(m) => {
            if m.sure > 0.85 { add(&["I was there. {tale}.", "I saw it. {tale}.", "You haven't heard? {tale}."]) } else if m.sure > 0.5 { add(&["They say {tale}.", "Have you heard? {tale}.", "I had it from {from}: {tale}."]) } else { add(&["I don't know that I believe it, but {tale}.", "People will say anything. {tale}, supposedly.", "There's a story going round that {tale}."]) }
        }
        Topic::Need => add(&["I could sleep standing up.", "I haven't sat down since dawn.", "{need}"]),
        Topic::Hunger => add(&["I'd give a week's pay for something hot.", "My stomach thinks my throat's been cut.", "Is that bread I smell?"]),
        Topic::Feeling => {
            let (m, x) = a.mood.top();
            match (m, x > 0.45) {
                ("joy", _) => add(&["I'm happy today. Don't ask me why.", "Things are all right, aren't they?", "I woke up smiling. Imagine."]),
                ("sadness", _) => add(&["I'm all right. No, I'm not, really.", "Some days are heavier.", "Don't mind me."]),
                ("grief", _) => add(&["I keep laying a place for them.", "It's quiet at home now.", "People tell me it gets smaller. It doesn't. You get bigger round it."]),
                ("anger", _) => add(&["I could put my fist through something.", "Don't. Not today.", "Do you know what they did?"]),
                ("fear", _) => add(&["Did you hear something?", "I don't like being out after dark now.", "I count the children twice."]),
                ("love", _) => add(&["I can't stop thinking about {love}.", "Is it obvious? It's obvious.", "I've been walking into doors."]),
                ("boredom", _) => add(&["Nothing ever happens here. Thank God.", "I'd give anything for something to happen."]),
                ("pain", _) => add(&["It only hurts when I move.", "I'm fine. It's fine. Ow."]),
                _ => add(&["Can't complain.", "Same as ever.", "I'm well enough.", "Getting by. Isn't that what we say?", "Better for seeing you.", "Up and down. Mostly along."]),
            }
        }
        Topic::Compliment => add(&["That colour suits you.", "You've a good face, you know that?", "You always know what to say.", "I like talking to you.", "I tell people about you, you know. Good things.", "You make it look easy.", "I'm glad it's you."]),
        Topic::Insult => {
            add(&["I've scraped better off my boot.", "Were you born this dull, or did you practise?", "I'd explain, but I'd have to draw it.", "Go and be useful somewhere else."]);
            if has("gentle") || has("kind") { v = vec!["I don't think I want to talk to you.", "That was unkind. You know it was."] }
        }
        Topic::Flirt => {
            add(&["You've something on your face. No, leave it. It's just your smile.", "Walk with me? The long way.", "I saved you a seat. I've been saving it for weeks.", "Were you always this distracting?"]);
            if has("shy") { v = vec!["I, um. You look nice. That's all.", "I practised something to say and it's gone."] }
        }
        Topic::Thanks => add(&["Thank you. Truly.", "You didn't have to do that.", "I won't forget it.", "That's good of you, {you}."]),
        Topic::Refuse => add(&["No. Sorry.", "I'd rather not.", "Ask me something else.", "I don't think so."]),
        Topic::Agree => add(&["All right.", "Yes, go on then.", "I'd like that.", "You've talked me into it."]),
        Topic::Fear => add(&["Stay back!", "Please, I haven't done anything!", "Somebody!", "Oh God. Oh God."]),
        Topic::Threat => add(&["Try it. Go on.", "You picked the wrong {role}.", "I'll put you in the ground.", "Last chance to walk away."]),
        Topic::Order(_) => add(&["I'll have {thing}, please.", "{thing}, if there's any left.", "The usual. {thing}."]),
        Topic::Price(..) => add(&["{price} for that.", "That's {price}, and I'm robbing myself.", "Call it {price}."]),
        Topic::Barter => add(&["I'm no shop, but let's see.", "What have you got?", "Depends what you'd want for it.", "I've a few things I could part with."]),
        Topic::Empty => add(&["I've nothing on me. I might buy, though.", "Empty pockets. What have you got?", "Nothing to sell. Show me yours."]),
        Topic::Sell => add(&["Have a look. Everything's as good as it looks.", "What can I get you?", "Fresh today.", "See anything you like?"]),
        Topic::Closed => add(&["We're shut. Come back in the morning.", "I'm locking up.", "Sorry, that's it for today."]),
        Topic::Small => {
            add(patter::idle());
            // the ways of one's own people come to mind more often than anybody's cat
            add(patter::folkways(a.culture));
            add(patter::folkways(a.culture));
            if has("curious") { add(&["Do you ever wonder who built the first of it? The very first wall?", "I've been counting. The machines never come on the same day twice."]) }
            if has("superstitious") { add(&["I saw three crows and none of them would look at me.", "Never whistle at the ground. It learns the tune."]) }
            if has("gossip") { add(&["Now, you didn't hear this from me.", "Sit down, you'll want to be sitting."]) }
            if has("bookish") { add(&["I read a whole book about bridges. I cried."]) }
            if has("clever") { add(&["Every town on the map is the same distance from water. Doesn't that bother you?"]) }
        }
        Topic::Joke => add(&["A miner, a priest and a goose walk into the {place}. The goose pays.", "I told {kin} I'd be late. That was Wellday.", "What's grey and can't climb? The new wall.", "Why did the machine cross the road? It was following you.", "My cooking's so bad the flies mended the screen.", "I asked the doctor for something for wind. He gave me a kite.", "Two ghosts at the {place}. One says, is it me or is it dead in here?"]),
        Topic::Dream => add(&["Do you know what I want? {dream}.", "I've only ever wanted {dream}.", "One day. {dream}. You'll see."]),
        Topic::Town => add(&["{town} was better before. Everyone says so. Everyone always did.", "I've never slept a night outside {town}.", "Have you been up to the {place}? You should.", "They say {town} was built over something older."]),
        Topic::Family => add(&["{kin} asks after you.", "{kin} is well. Mostly.", "I worry about {kin}.", "You should come by. {kin} would be glad.", "{kin} has started humming at breakfast. I don't know the tune.", "I see more of my mother in the mirror every year.", "We had words, me and {kin}. We'll have some more tonight.", "{kin} is walking about at night again."]),
        Topic::Alarm => add(&["Inside! Get inside!", "They're here! They're here!", "Run!", "Put out the lights!"]),
        Topic::Pain => add(&["Agh!", "I'm hit!", "It hurts. God, it hurts.", "Help me. Please."]),
        Topic::Yield => add(&["Enough! Enough. I yield.", "Don't. Please. Look, my hands are empty.", "Take it! Take whatever you want!"]),
        Topic::Sorry => add(&["I'm sorry. I didn't mean it.", "That was wrong of me.", "Forgive me?"]),
        Topic::Calm => add(&["Easy. Nobody needs to get hurt.", "Put it down and we'll talk.", "Breathe."]),
        Topic::Comfort => add(&["Come here.", "I know. I know.", "You don't have to say anything.", "It's not your fault, {you}."]),
        Topic::Beg => add(&["Spare a coin?", "Anything at all. I've not eaten.", "God bless you, spare something."]),
        Topic::Pray => add(&["Keep them safe. Keep me honest.", "Let the count be wrong tonight.", "Thank you for the bread, and the wall."]),
        Topic::Halt => add(&["Stop there!", "You! Hands where I can see them!", "Don't make me run."]),
        Topic::Raiders => add(&["Thieves! Thieves in the shops!", "They're at the doors! Get inside!", "Watch! WATCH!", "Not our people. Those are not our people!", "Bar the door! Put the light out!", "They've come over the hill!"]),
        Topic::Shock => add(&["What in the...", "Did you see that?", "No. No, no, no."]),
        Topic::Naked => add(&["You'll catch your death!", "Where are your clothes?", "Oh! I'll just, um. Look over there."]),
        Topic::Blood => add(&["You're bleeding!", "Is that yours?", "Sit down before you fall down."]),
        Topic::Lost => add(&["Have you seen {kin}?", "They can't just be gone."]),
        Topic::Laugh => add(&["Ha!", "Stop, stop, I can't breathe.", "You're terrible."]),
        Topic::Lonely => {
            add(&["Hello? Is anybody there?", "Is there anybody at home?", "Hello!", "Anybody? Anybody at all?"]);
            if has("outgoing") || has("life of the party") { add(&["Oi! Somebody! I'm dying of boredom out here!", "HELLO! Where IS everybody?", "First one to come and talk to me gets a drink!"]) }
            if has("hot-tempered") || has("blunt") { add(&["Oh, come ON! Somebody!", "Is this whole place dead?"]) }
            if has("anxious") { add(&["Where has everybody gone? This isn't funny.", "Please, somebody say something."]) }
        }
        Topic::Mutter => {
            add(&["Just me, then.", "Talking to myself now. Wonderful.", "It's very quiet.", "I could swear there were people here.", "Not a soul."]);
            if has("shy") || has("reserved") { add(&["I should go and find somebody. In a minute.", "What would I even say?"]) }
            if has("gloomy") || has("loner") || has("goth") { add(&["Even I have had enough of me.", "Fine. I admit it. It's too quiet."]) }
        }
        Topic::Answer => add(&["Over here!", "Hold on, I'm coming!", "Who's that?", "I hear you!", "All right, all right. What is it?"]),
        Topic::Hush => add(&["Some of us are enjoying the quiet!", "Keep it down!", "Go and shout at a wall!"]),
        Topic::Space => add(&["Excuse me. Could I get through?", "Give me some room, would you?", "Can everybody just... step back?"]),
        Topic::Leave => {
            add(&["I'm going to get some air.", "I've had enough of people for one day.", "Excuse me. I need a minute."]);
            if has("gloomy") || has("goth") || has("loner") { add(&["Ugh. People.", "I'm leaving. Don't follow me.", "Everybody is so loud."]) }
            if has("blunt") || has("hot-tempered") { add(&["If one more person talks to me I'll scream."]) }
        }
        Topic::Stare => {
            add(&["Can I help you?", "Is there something on my face?", "Do I know you?"]);
            if has("hot-tempered") || has("blunt") { add(&["What are you looking at?", "Take a picture. It'll last longer."]) }
            if has("anxious") || has("shy") { v = vec!["Um. Why are you looking at me?", "Please don't stare."] }
        }
        Topic::Tail => {
            add(&["Are you following me?", "Why are you walking behind me?", "Go on ahead, if you're in a hurry."]);
            if has("hot-tempered") || has("brave") { add(&["Take one more step and find out what happens."]) }
        }
        Topic::Held(1) => add(&["Hang on. Where's the way out?", "Something's not right here.", "This is... where did the door go?", "How do I get out of here?", "I don't like this."]),
        Topic::Held(2) => {
            add(&["I'm locked in. Somebody's locked me in.", "They're keeping me here.", "This isn't a mistake. Somebody did this.", "There's no way out. There's no way out of here."]);
            if has("clever") || has("sceptical") { add(&["No door, no window. Nobody builds that by accident."]) }
        }
        Topic::Held(_) => {
            add(&["Let me out! LET ME OUT!", "No, no, no, no, no.", "I can't breathe in here. I can't breathe!", "I have to get out. I have to get out right now."]);
            if has("steady") || has("disciplined") { v = vec!["All right. All right. Think. There's always a way out.", "Don't panic. Count the walls. Think."] }
        }
        Topic::Tethered(1) => add(&["Hang on. What is this?", "This is a joke. Isn't it?", "Something's not right here.", "I can't... it won't come off.", "I don't like this."]),
        Topic::Tethered(2) => {
            add(&["It's not a joke. Somebody means this.", "They're not going to let me go.", "I can see the way home from here, and I can't get to it.", "It's all right there, and I only get as far as this thing lets me."]);
            if has("clever") || has("sceptical") { add(&["That is not a knot that somebody tied by accident."]) }
        }
        Topic::Tethered(3) => {
            add(&["Get it off me! GET IT OFF!", "No, no, no, no, no.", "Let me go! LET ME GO!", "I have to get loose. I have to get loose right now."]);
            if has("steady") || has("disciplined") { v = vec!["All right. All right. Think. Everything comes undone somewhere.", "Don't pull. Pulling makes it tighter. Think."] }
        }
        Topic::Tethered(_) => {
            add(&["Help! Is anybody there?", "Somebody! Over here!", "Can anybody hear me? HELP!", "Please! Get this off me!"]);
            if a.has_tag("hot-tempered") { add(&["Take this off me or I'll take your arm off!", "I know you can see me! DO SOMETHING!"]) }
        }
        Topic::Shut => add(&["Locked.", "It won't budge.", "Come on. Open!", "No good. It's bolted."]),
        Topic::Plea => {
            add(&["Help! Is anybody there?", "Somebody! I'm shut in here!", "Can anybody hear me? HELP!", "Please! In here!"]);
            if a.has_tag("hot-tempered") { add(&["Open this door or I'll tear it off!", "I can hear you out there! OPEN UP!"]) }
        }
        Topic::Confer => add(&["Keep your voice down. How long have they had you?", "Listen. The two of us could do it together.", "Have you tried the walls? Some of it's loose.", "Do you know who's doing this?", "We're getting out of here. Do you hear me?", "What did they do with your things?"]),
        Topic::Beseech => {
            add(&["Please. Whatever you want, just let me go.", "I won't say a word to anybody. I swear.", "What did I ever do to you?", "There are people waiting for me. Please.", "I can pay you. I can find the money."]);
            if has("hot-tempered") || has("brave") || has("stubborn") { add(&["You're making a mistake. A bad one.", "When I get out of here, you'd better be a long way off."]) }
            if has("sly") || has("clever") { add(&["Let's talk about this like sensible people. What is it you need?"]) }
        }
        Topic::Freed => add(&["I'm out. I'm out!", "Oh, thank God. Air.", "Run. Just run.", "Never again. Never, never again."]),
        Topic::Whoses => add(&["Hello? Is there somebody in there?", "Who's that? Where are you?", "Hold on! I can hear you!"]),
        Topic::Safe => add(&["It's all right. I've got you.", "Come on. Quickly. Stay behind me.", "You're out. You're safe now."]),
        Topic::Hold => add(&["Stand back from the wall!", "There's no door. I'll have to break it.", "Hang on, I'm coming through!"]),
        Topic::Fetching => add(&["I can't shift it! I'll get help!", "Stay there. I'm going for the watch!", "Don't give up. I'll be back with somebody."]),
        Topic::Collared(b) => match b {
            Bearing::Stunned => add(&["What... what is this? What have you put on me?", "Is this a joke?", "Get it off. Get it OFF."]),
            Bearing::Meek => add(&["All right. I'm coming. Don't pull.", "Where are we going?", "I'm keeping up. I'm keeping up.", "Please don't hurt me."]),
            Bearing::Stiff => add(&["I can walk by myself.", "People are looking.", "You'll answer for this.", "I hope you're proud of yourself."]),
            Bearing::Balk => add(&["No.", "I'm not taking another step.", "Drag me, then.", "You'll have to try harder than that."]),
            Bearing::Haul => add(&["Let GO of it!", "Come here, then! Come HERE!", "I'll have that chain out of your hand!"]),
            Bearing::Plead => add(&["Please take it off. Please.", "I'll go where you like. Just take it off.", "It's cold. It hurts. Please."]),
            Bearing::Bolt => add(&["Get away from me!", "Help! Somebody!"]),
            Bearing::Drop => add(&["I'm staying here.", "I can't. I can't any more.", "Leave me alone."]),
            Bearing::Jest => add(&["Very funny. Are you going to give me a biscuit?", "I've had worse necklaces.", "You do know you look ridiculous?"]),
        },
        Topic::Loosed(0) => add(&["Stay away from me!", "Don't touch me. Don't you touch me!"]),
        Topic::Loosed(1) => add(&["You put that near me again and I'll break your arm.", "What is WRONG with you?", "Everybody is going to hear about this."]),
        Topic::Loosed(_) => add(&["You're lucky I like you.", "Never do that again. I mean it.", "Next time, ask."]),
        Topic::Adrift => add(&["Where... where am I?", "I was just... How did I get here?", "Everything's spinning.", "What time is it? What DAY is it?", "This isn't where I was."]),
        // (these say it in their own words: `line`, `life/say.rs`)
        Topic::Report(_) | Topic::Arms(..) | Topic::Droid(..) | Topic::Fast(_) | Topic::Hatched(_) => {}
        Topic::Coming => add(&["Show me where.", "Stay behind me. Where was this?", "Right. We're on our way.", "Slow down. Who did what?"]),
        Topic::NoAnswer => add(&["Nobody's picking up.", "Come on, answer. Answer!", "Nobody there. I'll have to go myself."]),
        Topic::WhereWatch => add(&["Have you seen the watch?", "Which way's the watch house?", "I need a guard. Quickly!"]),
        Topic::Bell => add(&["To arms! Everybody inside!", "They're coming! Ring it! Ring it!"]),
        Topic::Where(..) => add(&["If you want {what}, there's {place}, {way}.", "Do you know {place}? It's {way}. Best {what} I know of.", "{place}, that's the place for {what}. It's {way}."]),
        Topic::Avoid(_) => add(&["Keep away from {way}. I mean it.", "I wouldn't go {way}, if I were you.", "Something happened to me, {way}. Don't go there."]),
        Topic::Noted(false) => add(&["Is there? I'll try it.", "I'll remember that.", "I must have walked past it a dozen times.", "That's good to know.", "Is it any good? I'll go and see."]),
        Topic::Noted(true) => add(&["I'll keep away, then.", "Why, what happened there?", "I never liked the look of it.", "Thank you for telling me."]),
        Topic::Nobody => add(&["Nobody in.", "Shut. Of course it is.", "I came all this way."]),
        Topic::Shutting(0) => add(&["Last orders, please.", "We shut in a few minutes.", "Finish up, if you would.", "Ten minutes, everybody."]),
        Topic::Shutting(1) => {
            add(&["We're closing.", "That's it for today. Mind the step.", "I'm locking up. Off you go.", "Time. Home with you."]);
            if has("kind") || has("gentle") { add(&["I'm sorry, love. I've to lock up now.", "Come back tomorrow, there's a dear."]) }
        }
        Topic::Shutting(2) => add(&["I said we're shut. Out, please.", "The door is behind you.", "Do you live here? No. Then go home."]),
        Topic::Shutting(_) => add(&["Out. Now. Or I fetch the watch.", "I'll not say it again. Out!", "You've had your chance to walk."]),
        Topic::TooLate(_) => add(&["Shut. {hours}, it says.", "Too late. {hours}.", "It says {hours}. Well, there's always tomorrow.", "{hours}. I might have known."]),
        Topic::WhoIsThere => add(&["Who's in there? Come out where I can see you.", "You! What are you doing in here?", "The watch. Hands where I can see them."]),
        Topic::Ajar => add(&["Not locked. Somebody was in a hurry.", "Hello? Watch! No? Nobody.", "Left open again. I'll have a word in the morning."]),
        Topic::InLine => add(&["Is it always like this?", "They say it's worth it.", "I've been here since ten.", "Who's playing tonight?", "If they let him in and not me, I'm going home.", "My feet have gone."]),
        Topic::SeeHome => add(&["Come on. I'll walk you home.", "You're not going by yourself. Not at this hour.", "Lean on me. Which way is it?", "I'm going that way anyway."]),
        Topic::GoodNight => add(&["Good night, {you}.", "In you go. Sleep well.", "Drink some water.", "Thanks for walking with me.", "Until tomorrow."]),
        Topic::Dress(0) => {
            add(&["Forget something?", "Lost a bet, did you?", "Mind the draught!", "That's a brave choice of hat.", "Is it washing day already?", "The bed's the other way!"]);
            if warm > 0.3 { add(&["{you}! What on earth?", "Oh, {you}. Not again."]) }
        }
        Topic::Dress(2) => {
            add(&["Is that what you came in?", "You might have changed for it.", "There's a time and a place for that apron.", "Nobody told you what day it is?"]);
            if warm > 0.3 { add(&["Oh, {you}. You came straight from work, didn't you?"]) }
        }
        Topic::Dress(3) => {
            add(&["Where's the wedding?", "Mind you don't get any of us on that.", "Somebody's done well.", "Dressed for the theatre, and here we are.", "What does a coat like that cost, I wonder?"]);
            if warm > 0.3 { add(&["Look at you, {you}! What's the occasion?"]) }
        }
        Topic::Dress(_) => add(&["Did you sleep in a ditch?", "Good grief. The baths are that way.", "You might have been rained on and rolled in it.", "Somebody's had a day.", "Stand downwind, would you?"]),
        Topic::Decent => {
            add(&["Cover yourself!", "There are people about.", "Go home and get dressed.", "Have you no shame at all?"]);
            if has("kind") { add(&["Let's get you indoors, shall we?", "You'll want something round your shoulders."]) }
        }
        Topic::LendMe => add(&["Could I... your coat. Please. Don't ask.", "Lend me your coat? Only as far as home.", "Please. Anything. A scarf.", "I need something to put on. Quickly."]),
        Topic::TakeMyCoat => add(&["Here. Put this on.", "Take my coat. No, take it.", "Come here. You're blue.", "Bring it back when you can."]),
        Topic::NoCoat => add(&["It's the only one I've got.", "I'm cold myself. Sorry.", "Ask somebody who knows you."]),
        Topic::Brazen => add(&["Never seen a pair of knees?", "Take a good look, it's free.", "I'm comfortable. Are you?", "What? It's a warm evening."]),
        Topic::Officer => add(&["Officer.", "Evening, constable.", "Nothing going on here, officer.", "Good to see one of you about, for once."]),
        Topic::NotYours => add(&["I know everybody who wears that. I don't know you.", "Where did you get that uniform?", "That belongs to one of ours. Take it off."]),
        Topic::NotLikeThat(s) => v.push(s),
        Topic::Feast(..) => add(&["It's {feast}! {says}", "Haven't you heard? {feast}. {says}", "{says} That's {feast} for you."]),
        Topic::Sight(_, w) if w.is_empty() => add(&["Look. {What}.", "Do you see that? {What}.", "There. {What}.", "Well, I'll be. {What}.", "Hold on. {What}.", "Would you look at that. {What}."]),
        Topic::Sight(..) => add(&["There's {what}, {way}. I stood in front of it.", "I saw something, {way}. {What}.", "{What}, {way}. Don't tell everybody.", "You go out that way, don't you? {What}, {way}."]),
        Topic::Beast(_, 0) => add(&["{Beast}! There's {a_beast}!", "Get back. {A_beast}. Get back from it.", "Don't run. {A_beast}, there. Don't run.", "{A_beast}! Get the children in!", "There. By there. {A_beast}."]),
        Topic::Beast(_, 1) => add(&["Look. {A_beast}.", "There's {a_beast} again.", "Would you look at that. {A_beast}.", "Shh. {A_beast}, over there."]),
        Topic::Beast(..) => add(&["Out of it! Go on! Out!", "That's my dinner you're standing in!", "Hoi! Get out of there!", "Not again. Not the whole row. Hoi!", "Go on! Hup! Off with you!"]),
        Topic::Found(_) => add(&["There it is.", "Still here, then. Mine now.", "Somebody will miss this. Not me."]),
        Topic::Gone => add(&["It was right here.", "Somebody's had it.", "I'm sure I saw it here."]),
        Topic::Burst(f, worst) => match (*f, *worst) {
            ("joy", true) => add(&["YES! Yes, yes, YES!", "Ha HA! I can't believe it!", "This is the best day of my life!", "Woooo!"]),
            ("joy", _) => add(&["Oh, this is lovely.", "I could dance!", "Ha! Did you see that?", "What a day."]),
            ("love", _) => add(&["Oh, {love}...", "I'm hopeless. Completely hopeless.", "Did they look at me? They looked at me."]),
            ("pride", _) => add(&["I did that. Me.", "Not bad, if I say so myself.", "And they said it couldn't be done."]),
            ("sadness", true) => add(&["Why? Why does it always...", "I can't. I can't do this any more.", "Leave me. Just leave me here."]),
            ("sadness", _) => add(&["What's the point.", "It's fine. I'm fine."]),
            ("grief", true) => add(&["No! No, no, bring them back!", "It should have been me!", "Why them? WHY?"]),
            ("grief", _) => add(&["I miss you so much.", "I still set two cups out."]),
            ("anger", true) => add(&["AAARGH!", "I'll KILL them! I will!", "Enough! ENOUGH!", "Every time! Every single TIME!"]),
            ("anger", _) => add(&["Unbelievable.", "Of all the stupid...", "I'm counting to ten. One. Two."]),
            ("fear", true) => add(&["Stay away! Stay AWAY from me!", "It's coming. It's coming, it's coming.", "Please, please, please."]),
            ("fear", _) => add(&["What was that?", "I don't like this. I don't like this at all.", "Somebody's there."]),
            ("disgust", _) => add(&["Ugh! What IS that?", "Oh, that's foul.", "Get it away from me."]),
            ("surprise", _) => add(&["Oh!", "What the...!", "Good grief!"]),
            ("shame", _) => add(&["Don't look at me.", "I want the ground to swallow me.", "Oh, no. Oh, no, no."]),
            ("pain", _) => add(&["It hurts!", "Ahh! Ah..."]),
            ("boredom", _) => add(&["I'm so BORED.", "Is it always like this?", "Somebody do something."]),
            _ => add(&["Hm."]),
        },
        Topic::Room(0) => add(&["Do you mind?", "A little room, if it's all the same to you.", "You're standing on top of me.", "There's a whole street, you know."]),
        Topic::Room(1) => {
            add(&["Back off.", "That's close enough.", "What do you think you're doing?", "Keep your distance."]);
            if has("shy") || has("anxious") { v = vec!["Please. Please don't stand so close.", "Could you... not."] }
        }
        Topic::Room(_) => add(&["Get away from me!", "Keep your hands to yourself!", "Don't you come near me.", "What is the matter with you?"]),
        Topic::Touched(true, true) => {
            add(&["Oh. Thank you. I needed that.", "Come here, you.", "Don't let go just yet.", "You're warm."]);
            if a.mood.sadness.max(a.mood.grief) > 0.35 { v = vec!["I'm sorry. I'm getting your collar wet.", "I'm all right. No, I'm not. Stay a minute."] }
        }
        Topic::Touched(true, false) => {
            add(&["Whoa. No.", "What are you doing?", "I don't do that. Not with people I don't know.", "Hands to yourself, please."]);
            if has("goth") || has("gloomy") || has("loner") { add(&["Ew. No.", "Do I look like I hug?"]) }
            if has("shy") || has("anxious") { v = vec!["Um. Please don't.", "I'd rather you didn't."] }
        }
        Topic::Touched(false, true) => add(&["Thank you.", "That's kind.", "I'm all right. Really.", "Mm. Thanks."]),
        Topic::Touched(false, false) => add(&["Don't touch me.", "Do you mind?", "My arm's fine where it was."]),
        Topic::Greet => {}
        Topic::Outside => add(patter::at_last()),
    }
    if warm < -0.3 && matches!(t, Topic::Work | Topic::Weather | Topic::Small | Topic::Town) {
        v = vec!["What do you want?", "I've nothing to say to you.", "Hm.", "Is there something you need?"];
    }
    v
}

impl Society {
    /// The same, but not what somebody within earshot has only just said.
    pub fn small_talk(&mut self, a: Id, b: Id, t: &Topic, r: &mut Rng) -> String {
        let sum = |l: &str| l.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, c| (h ^ c as u64).wrapping_mul(0x100_0000_01b3));
        let mut l = line(self, a, b, t, r);
        for _ in 0..if matches!(t, Topic::Arms(..)) { 12 } else { 5 } {
            if !self.said.contains(&sum(&l)) {
                break;
            }
            l = line(self, a, b, t, r);
        }
        self.said.push_back(sum(&l));
        if self.said.len() > 60 {
            self.said.pop_front();
        }
        if let Topic::Arms(k, x) = t {
            self.take_in(a, b, *k, x);
        }
        self.heed_droid(a, b, t, &l);
        l
    }
}

/// One line from `a` to `b`.
pub fn line(s: &Society, a: Id, b: Id, t: &Topic, r: &mut Rng) -> String {
    if let Topic::Hatched(k) = t {
        return super::nest::words::of_them(s, a, *k, r);
    }
    if let Topic::Fast(k) = t {
        // (whoever something has hold of says what is so, whoever they are)
        return tone(super::fast::line(s, a, b, *k, r), s.p(a), r);
    }
    // those who were made have words of their own for most things, and so have people for them
    if let Some(l) = clockwork::line(s, a, b, t, r) {
        return if s.p(a).made() { l } else { tone(l, s.p(a), r) };
    }
    // whoever has never been out talks of what there is to talk of
    if s.p(a).elder && s.p(a).age(&s.clock) >= 13.0 && matches!(t, Topic::Small | Topic::Dream | Topic::Town | Topic::Work | Topic::Joke | Topic::Mutter) && r.chance(0.85) {
        let l = if s.p(b).elder || b == 0 || r.chance(0.5) { patter::house_talk() } else { patter::from_outside() };
        return r.pick(l).to_string();
    }
    if matches!(t, Topic::Small | Topic::Comfort | Topic::Dream) && !s.p(a).elder && !s.p(a).made() {
        // every people has its own way of putting things
        if let Some(l) = s.land.history.lore.peoples.iter().find(|l| l.culture == s.p(a).culture && !l.sayings.is_empty()) {
            if r.chance(0.2) {
                return r.pick(&l.sayings).clone();
            }
        }
    }
    let age = s.p(a).age(&s.clock);
    if age < 4.0 {
        return if matches!(t, Topic::Fear | Topic::Pain | Topic::Alarm | Topic::Shock | Topic::Threat | Topic::Arms(Say::Covered | Say::Again | Say::Numb | Say::Burning | Say::Struck, _)) { "Waaah!".into() } else { r.pick(patter::babble()).to_string() };
    }
    if let Topic::Report(l) = t {
        return l.clone();
    }
    if age < 13.0 {
        let stranger = s.p(a).tie(b).is_none_or(|t| t.known < 0.15);
        match t {
            Topic::Greet if stranger && s.p(b).adult(&s.clock) => return r.pick(patter::small_hello()).to_string(),
            Topic::Small | Topic::Work | Topic::Town if r.chance(0.8) => return patter::come_out_with(s.p(a).elder, r).to_string(),
            Topic::Held(_) | Topic::Tethered(_) | Topic::Plea | Topic::Beseech | Topic::Lonely | Topic::Adrift => return r.pick(&["Mum? Dad? Where are you?", "I want to go home!", "Hello? Please, I'm in here!", "I'm not crying. I'm not."]).to_string(),
            _ => {}
        }
    }
    if *t == Topic::Town && !s.p(a).made() && s.p(a).tie(b).is_none_or(|t| t.like > -0.3) && r.chance(0.7) {
        if let Some(l) = patter::abroad(s, a, b, r) {
            return tone(l, s.p(a), r);
        }
    }
    let me = s.p(a);
    let you = s.p(b);
    let tie = me.tie(b);
    let warm = tie.map_or(0.0, |t| t.like);
    let known = tie.map_or(0.0, |t| t.known);
    // about weapons everybody speaks for themselves; and so does whoever has just been hurt with one
    let arms = match t { Topic::Arms(k, x) => Some(say::said(s, a, b, *k, x, r)), Topic::Pain => say::cry(s, a, b, r), _ => None };
    let l: Vec<&'static str> = if arms.is_some() {
        vec![]
    } else if *t == Topic::Greet && me.elder && warm > -0.35 {
        if you.elder { patter::house_hello() } else if known < 0.15 { patter::from_outside() } else { &["{you}. You stayed.", "There you are, {you}. The chair is still warm.", "Swept, {you}? No. How would you be. Come in."] }.to_vec()
    } else if *t == Topic::Greet {
        if warm < -0.35 { vec!["Oh. You.", "What do you want?", "Not today, {you}."] } else if known < 0.08 { vec!["Hello. I don't think we've met.", "Can I help you?", "You're not from {town}, are you?"] } else { greeting(me.culture, s.clock.hour()).to_vec() }
    } else {
        pool(t, me, warm)
    };
    let mut o = arms.unwrap_or_else(|| if l.is_empty() { "...".to_string() } else { r.pick(&l).to_string() });
    if !o.contains('{') {
        return tone(o, me, r);
    }
    let name = if known > 0.08 || b == PLAYER && known > 0.0 { you.given.clone() } else { ["friend", "stranger", "you"][r.below(3)].to_string() };
    let town = &s.land.history.places[me.says_from(&s.people) as usize];
    let place = {
        let v: Vec<&String> = s.towns[me.town as usize].uses.get(super::mind::Goal::Drinkup as usize).into_iter().flatten().filter_map(|l| s.lots.get(&(me.town, *l))).map(|f| &f.name).collect();
        if v.is_empty() { "square".to_string() } else { r.pick(&v).trim_start_matches("The ").to_string() }
    };
    let kin = me.ties.iter().filter(|t| matches!(t.kin, Kin::Spouse | Kin::Child | Kin::Parent | Kin::Sibling) && t.who != b && t.who > 1).map(|t| s.p(t.who)).find(|p| p.alive());
    let kin = kin.map_or("my cousin".to_string(), |p| p.given.clone());
    let love = me.ties.iter().max_by(|a, b| a.love.total_cmp(&b.love)).filter(|t| t.love > 0.2 && t.who > 1).map_or("someone".into(), |t| s.p(t.who).given.clone());
    let need = {
        let n = me.need;
        if n.sleep < 0.4 { "I could sleep on a fence." } else if n.food < 0.4 { "I haven't eaten since yesterday." } else if n.company < 0.4 { "It's good to talk. I don't, much." } else if n.fun < 0.4 { "I need a night out." } else { "I need a holiday." }
    };
    if o.contains("{tale}") {
        if let Topic::Tale(m) = t {
            let mut q = s.tell_as(m, a);
            // a sentence dropped into the middle of another
            if !matches!(m.act, Deed::Wonder) && q.starts_with("the ") || q.starts_with("The ") {
                q = q[..1].to_lowercase() + &q[1..];
            }
            let q = q.trim_end_matches('.').to_string();
            let from = if m.from > 1 { s.p(m.from).given.clone() } else { "someone".into() };
            o = o.replace("{tale}", &q).replace("{from}", &from);
        }
    }
    if let Topic::Order(x) = t {
        o = o.replace("{thing}", x);
    }
    if let Topic::Where(x, what, way) = t {
        o = o.replace("{place}", x).replace("{what}", what).replace("{way}", way);
    }
    if let Topic::Sight(n, way) = t {
        let up = n.chars().next().map(|c| c.to_uppercase().collect::<String>() + &n[c.len_utf8()..]).unwrap_or_default();
        o = o.replace("{What}", &up).replace("{what}", n).replace("{way}", way);
    }
    if let Topic::Beast(n, _) = t {
        let one = item::some(1, n);
        let up = |w: &str| w.chars().next().map(|c| c.to_uppercase().collect::<String>() + &w[c.len_utf8()..]).unwrap_or_default();
        o = o.replace("{Beast}", &up(n)).replace("{a_beast}", &one).replace("{A_beast}", &up(&one));
    }
    if let Topic::Avoid(way) = t {
        o = o.replace("{way}", way);
    }
    if let Topic::TooLate(h) = t {
        o = o.replace("{hours}", h);
    }
    if let Topic::Feast(n, says) = t {
        o = o.replace("{feast}", n).replace("{says}", says);
    }
    if let Topic::Price(_, p) = t {
        o = o.replace("{price}", &format!("{:.0} coins", p.ceil()));
    }
    let o = o
        .replace("{you}", &name)
        .replace("{me}", &me.given)
        .replace("{role}", me.role.title())
        .replace("{place}", &place)
        .replace("{town}", &town.name)
        .replace("{dream}", &me.dream)
        .replace("{kin}", &kin)
        .replace("{love}", &love)
        .replace("{need}", need)
        .replace("{sky}", sky(s, r));
    tone(o, me, r)
}

pub(super) fn sky(s: &Society, r: &mut Rng) -> &'static str {
    let v: Lines = if s.choke > 0.35 {
        &["Mouth shut, eyes half shut. That's all there is to do about it.", "It gets into the bread.", "You can taste the hills in it.", "My uncle walked out into one of these. He may be walking yet."]
    } else if s.rain > 0.5 {
        &["Rain like that gets into the walls.", "I've never seen it come down so hard.", "The gutters are singing.", "I saw a hen go past. Floating."]
    } else if s.rain > 0.08 {
        &["It's only a bit of wet.", "Good for the fields, they say.", "Soft weather.", "Not enough to stay in for, too much to go out in."]
    } else if s.cold > 0.65 {
        &["You can hear the frost.", "Cold enough to crack a cup.", "My breath's freezing to my scarf.", "The pump's solid again."]
    } else if s.cold < 0.2 {
        &["Too hot to think.", "Even the flies are lying down.", "You could fry an egg on that step. Somebody has.", "The tar's gone soft."]
    } else if s.clock.is_night() {
        &["Clear night. You can see the old lights.", "Quiet out.", "That star wasn't there last month.", "Good night for it, whatever it is."]
    } else {
        match (s.clock.season() + 0.5) as usize % 4 {
            0 => &["Lovely day.", "You can smell things growing.", "Everything's out at once this year.", "First day without a coat."],
            1 => &["Lovely day.", "You couldn't ask for better.", "Not a cloud. It makes me nervous.", "It'll be light till ten."],
            2 => &["There's a nip in it.", "The leaves went all in one night.", "Good apple weather.", "You can feel the year turning over."],
            _ => &["Bright, for the time of year.", "It gets dark so early. You forget, every year.", "The sun's only for show today.", "Snow on the way. I can taste it."],
        }
    };
    v[r.below(v.len())]
}

/// The same words in a different mouth.
pub(super) fn tone(o: String, p: &Person, r: &mut Rng) -> String {
    if p.made() {
        return clockwork::voice(o, p, r);
    }
    let mut o = o;
    if p.body.drunk > 0.45 {
        o = o.replace("st", "sht").replace(". ", "... ");
    }
    // what current does to a jaw, and cold
    let teeth = (p.body.shock * 1.4).max(p.body.chill).min(1.0);
    if (p.mood.fear > 0.6 || p.has_tag("shy")) && teeth < 0.25 && r.chance(0.35) {
        if let Some(c) = o.chars().next().filter(|c| c.is_alphabetic()) {
            o = format!("{c}-{}", c.to_lowercase().collect::<String>() + &o[c.len_utf8()..]);
        }
    }
    if p.mood.anger > 0.6 && o.ends_with('.') {
        o.pop();
        o.push('!');
    }
    // sentences begin with capitals, whatever was dropped into them
    let mut out = String::with_capacity(o.len());
    let mut start = true;
    let v: Vec<char> = o.chars().collect();
    for (i, c) in v.iter().copied().enumerate() {
        if start && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            start = false;
        } else {
            out.push(c);
            // (what trails off goes on where it was, and "CALM.b" is a name)
            let next = v.get(i + 1).copied();
            let ends = matches!(c, '!' | '?') || c == '.' && next != Some('.') && (i == 0 || v[i - 1] != '.');
            start = ends && !next.is_some_and(|n| n.is_alphanumeric()) || start && !c.is_alphanumeric();
        }
    }
    // with a bell in both ears one cannot hear how loud one is
    if p.body.ring > 0.4 && r.chance(p.body.ring) {
        out = out.to_uppercase();
    }
    // the breath has gone: a word at a time
    if p.body.wind < 0.25 && out.contains(' ') {
        out = say::gasp(&out, r);
    }
    if teeth > 0.25 {
        out = say::chatter(&out, teeth, r);
    }
    out
}

/// What two people would talk about just now.
pub fn topic(s: &Society, a: Id, b: Id, r: &mut Rng) -> Topic {
    if let Some(t) = clockwork::topic(s, a, b, r) {
        return t;
    }
    let (x, y) = (s.p(a), s.p(b));
    let t = x.tie(b).copied().unwrap_or(Tie::new(b, 0.0));
    if y.mood.grief > 0.4 && t.like > 0.2 && r.chance(0.5) {
        return Topic::Comfort;
    }
    let minors = !x.adult(&s.clock) || !y.adult(&s.clock);
    let flirt = !minors && folk::drawn_to(x, y) && !folk::akin(x, y) && t.love > 0.25;
    let now = s.clock.t;
    // (not one's own shame, nor what one dreams of: that comes up in its own way)
    let own = |m: &&Memory| m.by == a && (m.act == Deed::Nightmare || m.act.weigh().0 < -0.1);
    let tale = x.memory.iter().filter(|m| !own(m) && m.by != b && m.act.weigh().1 >= 0.2 && m.vivid(now) > 0.12 && !y.memory.iter().any(|o| o.act == m.act && o.by == m.by && o.to == m.to)).max_by(|p, q| p.vivid(now).total_cmp(&q.vivid(now)));
    let mut w = vec![
        (Topic::Weather, 0.7),
        (Topic::Work, 0.9),
        (Topic::Feeling, 0.3 + x.mood.top().1 * 1.6 * (0.4 + t.trust.max(0.0))),
        (Topic::Small, 1.2),
        (Topic::Joke, if x.has_tag("joker") { 1.6 } else { 0.3 }),
        (Topic::Dream, 0.25 * (1.0 + t.known)),
        (Topic::Town, 0.5),
        (Topic::Family, 0.5 * t.known),
        (Topic::Compliment, 0.35 * t.like.max(0.0) + 0.05),
        (Topic::Insult, if t.like < -0.3 { 1.4 } else { 0.0 }),
        (Topic::Flirt, if flirt { 2.2 * t.love } else { 0.0 }),
        (Topic::Hunger, if x.need.food < 0.35 { 1.2 } else { 0.0 }),
        (Topic::Need, if x.need.sleep < 0.4 { 0.9 } else { 0.1 }),
    ];
    // (what goes about with a man's face on)
    if x.memory.iter().any(|m| matches!(m.act, Deed::Snatched | Deed::Unmasked | Deed::Watched) && now - m.when < 24.0 * crate::time::DAY) && !x.hatched() { w.push((Topic::Hatched(2), 0.9)); }
    if let Some(m) = tale {
        if r.chance(0.45 + if x.has_tag("gossip") { 0.3 } else { 0.0 }) {
            return Topic::Tale(m.clone());
        }
    }
    if let Some(f) = s.feast(x.town).filter(|_| r.chance(0.18)) {
        return Topic::Feast(f.name, f.says);
    }
    w.extend(say::on_mind(s, a, b).into_iter().map(|(k, t)| (t, k)));
    let k: Vec<f32> = w.iter().map(|x| x.1).collect();
    let t = w[r.weighted(&k)].0.clone();
    // (and now and then it is one of those who were made, as often as that would come up among the rest. But it is thrown for with other
    // dice: whatever else two people would have talked of, they talk of)
    let tin = clockwork::on_mind(s, a, b);
    let v: Vec<f32> = tin.iter().map(|x| x.0).collect();
    let (of, all) = (v.iter().sum::<f32>(), k.iter().sum::<f32>());
    let mut dice = r.clone().fork("made");
    if dice.chance(of / (of + all).max(0.01)) { tin[dice.weighted(&v)].1.clone() } else { t }
}

/// A small thing to say back.
pub fn reply(s: &Society, a: Id, b: Id, to: &Topic, r: &mut Rng) -> Topic {
    if let Some(t) = clockwork::reply(s, a, b, to, r) {
        return t;
    }
    let like = s.p(a).tie(b).map_or(0.0, |t| t.like);
    match to {
        Topic::Greet => Topic::Greet,
        Topic::Bye => Topic::Bye,
        Topic::Joke if like > -0.2 => Topic::Laugh,
        Topic::Compliment => Topic::Thanks,
        Topic::Where(..) | Topic::Sight(..) => Topic::Noted(false),
        Topic::Avoid(_) => Topic::Noted(true),
        Topic::Insult => if like < -0.1 || s.p(a).has_tag("hot-tempered") { Topic::Insult } else { Topic::Refuse },
        Topic::Flirt => if s.p(a).tie(b).is_some_and(|t| t.love > 0.2) { Topic::Flirt } else { Topic::Refuse },
        Topic::Arms(k, x) => say::answer(s, a, b, *k, x, r).unwrap_or_else(|| topic(s, a, b, r)),
        // told that it was done to them, and not only that it was done
        Topic::Tale(m) if m.to == b && m.act.weigh().0 < -0.3 && m.by != a => Topic::Arms(Say::Console, String::new()),
        Topic::Tale(m) if m.feel < -0.6 => if r.chance(0.6) { Topic::Shock } else { Topic::Feeling },
        Topic::Feeling if s.p(b).mood.sadness > 0.35 || s.p(b).mood.grief > 0.3 => Topic::Comfort,
        _ => topic(s, a, b, r),
    }
}

// ------------------------------------------------------------- talking with the player

/// Something the player can say.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    pub ask: Ask,
    pub text: String,
    /// skill it leans on and the odds, when it can fail
    pub check: Option<(Skill, f32)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ask {
    Name, Work, Town, News, Rumour, Trade, Gift, Compliment, Flirt, Marry, Part, Joke, Insult, Threaten, Calm, Apologise, Join, Leave, Heal, Wares, Machines, Rest, Job, Pay, Date, Child, Feelings, Tithe, Hire, Bye,
    /// something for the common yard; what is going up, and why; and what there is out there
    Stores, Building, Beyond,
    /// what they ride, for a day
    Borrow,
    /// what is told of the place, and how it stands with those round about
    Past, Neighbours,
    // ---- weapons, and what they leave behind
    /// put one's own away
    Stow,
    /// what happened to their arm; and to sit with them a while
    Mark,
    Sit,
    /// what is that they carry; do they know what this is; what should one know
    Carry,
    Show,
    Advice,
    /// one in particular: theirs, the best on the shelf, for less, and done
    PartWith,
    Best,
    Haggle,
    Deal,
    // ---- to one of those who were made (`coax`): what it is, whose, what was before, does it hurt, what it wants
    Make,
    Whose,
    Before,
    Hurts,
    Want,
    /// put it down again, or let it out of the bag
    Set,
    /// what would make it come along: somebody to answer for it; it is not safe here; it is not an order; it will be brought back
    Vouch,
    Danger,
    NoOrder,
    Return,
    /// it is to be mended, or to have the part that it has not got; there is one in the bag
    Mend,
    Fit,
    /// the switch, and what goes with being on
    Off,
    Wake,
    Quiet,
    /// its papers; what is asked for it; and done
    Free,
    Cost,
    Buy,
    // ---- and to those who have one, or see them go by
    SellOne,
    Theirs,
    Androids,
    /// and, when they have said what they make of them: that there is somebody in there; or that there is not
    Defend,
    Decry,
    /// whoever, or whatever, one has in one's hands: who is this, and whose was this; and here, have it back (`shown`)
    Face,
    WhoseWas,
    GiveBack,
    /// and to one of the watch, about one's own that they have in there: what it costs; and what it is really like (`custody`)
    Bail,
    Plead,
    /// to whoever hangs in the scrap works, or works there, or stands behind one of its counters (`mill::ask`)
    Mill(super::mill::ask::Say),
    /// of whoever is in something that runs on a head: what it can do, by its number among the options of its make (`doing::to_be_had_of`)
    Does(u8),
}

/// The words of it, and a space between each and the next, and at either end.
pub(super) fn bare(t: &str) -> String {
    format!(" {} ", t.to_lowercase().chars().map(|c| if c.is_alphanumeric() || c == '\'' { c } else { ' ' }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" "))
}
/// What somebody plainly means, when they put it in their own words. (What is only ever said to those who were made is in `coax`.)
pub fn meant(t: &str) -> Option<Ask> {
    let t = bare(t);
    let has = |v: &[&str]| v.iter().any(|w| t.contains(&format!(" {w} ")));
    Some(match () {
        _ if has(&["bye", "goodbye", "farewell", "see you", "i must go", "i have to go"]) => Ask::Bye,
        _ if has(&["put it away", "putting it away", "put this away", "putting this away", "holster it", "look it's away"]) => Ask::Stow,
        _ if t == " done " || has(&["it's a deal", "deal", "i'll take it"]) => Ask::Deal,
        _ if has(&["i'll give you", "would you take", "that's too much", "too dear", "come down a bit"]) => Ask::Haggle,
        _ if has(&["your best", "your finest", "best you have", "something special"]) => Ask::Best,
        _ if has(&["part with", "sell me your", "sell me that", "sell that", "sell your", "buy your", "buy that"]) => Ask::PartWith,
        _ if has(&["happened to your", "that scar", "that mark", "those marks", "your scar", "your scars", "did that to you", "did this to you", "who hurt you"]) => Ask::Mark,
        _ if has(&["sit with you", "stay with you", "keep you company", "you're safe now"]) => Ask::Sit,
        _ if has(&["know what this is", "what is this thing", "what's this thing", "seen one of these"]) => Ask::Show,
        _ if has(&["about weapons", "about guns", "about swords", "how to shoot", "how to fight", "how do i shoot"]) => Ask::Advice,
        _ if has(&["what do you sell", "your wares", "for sale", "show me what you have", "shop"]) => Ask::Wares,
        _ if has(&["borrow", "lend me"]) && has(&["bicycle", "cart", "coach", "boat"]) => Ask::Borrow,
        _ if has(&["trade", "buy", "sell", "barter"]) => Ask::Trade,
        _ if has(&["heal me", "i'm hurt", "i am hurt", "doctor", "bandage", "stitch me"]) => Ask::Heal,
        _ if has(&["a room", "a bed", "the night", "somewhere to sleep"]) => Ask::Rest,
        _ if has(&["what i owe", "my tithe", "my taxes", "pay my"]) => Ask::Tithe,
        _ if has(&["calm down", "easy", "put it down", "nobody has to get hurt", "don't shoot", "wait"]) => Ask::Calm,
        _ if has(&["sorry", "apologise", "apologize", "forgive me"]) => Ask::Apologise,
        _ if has(&["marry me", "be my wife", "be my husband"]) => Ask::Marry,
        _ if has(&["come with me", "join me", "follow me", "travel with me"]) => Ask::Join,
        _ if has(&["go home", "stay here", "part ways"]) => Ask::Leave,
        _ if has(&["work here", "a job", "hiring", "need a hand", "need help"]) => Ask::Job,
        _ if has(&["who are you", "your name", "what are you called"]) => Ask::Name,
        _ if has(&["what do you do", "your work", "your trade", "your job"]) => Ask::Work,
        _ if has(&["for the yard", "building materials", "some timber", "some stone", "for the town", "for the village", "stores"]) => Ask::Stores,
        _ if has(&["what are you building", "going up", "the building", "the site", "the new house"]) => Ask::Building,
        _ if has(&["out there", "beyond", "explored", "what did you find", "your travels", "the map"]) => Ask::Beyond,
        _ if has(&["news", "what's new", "what happened"]) => Ask::News,
        _ if has(&["the old days", "a story", "the history", "founded", "a legend", "the past", "long ago"]) => Ask::Past,
        _ if has(&["neighbours", "neighbors", "the next town", "the other towns", "other places"]) => Ask::Neighbours,
        _ if has(&["secret", "rumour", "rumor", "gossip", "rumours", "rumors"]) => Ask::Rumour,
        _ if has(&["machine", "machines", "the husbandry", "taken", "the works"]) => Ask::Machines,
        _ if has(&["how are you", "how do you feel", "are you alright", "are you all right"]) => Ask::Feelings,
        _ if has(&["this place", "this town", "the town", "the village", "the city"]) => Ask::Town,
        _ if has(&["dinner", "a walk", "go out", "the evening with me", "a date"]) => Ask::Date,
        _ if has(&["beautiful", "handsome", "pretty", "lovely", "i like you"]) => Ask::Flirt,
        _ if has(&["well done", "good work", "thank you", "thanks", "you're kind"]) => Ask::Compliment,
        _ if has(&["joke", "a goose", "funny"]) => Ask::Joke,
        _ if has(&["your money", "empty your pockets", "or else", "i'll kill you", "hand it over"]) => Ask::Threaten,
        _ if has(&["idiot", "fool", "stupid", "coward", "liar", "shut up"]) => Ask::Insult,
        // ("what can I do for you" is no present)
        _ if has(&["do for you", "get for you", "anything for you"]) => return None,
        _ if has(&["a gift", "a present", "for you", "brought you"]) => Ask::Gift,
        _ if has(&["your gun", "your rifle", "your pistol", "your revolver", "your sword", "your blade", "your weapon", "your bow", "that you carry", "that you're carrying", "that gun", "that sword", "that rifle"]) => Ask::Carry,
        _ if has(&["your arm", "your leg", "your hand", "your foot", "your neck", "your back", "your eye"]) => Ask::Mark,
        _ => return None,
    })
}

/// How a conversation with the player is going.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Parley {
    pub with: Id,
    pub said: Vec<(bool, String)>,
    pub used: Vec<Ask>,
    /// they were about to use violence when it began
    pub hostile: bool,
    pub calmed: bool,
    pub over: bool,
    /// things the game must now do
    pub acts: Vec<Upshot>,
    /// a language model has been asked, and has not answered yet
    #[serde(default)]
    pub waiting: bool,
    /// what they will say if it never does
    #[serde(default)]
    pub fallback: Option<String>,
    #[serde(default)]
    pub phone: bool,
    /// how many of the lines have been written down with the person (`Stage::jot`)
    #[serde(default)]
    pub kept: usize,
    #[serde(default)]
    pub arms: Carried,
    #[serde(default)]
    pub bargain: Option<Bargain>,
    /// one of those who were made, being talked round; or one that is being bought off somebody
    #[serde(default)]
    pub coax: Coax,
}
/// What there is to see of weapons between the two of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Carried {
    /// the player's: in the hand, or else what hangs on them
    pub yours: Option<Piece>,
    /// it is in the hand; and it is pointed at whoever they are talking to
    pub out: bool,
    pub level: bool,
    /// and the other's
    pub theirs: Option<Piece>,
    /// one of those who were made, who is only a head, in the player's hands; or some other part that was somebody's (`shown`)
    pub head: Id,
    pub part: Option<crate::droid::Limb>,
    /// whoever they are talking to is on a rack, and has come forward for that (`doing`)
    pub forward: bool,
}
/// One in particular that is being haggled over: what is asked for it, and how often it has been tried.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bargain {
    pub piece: Piece,
    pub price: f32,
    pub tried: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Upshot { OpenTrade, /** the scales by the yard: what one has, and what they are short of */ OpenYard(u16), Follow, Unfollow, StandDown, Attack, Healed, Rent(f32), Hired, Wed, Paid(f32), Kiss, Leave, Date, TakenOn, /** what they ride, for a day */ Lend, /** the player's weapon goes back where it hangs */ Stow, /** one has changed hands for so many coins */ Bought(f32), /** whatever has been agreed with one that was made, or about one (`Stage::come_of`) */ Droid(Come) }

fn odds(s: &Society, who: Id, base: f32, k: Skill, lean: f32) -> f32 {
    let t = s.p(who).tie(PLAYER).copied().unwrap_or(Tie::new(PLAYER, 0.0));
    (base + s.p(PLAYER).skill(k) * 0.45 + t.like * 0.3 + t.trust * 0.15 + lean).clamp(0.03, 0.97)
}

impl Parley {
    pub fn open(s: &Society, with: Id, hostile: bool, r: &mut Rng) -> Parley {
        Parley::open_armed(s, with, hostile, Carried::default(), r)
    }
    /// The same between people who have weapons on them: one says something else first to somebody who is pointing a
    /// rifle at one (`Stage::carried`).
    pub fn open_armed(s: &Society, with: Id, hostile: bool, arms: Carried, r: &mut Rng) -> Parley {
        if let Some(l) = Parley::it_begins(s, with, r).filter(|_| !hostile) {
            return Parley { with, said: vec![(false, l)], hostile, arms, ..Default::default() };
        }
        // (nor does whoever hangs in the scrap works, or works there: `mill::ask`)
        if let Some(l) = Parley::first_words_there(s, with, r).filter(|_| !hostile) {
            return Parley { with, said: vec![(false, l)], hostile, arms, ..Default::default() };
        }
        // whoever has somebody's head held under their nose does not begin with the weather
        if let Some(l) = Parley::at_the_sight(s, with, arms.head, arms.part, r).filter(|_| !hostile) {
            return Parley { with, said: vec![(false, l)], hostile, arms, ..Default::default() };
        }
        // (and whoever was there when one of those who were made was struck, or was stopped for, has that to say to whoever it was)
        if let Some(l) = clockwork::of_your_doing(s, with, r).filter(|_| !hostile) {
            return Parley { with, said: vec![(false, l)], hostile, arms, ..Default::default() };
        }
        let t = if hostile { Topic::Threat } else { say::first_words(s, with, &arms, r).unwrap_or(Topic::Greet) };
        Parley { with, said: vec![(false, line(s, with, PLAYER, &t, r))], hostile, arms, ..Default::default() }
    }

    /// Everything it would make sense to say next.
    pub fn choices(&self, s: &Society) -> Vec<Choice> {
        let q = s.p(self.with);
        let me = s.p(PLAYER);
        let t = q.tie(PLAYER).copied().unwrap_or(Tie::new(PLAYER, 0.0));
        let ph = q.pheno.clone();
        let temper = ph.as_ref().map(|p| p.temper.clone());
        let (agree, control, aggro) = temper.as_ref().map_or((0.0, 0.0, 0.0), |t| (t.agree, t.self_control, t.aggro));
        let mut v: Vec<Choice> = vec![];
        let mut add = |ask: Ask, text: String, check: Option<(Skill, f32)>| {
            if !self.used.contains(&ask) || matches!(ask, Ask::Trade | Ask::Bye | Ask::Wares | Ask::Gift | Ask::Stores | Ask::Stow | Ask::Haggle | Ask::Deal) || matches!(ask, Ask::Past | Ask::Neighbours) && self.used.iter().filter(|a| **a == ask).count() < 4 {
                v.push(Choice { ask, text, check });
            }
        };
        let grown = q.adult(&s.clock) && me.adult(&s.clock);
        if self.hostile && !self.calmed {
            let heat = q.mood.anger * 0.3 + q.wanted.min(1.0) * 0.05 + aggro * 0.08 - control * 0.08;
            add(Ask::Calm, "Easy. Nobody has to get hurt here.".into(), Some((Skill::Talk, odds(s, self.with, 0.34, Skill::Talk, -heat + agree * 0.05))));
            add(Ask::Apologise, "You're right to be angry. I'm sorry.".into(), Some((Skill::Talk, odds(s, self.with, 0.30, Skill::Talk, agree * 0.12 - heat * 0.6))));
            add(Ask::Threaten, "Look at me. Now look at the door.".into(), Some((Skill::Fight, odds(s, self.with, 0.16, Skill::Fight, t.fear * 0.5 - aggro * 0.1 + q.body.plight() * 0.4 + self.menace(s)))));
            if me.coins >= 15.0 {
                add(Ask::Pay, "What would it cost for you to forget this? (15 coins)".into(), Some((Skill::Trade, odds(s, self.with, 0.42, Skill::Trade, if q.has_tag("greedy") { 0.3 } else { 0.0 } - if q.has_tag("honest") { 0.25 } else { 0.0 }))));
            }
            add(Ask::Bye, "Then come and try.".into(), None);
            return v;
        }
        if q.made() {
            let mut v = self.of_it(s);
            let at = v.len().saturating_sub(1);
            v.splice(at..at, self.of_the_mill(s).into_iter().chain(self.of_what_is_held(s)));
            // (whoever is in a till is asked about that first)
            v.splice(0..0, self.of_what_it_is_in(s));
            return v;
        }
        // one does not ask a child what the granary's paying
        let age = q.age(&s.clock);
        if age < 4.0 {
            add(Ask::Joke, "Peekaboo.".into(), None);
            add(Ask::Gift, "Here. For you.".into(), None);
            add(Ask::Bye, "Bye-bye.".into(), None);
            return v;
        }
        if age < 13.0 {
            if t.known < 0.2 {
                add(Ask::Name, "Hello. What's your name?".into(), None);
            }
            add(Ask::Town, "Is this where you live?".into(), None);
            add(Ask::Feelings, "Are you all right?".into(), None);
            add(Ask::News, "What's been happening?".into(), None);
            add(Ask::Rumour, "Do you know any secrets?".into(), None);
            add(Ask::Machines, "Have you ever seen one of the machines?".into(), None);
            add(Ask::Joke, "A priest, a goose and a machine walk into a bar.".into(), None);
            add(Ask::Compliment, "You're very good at that.".into(), None);
            add(Ask::Gift, "I brought you something.".into(), None);
            add(Ask::Bye, "Off you go, then.".into(), None);
            return v;
        }
        if t.known < 0.1 {
            add(Ask::Name, "I don't think we've met. Who are you?".into(), None);
        }
        if grown {
            for (ask, text, check) in self.of_arms(s) {
                add(ask, text, check);
            }
        }
        for c in self.of_custody(s).into_iter().chain(self.of_theirs(s)) {
            add(c.ask, c.text, c.check);
        }
        add(Ask::Work, "What do you do here?".into(), None);
        add(Ask::Town, "Tell me about this place.".into(), None);
        if s.land.towns[q.town as usize].culture < 9 {
            add(Ask::Past, if self.used.contains(&Ask::Past) { "And what else is told of it?" } else { "Is there a story to it?" }.into(), None);
            // (one does not ask after the others where there are none)
            if !(self.used.contains(&Ask::Neighbours) && s.land.history.places[q.town as usize].kept()) {
                add(Ask::Neighbours, if self.used.contains(&Ask::Neighbours) { "And the others?" } else { "How do you get on with the places round about?" }.into(), None);
            }
        }
        add(Ask::News, "Any news?".into(), None);
        add(Ask::Rumour, "And the things people don't say out loud?".into(), Some((Skill::Talk, odds(s, self.with, 0.30, Skill::Talk, t.trust * 0.3))));
        add(Ask::Machines, "What do you know about the machines?".into(), None);
        add(Ask::Feelings, "How are you, really?".into(), None);
        if q.post.is_some() && matches!(q.role, Role::Keeper | Role::Baker | Role::Butcher | Role::Barkeep | Role::Barista | Role::Smith | Role::Tailor | Role::Tanner | Role::Potter | Role::Glazier | Role::Jeweller | Role::Apothecary | Role::Carpenter | Role::Trader | Role::Cook | Role::Fisher | Role::Dairy | Role::Chandler | Role::Printer) || q.role == Role::Trader {
            add(Ask::Wares, "Show me what you have.".into(), None);
        } else {
            add(Ask::Trade, "Care to trade?".into(), None);
        }
        if (q.town as usize) < s.towns.len() && s.land.towns[q.town as usize].culture < 9 {
            let st = &s.towns[q.town as usize];
            if !st.sites.is_empty() {
                add(Ask::Building, "What's going up over there?".into(), None);
            }
            if matches!(q.role, Role::Builder | Role::Mason | Role::Carpenter | Role::Labourer | Role::Woodcutter | Role::Miner | Role::Mayor | Role::Ruler | Role::Clerk | Role::Shipwright) {
                add(Ask::Stores, "I've brought something for the yard.".into(), None);
            }
            if q.role == Role::Explorer || st.finds.iter().any(|f| f.by == q.id) {
                add(Ask::Beyond, "What have you seen, out there?".into(), None);
            }
        }
        if let Some(n) = s.lendable(self.with) {
            let hold = 0.10 + t.trust * 0.35 - if q.has_tag("greedy") { 0.12 } else { 0.0 };
            add(Ask::Borrow, format!("Could I borrow your {n}?"), Some((Skill::Talk, odds(s, self.with, hold, Skill::Talk, agree * 0.08))));
        }
        if matches!(q.role, Role::Medic | Role::Nurse | Role::Apothecary) && me.body.plight() > 0.05 {
            add(Ask::Heal, "I'm hurt. Can you see to it? (8 coins)".into(), None);
        }
        if s.owed > 0.0 && matches!(q.role, Role::Mayor | Role::Clerk | Role::Guard | Role::Captain | Role::Ruler | Role::Judge | Role::Banker) {
            add(Ask::Tithe, format!("I've come to pay what I owe. ({:.0} coins)", s.owed), None);
        }
        if matches!(q.role, Role::Barkeep | Role::Keeper) {
            add(Ask::Rest, "Is there a bed for the night? (6 coins)".into(), None);
        }
        if q.post.is_some_and(|p| s.lots.get(&(p.town, p.lot)).is_some_and(|f| f.owner == q.id)) && me.post.is_none() {
            add(Ask::Job, "Do you need another pair of hands?".into(), Some((Skill::Craft, odds(s, self.with, 0.38, q.role.skill(), 0.0))));
        }
        if grown {
            if q.follows == PLAYER {
                add(Ask::Leave, "This is where we part. For now.".into(), None);
            } else if q.at_ease_with(PLAYER) {
                add(Ask::Join, "Come with me.".into(), Some((Skill::Talk, odds(s, self.with, 0.05, Skill::Talk, t.like * 0.4 + t.trust * 0.3 + if q.post.is_none() { 0.2 } else { -0.1 } + if q.has_tag("adventurous") { 0.2 } else { 0.0 }))));
            }
        }
        if let Some((_, _, role)) = s.want_hand().filter(|_| grown && q.role != Role::Stock && s.premises.iter().all(|p| !p.hands.contains(&self.with))) {
            let lean = if q.post.is_none() { 0.35 } else { -0.35 } + (0.5 - q.class() as f32 * 0.12) * 0.4;
            add(Ask::Hire, format!("I need a {} at {}. Come and work for me.", role.title(), s.premises.iter().find(|p| p.owner == PLAYER).map_or("my place", |p| &p.firm.name)), Some((Skill::Trade, odds(s, self.with, 0.30 + lean, Skill::Trade, 0.0))));
        }
        add(Ask::Gift, "I brought you something.".into(), None);
        add(Ask::Compliment, "You've a good way about you.".into(), Some((Skill::Talk, odds(s, self.with, 0.55, Skill::Talk, 0.0))));
        add(Ask::Joke, "A priest, a goose and a machine walk into a bar.".into(), Some((Skill::Talk, odds(s, self.with, 0.42, Skill::Talk, 0.0))));
        // nobody who is being kept somewhere, or is frightened of one, is asked for anything
        // they could not refuse
        let at_ease = q.at_ease_with(PLAYER);
        let could = grown && at_ease && folk::drawn_to(q, me) && !folk::akin(q, me);
        if could && q.partner != PLAYER {
            add(Ask::Flirt, "I keep finding reasons to walk past here.".into(), Some((Skill::Talk, odds(s, self.with, 0.22, Skill::Talk, t.love * 0.6 - if q.partner != 0 { 0.35 } else { 0.0 }))));
            if t.love > 0.3 {
                add(Ask::Date, "Spend the evening with me.".into(), Some((Skill::Talk, odds(s, self.with, 0.25, Skill::Talk, t.love * 0.6 - if q.partner != 0 { 0.4 } else { 0.0 }))));
            }
            if t.love > 0.6 && t.known > 0.4 && q.partner == 0 && me.partner == 0 {
                add(Ask::Marry, "Marry me.".into(), Some((Skill::Talk, odds(s, self.with, 0.02, Skill::Talk, t.love * 0.7))));
            }
        }
        if q.partner == PLAYER && at_ease {
            add(Ask::Date, "Come out with me tonight.".into(), None);
            if could && q.male != me.male && q.expecting.is_none() && me.expecting.is_none() {
                add(Ask::Child, "Do you ever think about having a child?".into(), Some((Skill::Talk, odds(s, self.with, 0.25, Skill::Talk, t.love * 0.5))));
            }
            add(Ask::Part, "This isn't working.".into(), None);
        }
        for c in self.of_what_is_held(s).into_iter().chain(self.of_the_mill(s)) {
            add(c.ask, c.text, c.check);
        }
        add(Ask::Insult, "You're a waste of good boots.".into(), None);
        add(Ask::Threaten, "Empty your pockets.".into(), Some((Skill::Fight, odds(s, self.with, 0.12, Skill::Fight, t.fear * 0.4 - aggro * 0.1 + self.menace(s)))));
        add(Ask::Bye, "Goodbye.".into(), None);
        v
    }

    /// What a weapon in the hand does for an argument, with somebody who knows it for one.
    fn menace(&self, s: &Society) -> f32 {
        let q = s.p(self.with);
        let Some(w) = self.arms.yours.filter(|_| self.arms.out).map(|p| p.facts()).filter(|w| q.sees_weapon(w)) else { return 0.0 };
        let held = if self.arms.level { 0.28 } else { 0.12 };
        held + 0.45 * q.flinches(&w, s.clock.t) + 0.10 * w.dire - if q.role.armed() { 0.18 } else { 0.0 }
    }

    /// And what there is to be said about weapons, and about what they have done.
    fn of_arms(&self, s: &Society) -> Vec<(Ask, String, Option<(Skill, f32)>)> {
        let (q, me, now) = (s.p(self.with), s.p(PLAYER), s.clock.t);
        let t = q.tie(PLAYER).copied().unwrap_or(Tie::new(PLAYER, 0.0));
        let mut v = vec![];
        if self.phone {
            // nobody sees anything down a wire
            if say::knows_arms(q) {
                v.push((Ask::Advice, "What should one know about weapons?".to_string(), None));
            }
            return v;
        }
        if self.arms.out {
            v.push((Ask::Stow, "There. I'm putting it away.".to_string(), None));
        }
        if let Some(b) = self.bargain {
            if me.coins >= b.price {
                v.push((Ask::Deal, format!("Done. ({:.0} coins)", b.price), None));
            }
            if b.tried < 3 {
                let lean = -0.10 * b.tried as f32 - if q.has_tag("greedy") { 0.15 } else { 0.0 };
                v.push((Ask::Haggle, format!("I'll give you {:.0} for it.", say::round(b.price * 0.82)), Some((Skill::Trade, odds(s, self.with, 0.34, Skill::Trade, lean)))));
            }
        } else if let Some(p) = self.arms.theirs {
            v.push((Ask::PartWith, format!("Would you part with that {}?", me.word_for(p.class)), None));
        }
        if let Some(p) = self.arms.theirs {
            v.push((Ask::Carry, format!("That {} of yours. Is there a story to it?", me.word_for(p.class)), None));
        }
        if say::shelf(s, self.with).next().is_some() && self.bargain.is_none() {
            v.push((Ask::Best, "What's the best you have? Of that sort.".into(), None));
        }
        if let Some(p) = s.marked(self.with) {
            v.push((Ask::Mark, format!("What happened to your {p}?"), None));
        }
        if self.used.contains(&Ask::Mark) && after::worst(q, now).is_some_and(|w| w.0 > 0.10 && w.1.by != PLAYER) {
            v.push((Ask::Sit, "You needn't say anything. I'll sit with you a while.".into(), Some((Skill::Talk, odds(s, self.with, 0.42, Skill::Talk, t.trust * 0.2)))));
        }
        if self.arms.yours.is_some() {
            v.push((Ask::Show, "Do you know what this is?".into(), None));
        }
        if say::knows_arms(q) {
            v.push((Ask::Advice, "What should one know about weapons?".into(), None));
        }
        v
    }

    /// The player says it. Rolls, answers, and changes what they think of you.
    pub fn say(&mut self, s: &mut Society, c: &Choice, r: &mut Rng) {
        let id = self.with;
        let now = s.clock.t;
        self.said.push((true, c.text.clone()));
        self.used.push(c.ask);
        let won = c.check.is_none_or(|(_, o)| r.chance(o));
        if let Some((k, _)) = c.check {
            s.p_mut(PLAYER).practise(k, if won { 0.7 } else { 0.35 });
        }
        let town = s.p(id).town;
        let feel = |s: &mut Society, like: f32, trust: f32| {
            let t = s.p_mut(id).tie_mut(PLAYER, now);
            t.like = (t.like + like).clamp(-1.0, 1.0);
            t.trust = (t.trust + trust).clamp(-1.0, 1.0);
            t.last = now;
        };
        // a proper introduction is worth something
        {
            let t = s.p_mut(id).tie_mut(PLAYER, now);
            t.known = (t.known + 0.05 * (1.0 - t.known)).min(1.0);
        }
        s.p_mut(id).need.company = (s.p(id).need.company + 0.04).min(1.0);
        // some things are not said to children, however they are put
        if s.p(id).age(&s.clock) < 13.0 && matches!(c.ask, Ask::Insult | Ask::Threaten | Ask::Flirt | Ask::Date | Ask::Marry | Ask::Child | Ask::Join | Ask::Hire | Ask::Job | Ask::Part) {
            feel(s, -0.25, -0.35);
            self.said.push((false, r.pick(&["I'm telling.", "I don't like you.", "You're not allowed to say that."]).to_string()));
            self.acts.push(Upshot::Leave);
            self.over = true;
            return;
        }
        // those who were made answer for themselves; and so does whoever has one
        let held = self.of_it_in_the_hand(s, c.ask, r).or_else(|| self.over_the_desk(s, c.ask, won, r)).or_else(|| self.the_mill_answers(s, c.ask, r));
        if let Some(l) = if held.is_some() { held } else if s.p(id).made() { self.it_answers(s, c.ask, won, r) } else { self.they_answer(s, c.ask, won, r) } {
            self.said.push((false, l));
            if self.used.len() == 1 {
                s.p_mut(id).remember(Memory { when: now, act: Deed::Talked, by: PLAYER, to: id, place: town, feel: 0.1, sure: 1.0, from: 0, note: String::new() });
            }
            return;
        }
        let little = patter::small_answer(s, id, c.ask, r);
        let say = |s: &Society, t: Topic, r: &mut Rng| line(s, id, PLAYER, &t, r);
        let role = s.p(id).role;
        let text = match c.ask {
            Ask::Name => {
                let p = s.p(id);
                let t = format!("{}. {} here, if you hadn't guessed.", p.name(), if matches!(role, Role::None) { "Nobody in particular".into() } else { cap(role.title()) });
                s.p_mut(id).tie_mut(PLAYER, now).known += 0.12;
                t
            }
            Ask::Work => match (role, s.p(id).post) {
                (Role::None, _) => "Nothing, at the moment. I'm open to offers.".into(),
                (_, Some(p)) => {
                    let f = s.lots.get(&(p.town, p.lot)).map_or("the place".into(), |f| f.name.clone());
                    let mine = s.lots.get(&(p.town, p.lot)).is_some_and(|f| f.owner == id);
                    let (a, b) = s.p(id).shift();
                    format!("{} {} from {} until {}. {}", if mine { "I keep" } else { "I work at" }, f, clock(a), clock(b), say(s, Topic::Work, r))
                }
                _ => format!("I'm a {}. {}", role.title(), say(s, Topic::Work, r)),
            },
            Ask::Town if s.land.history.places[town as usize].kept() => {
                let (name, n) = (&s.land.history.places[town as usize].name, s.souls(town as usize));
                format!("{name} was here before there were years. Whoever built it asked us to keep it, and was going to come back. There are {n} of us, and one chair over. {}", r.pick(patter::no_way_on()))
            }
            Ask::Town => {
                let q = &s.land.history.places[town as usize];
                let e = s.land.history.about(town);
                let told: Vec<&String> = s.land.history.lore.legends.iter().filter(|l| l.0 == town).map(|l| &l.1).collect();
                let past = if !told.is_empty() && r.chance(0.6) { format!(" {}", r.pick(&told)) } else if e.is_empty() { String::new() } else { format!(" {}", r.pick(&e).text) };
                let (qx, qz) = (q.x, q.z);
                let said = format!("{} has stood since the year {}. There are {} of us.{past}", q.name, crate::civ::history::said(q.founded), s.souls(town as usize));
                // and the next place along, if one has not heard of it
                let next = s.land.history.living().filter(|p| p.id != town && !super::bearings::hidden(p) && !p.kind.theirs() && s.bearings.of(p.id) == super::bearings::Ken::Not).min_by_key(|p| ((p.x - qx) as i64).pow(2) + ((p.z - qz) as i64).pow(2)).map(|p| (p.id, compass(p.x - qx, p.z - qz)));
                match next {
                    Some((id, way)) => { let n = s.hear_of(id).unwrap_or_default(); format!("{said} {n} is {way} of here, if that's where you're going.") }
                    None => said,
                }
            }
            Ask::News => {
                let v: Vec<Memory> = s.p(id).memory.iter().filter(|m| m.act.weigh().1 >= 0.3 && !s.p(PLAYER).memory.iter().any(|o| o.act == m.act && o.by == m.by && o.to == m.to)).cloned().collect();
                match v.iter().max_by(|a, b| a.vivid(now).total_cmp(&b.vivid(now))) {
                    Some(m) => {
                        let m = m.clone();
                        s.p_mut(PLAYER).remember(Memory { sure: m.sure * 0.85, from: id, ..m.clone() });
                        say(s, Topic::Tale(m), r)
                    }
                    None => "Nothing worth the breath. Quiet's good.".into(),
                }
            }
            Ask::Past => {
                let v = s.tales_of(town, s.p(id).at);
                // (whoever is little only knows the ones with something in the dark)
                let v = if s.p(id).age(&s.clock) < 13.0 { s.land.history.lore.legends_of(town).map(str::to_string).collect() } else { v };
                match v.into_iter().find(|x| !self.said.iter().any(|(_, t)| t.contains(x.as_str()))) {
                    Some(x) => { feel(s, 0.01, 0.01); let lead = *r.pick(&["", "", "Well. ", "I had it from my mother. ", "Sit down, then. "]); format!("{lead}{x}") }
                    None => "That's all I know. The rest of it's only true.".into(),
                }
            }
            // (nobody has ever gone out by their gate, and nothing has ever come to it)
            Ask::Neighbours if s.land.history.places[town as usize].kept() => r.pick(patter::no_way_on()).to_string(),
            Ask::Machines if s.land.history.places[town as usize].kept() => r.pick(patter::no_such_word()).to_string(),
            Ask::Neighbours => {
                let v: Vec<(u16, String)> = s.land.history.lore.bonds_of(town).map(|b| (b.other(town), b.text.clone())).collect();
                match v.into_iter().find(|x| !self.said.iter().any(|(_, t)| t.contains(x.1.as_str()))) {
                    Some((o, x)) => {
                        let _ = s.hear_of(o);
                        let how = match s.between(town, o) { k if k > 0.45 => "They're all right.", k if k > 0.1 => "We get by.", k if k > -0.2 => "We nod.", k if k > -0.5 => "We don't sit at one table.", _ => "I'd not go there with our mud on my boots." };
                        format!("{x} {how}")
                    }
                    None => "Those are the ones worth talking about.".into(),
                }
            }
            Ask::Rumour if won && r.chance(0.5) && s.clue_here(town).is_some() => {
                // something that lies about in this town, and that gives away another
                let (ruin, clue) = s.clue_here(town).unwrap_or_default();
                s.clues.push(ruin);
                s.bearings.learn(ruin, super::bearings::Ken::Told);
                format!("Not so loud. There's something here that nobody will throw away, and nobody will read out. It goes: \"{clue}\"")
            }
            Ask::Rumour if won => {
                let v: Vec<Memory> = s.p(id).memory.iter().filter(|m| m.feel < -0.3).cloned().collect();
                if v.is_empty() {
                    "If there's a secret in this town nobody has trusted me with it.".into()
                } else {
                    let m = r.pick(&v).clone();
                    s.p_mut(PLAYER).remember(Memory { sure: m.sure * 0.85, from: id, ..m.clone() });
                    format!("Not so loud. {}", say(s, Topic::Tale(m), r))
                }
            }
            Ask::Rumour => { feel(s, -0.02, -0.04); "I don't know what you mean.".into() }
            Ask::Machines => {
                let w = s.land.history.places.iter().filter(|p| p.kind == Size::Works).min_by_key(|p| (p.x - s.land.history.places[town as usize].x).abs() + (p.z - s.land.history.places[town as usize].z).abs());
                let dir = w.map_or("out there", |w| compass(w.x - s.land.history.places[town as usize].x, w.z - s.land.history.places[town as usize].z));
                let lost = s.p(id).memory.iter().any(|m| matches!(m.act, Deed::Vanished | Deed::Machine | Deed::Snatched));
                if lost { format!("They took someone from me. The tracks went {dir}. Nobody followed them. Nobody follows them.") } else { r.pick(&["They come at night and they count us.", "They don't hate us. A farmer doesn't hate wheat.", "Rust on the outside. You don't want to know about the inside.", "Ring the bell, put out the lamps, and don't be the one furthest from the wall."]).to_string() + &format!(" They come from the {dir}.") }
            }
            Ask::Feelings => {
                feel(s, 0.03, 0.05);
                // asked, and by somebody they do not mind: then it is said
                match after::worst(s.p(id), now).filter(|w| w.0 > 0.2 && w.1.by != PLAYER && s.p(id).adult(&s.clock) && s.p(id).tie(PLAYER).is_some_and(|t| t.like > -0.1)) {
                    Some((_, d)) => { s.solace(id, PLAYER, 0.02); say(s, Topic::Arms(Say::Still, d.class.map_or(String::new(), |c| c.name().into())), r) }
                    None => say(s, Topic::Feeling, r),
                }
            }
            Ask::Stow => {
                let was = self.arms;
                (self.arms.out, self.arms.level) = (false, false);
                self.acts.push(Upshot::Stow);
                feel(s, 0.02, 0.05);
                s.p_mut(id).mood.fear *= 0.5;
                let w = was.yours.map(|p| p.facts());
                if w.as_ref().is_some_and(|w| s.p(id).flinches(w, now) > 0.2) { r.pick(&["Thank you. I'm sorry. I know it's silly. It isn't silly.", "Further. Please. ...There. Thank you.", "I can still see where it is. But thank you."]).to_string() }
                else if w.as_ref().is_some_and(|w| !s.p(id).sees_weapon(w)) { r.pick(&["Oh. I was only just getting used to it.", "Is that all it does?", "It's still humming. I can hear it humming in there."]).to_string() }
                else if w.as_ref().is_some_and(|w| s.p(id).fancy(w, now) > 0.34) { r.pick(&["You needn't have. I was enjoying it.", "Pity. I hadn't finished looking."]).to_string() }
                else { r.pick(&["That's better. Now I can hear what you're saying.", "Thank you. One listens better without.", "Good. Where were we?"]).to_string() }
            }
            Ask::Mark => {
                let mine = after::worst(s.p(id), now).is_some_and(|w| w.1.by == PLAYER);
                if !mine && s.p(id).tie(PLAYER).is_some_and(|t| t.like < -0.35) {
                    say(s, Topic::Refuse, r)
                } else {
                    let low = c.text.to_lowercase();
                    let at = ["arm", "hand", "leg", "foot", "neck", "face", "eye", "head", "back", "chest", "belly", "hip"].into_iter().find(|p| low.contains(p));
                    let (l, d) = s.about_the_mark(id, PLAYER, at, r);
                    match d {
                        Some(d) if d.by != PLAYER => {
                            // and now there are two who know
                            feel(s, 0.03, 0.06);
                            s.solace(id, PLAYER, 0.03);
                            s.p_mut(PLAYER).remember(after::as_told(&d, id, town));
                        }
                        Some(_) => { let q = s.p_mut(id); q.mood.fear = (q.mood.fear + 0.2).min(1.0) }
                        None => feel(s, 0.01, 0.02),
                    }
                    l
                }
            }
            Ask::Sit if won => {
                s.solace(id, PLAYER, 0.10);
                feel(s, 0.04, 0.05);
                r.pick(&["All right. ...It's easier with somebody breathing.", "I'd like that. You can have the good chair.", "Not too close. There. That's about right.", "You don't have to do anything. That's the thing. Nobody can. But stay."]).to_string()
            }
            Ask::Sit => r.pick(&["I'd sooner be by myself. It isn't you.", "Not today. Ask me again, though.", "I'm no company. I wasn't before, either."]).to_string(),
            Ask::Carry => match self.arms.theirs.map(|p| p.facts()) {
                Some(w) => {
                    let q = s.p(id);
                    let k = if !q.sees_weapon(&w) || q.know(&w) < 0.12 { Say::Dunno } else if q.fancy(&w, now) > 0.1 { Say::Boast } else { Say::Explain };
                    s.take_in(id, PLAYER, k, &w.name);
                    say(s, Topic::Arms(k, w.name.clone()), r)
                }
                None => say(s, Topic::Arms(Say::Never, String::new()), r),
            },
            Ask::Show => match self.arms.yours.map(|p| p.facts()) {
                Some(w) => {
                    let q = s.p(id);
                    let k = if q.flinches(&w, now) > 0.2 { Say::Away } else if !q.sees_weapon(&w) || q.know(&w) < 0.2 { Say::What } else { Say::Explain };
                    let more = if k == Say::Explain && q.knows_make(w.piece.maker) { format!(" {}", say::said(s, id, PLAYER, Say::Advise, &w.name, r)) } else { String::new() };
                    s.take_in(id, PLAYER, k, &w.name);
                    say(s, Topic::Arms(k, w.name.clone()), r) + &more
                }
                None => "Your empty hand? Very nice.".into(),
            },
            Ask::Advice => {
                let about = self.arms.yours.map_or(String::new(), |p| p.facts().name.clone());
                if say::knows_arms(s.p(id)) {
                    s.take_in(id, PLAYER, Say::Advise, &about);
                    let l = say(s, Topic::Arms(Say::Advise, about), r);
                    match s.schooling(id)[0].first() { Some(n) if r.chance(0.5) => format!("{l} {}", r.pick(&[format!("{} I know. The rest I've only been hit with.", cap(n)), format!("Ask me about {n}. Don't ask me about anything newer."), format!("I was brought up on {n}. You can tell by the ears.")])), _ => l }
                } else {
                    say(s, Topic::Arms(Say::Never, String::new()), r)
                }
            }
            Ask::PartWith | Ask::Best => {
                // the best of them: the one that whoever is asking would like best, of those they could pay for
                let best = |s: &Society| say::shelf(s, id).map(|p| p.facts()).max_by(|a, b| { let k = |w: &bloom_arms::Weapon| w.value.min(s.p(PLAYER).coins * 1.2) + 40.0 * s.p(PLAYER).fancy(w, now); k(a).total_cmp(&k(b)) });
                let w = if c.ask == Ask::Best { best(s) } else { self.arms.theirs.map(|p| p.facts()) };
                let sour = s.p(id).tie(PLAYER).is_some_and(|t| t.like < -0.45);
                match w.map(|w| (say::asked(s, id, PLAYER, &w), w)) {
                    Some((Some(n), w)) if !sour => {
                        self.bargain = Some(Bargain { piece: w.piece, price: n, tried: 0 });
                        let l = say(s, Topic::Arms(Say::Offer, w.name.clone()), r);
                        // whatever else is said, the price is
                        let n = say::count(n);
                        if l.to_lowercase().contains(&n) { l } else { format!("{l} {} coins.", cap(&n)) }
                    }
                    Some((_, w)) => { if !sour { feel(s, -0.01, 0.0) } say(s, Topic::Arms(Say::Kept, w.name.clone()), r) }
                    None => "I've nothing of that sort.".into(),
                }
            }
            Ask::Haggle => match self.bargain.as_mut() {
                Some(b) => {
                    b.tried += 1;
                    let name = b.piece.facts().name.clone();
                    if won {
                        b.price = say::round(b.price * 0.82).max(1.0);
                        let n = cap(&say::count(b.price));
                        r.pick(&[format!("{n}, then. {n}, and I never want to hear about it again."), format!("You've a face like my sister. {n}."), format!("{n}. And you'll tell people you paid more."), format!("Oh, go on. {n}.")]).clone()
                    } else {
                        feel(s, -0.01, 0.0);
                        say(s, Topic::Arms(Say::Low, name), r)
                    }
                }
                None => "For what?".into(),
            },
            Ask::Deal => match self.bargain.take() {
                Some(b) => {
                    let name = b.piece.facts().name.clone();
                    if s.hand_over(id, PLAYER, b.piece, b.price) {
                        self.acts.push(Upshot::Bought(b.price));
                        if self.arms.theirs == Some(b.piece) {
                            self.arms.theirs = None;
                        }
                        s.p_mut(PLAYER).practise(Skill::Trade, 0.6);
                        say(s, Topic::Arms(Say::Done, name), r)
                    } else {
                        self.bargain = Some(b);
                        if s.p(PLAYER).coins < b.price { "Count it again. I'll wait.".into() } else { "And where will you put it? You can't close that bag as it is.".into() }
                    }
                }
                None => "Done with what?".into(),
            },
            Ask::Wares | Ask::Trade => {
                let at = s.p(id).post.map(|p| (p.town, p.lot));
                let shut = at.is_some_and(|l| folk::sells(s.arch(l)) && s.barred(l));
                if s.p(id).tie(PLAYER).is_some_and(|t| t.like < -0.5) {
                    "Not with you.".into()
                } else if let Some(no) = at.and_then(|l| s.turned_away(PLAYER, l)) {
                    no.into()
                } else if shut && s.p(id).role != Role::Trader {
                    // (the shop is locked, and they are on their way home)
                    say(s, Topic::Closed, r)
                } else {
                    self.acts.push(Upshot::OpenTrade);
                    let stall = s.p(id).post.is_some_and(|p| s.lots.get(&(p.town, p.lot)).is_some_and(|f| folk::sells(f.trade) && f.stock.iter().any(|x| x.n > 0) && (f.owner == id || f.staff.contains(&id))));
                    say(s, if stall { Topic::Sell } else if s.p(id).bag.iter().next().is_some() { Topic::Barter } else { Topic::Empty }, r)
                }
            }
            Ask::Tithe => match s.tithe(id) {
                Some(n) => { feel(s, 0.03, 0.05); format!("{n:.0}. Counted twice. You're square with the seat until the next time.") }
                None => "Then you've come to talk, not to pay.".into(),
            },
            Ask::Heal => {
                if s.p(PLAYER).coins < 8.0 { "Bring me the money, or bring me worse than that.".into() } else {
                    s.p_mut(PLAYER).coins -= 8.0;
                    s.p_mut(id).coins += 8.0;
                    self.acts.push(Upshot::Healed);
                    "Hold still. This is going to sting.".into()
                }
            }
            Ask::Rest => {
                if s.p(PLAYER).coins < 6.0 { "Six coins. When you have them.".into() } else {
                    s.p_mut(PLAYER).coins -= 6.0;
                    s.p_mut(id).coins += 6.0;
                    self.acts.push(Upshot::Rent(6.0));
                    "Up the stairs, any door that's open. Don't mind the noise.".into()
                }
            }
            Ask::Job if won => { self.acts.push(Upshot::Hired); "Can you start now? Good. Don't touch anything until I show you.".into() }
            Ask::Job => "I've barely enough for myself. Try me in a month.".into(),
            Ask::Borrow if won => { self.acts.push(Upshot::Lend); feel(s, 0.02, 0.02); "Bring it back tomorrow. All of it, and no new holes in it.".into() }
            Ask::Borrow => { feel(s, -0.01, -0.02); "You'd get the loan of my teeth first.".into() }
            Ask::Join if won => { self.acts.push(Upshot::Follow); feel(s, 0.05, 0.05); "Let me get my coat. No. Never mind the coat.".into() }
            Ask::Join => say(s, Topic::Refuse, r),
            Ask::Hire if won => { self.acts.push(Upshot::TakenOn); feel(s, 0.06, 0.08); "Eight in the morning, then. I'll want paying at the end of every day, not the end of every month.".into() }
            Ask::Hire => if s.p(id).post.is_some() { "I have a place already, and it pays when it says it will.".into() } else { "I'd sooner starve on my own time.".into() },
            Ask::Leave => { self.acts.push(Upshot::Unfollow); "You know where I'll be.".into() }
            Ask::Gift => { self.acts.push(Upshot::OpenTrade); "For me? What is it?".into() }
            Ask::Stores => {
                self.acts.push(Upshot::OpenYard(town));
                let t = &s.towns[town as usize];
                let short = super::yard::Stuff::ALL.into_iter().filter(|k| t.yard.want[*k as usize] > 8.0).max_by(|a, b| t.yard.want[*a as usize].total_cmp(&t.yard.want[*b as usize]));
                match short {
                    Some(k) => format!("Have you now. We're crying out for {}, if that's what's in the bag.", k.text()),
                    None => "Put it down by the others. There's nobody here who'd say no to it.".into(),
                }
            }
            Ask::Building => {
                let t = &s.towns[town as usize];
                match t.sites.first().cloned() {
                    Some(q) => {
                        let a = crate::civ::arch::title(s.drawn((town, q.lot)), s.land.towns[town as usize].culture);
                        let why = if q.why.is_empty() { "somebody thought it was time".to_string() } else { q.why.clone() };
                        let how = if let Some(k) = q.short.first() { format!(" It would go faster if there were any {} to be had.", k.what.text()) } else if let Some((k, o)) = q.instead.last() { format!(" It ought to be {}. It's {}. You'll not notice from the road.", k.text(), o.text()) } else if q.done > 0.8 { " A few days, and somebody will be hanging curtains.".into() } else { String::new() };
                        let who = s.p(q.foreman);
                        let boss = if who.alive() && q.foreman > PLAYER && q.foreman != id { format!(" {} has it in hand.", who.given) } else if q.foreman == id { " It's mine, that one.".into() } else { String::new() };
                        format!("{}. {}.{boss}{how}", cap(&crate::civ::arch::some(a)), cap(&why))
                    }
                    None => "Nothing. Have you seen the state of the last one?".into(),
                }
            }
            Ask::Beyond => {
                let ti = town as usize;
                let v: Vec<super::society::Find> = s.towns[ti].finds.iter().filter(|f| f.by == id).cloned().collect();
                let pages: Vec<String> = s.journals.iter().filter(|j| j.0 == id).flat_map(|j| j.3.iter().skip(1).cloned()).collect();
                match v.iter().max_by(|a, b| a.worth.abs().total_cmp(&b.worth.abs())) {
                    Some(f) => {
                        let h = &s.land.history.places[ti];
                        let way = compass(f.at[0] - h.x, f.at[2] - h.z);
                        let d = ((f.at[0] - h.x) as f32).hypot((f.at[2] - h.z) as f32) / 1000.0;
                        // and now the player knows of it too
                        s.told.push(f.clone());
                        if f.place > 0 {
                            s.hear_of(f.place - 1);
                        }
                        let k = s.told.len().saturating_sub(300);
                        s.told.drain(..k);
                        feel(s, 0.03, 0.04);
                        format!("{}. {}, a day's walk and some, {way} of here: {d:.1} kilometres by my reckoning. I'll put it on your map.", cap(&f.what), if f.worth < 0.0 { "I'd not go back" } else { "It's there for whoever wants it" })
                    }
                    None if !pages.is_empty() => format!("I wrote it down. Here: \u{201c}{}\u{201d}", r.pick(&pages)),
                    None => "Grass. Then more grass, with a hill in it. Ask me when I've been further.".into(),
                }
            }
            Ask::Compliment if won => { feel(s, 0.07, 0.02); s.p_mut(id).mood.joy = (s.p(id).mood.joy + 0.2).min(1.0); say(s, Topic::Thanks, r) }
            Ask::Compliment => "Hm. What do you want?".into(),
            Ask::Joke if won => { feel(s, 0.06, 0.01); s.p_mut(id).mood.joy = (s.p(id).mood.joy + 0.3).min(1.0); say(s, Topic::Laugh, r) }
            Ask::Joke => "I don't get it.".into(),
            Ask::Flirt if won => {
                feel(s, 0.05, 0.02);
                let t = s.p_mut(id).tie_mut(PLAYER, now);
                t.love = (t.love + 0.14).min(1.0);
                s.p_mut(id).mood.love = (s.p(id).mood.love + 0.35).min(1.0);
                say(s, Topic::Flirt, r)
            }
            Ask::Flirt => { feel(s, -0.04, 0.0); if s.p(id).partner != 0 { "I'm married. You knew that.".into() } else { "That's... no.".into() } }
            Ask::Date if won => { self.acts.push(Upshot::Date); let t = s.p_mut(id).tie_mut(PLAYER, now); t.love = (t.love + 0.10).min(1.0); feel(s, 0.06, 0.04); "Yes. Give me a moment to look like I meant to look like this.".into() }
            Ask::Date => "Not tonight.".into(),
            Ask::Marry if won => { self.acts.push(Upshot::Wed); "Yes. Yes, you idiot, yes.".into() }
            Ask::Marry => { feel(s, -0.03, 0.02); "Ask me again when I've stopped being frightened of the question.".into() }
            Ask::Child if won => { self.acts.push(Upshot::Kiss); "I do. I didn't know how to say it.".into() }
            Ask::Child => "Not yet. Ask me when the bell's been quiet for a year.".into(),
            Ask::Part => { s.part(id, PLAYER); self.over = true; "I know. I've known for a while.".into() }
            Ask::Insult => {
                feel(s, -0.18, -0.08);
                s.p_mut(id).mood.anger = (s.p(id).mood.anger + 0.4).min(1.0);
                s.slighted(id, PLAYER, "has been insulted by the traveller, to their face");
                let hot = s.p_mut(id).pheno().temper.aggro + s.p(id).mood.anger > 1.1;
                if hot && s.p(id).adult(&s.clock) { self.hostile = true; self.calmed = false; say(s, Topic::Threat, r) } else { say(s, Topic::Insult, r) }
            }
            Ask::Threaten if self.hostile => {
                if won { self.settle(s, false); say(s, Topic::Yield, r) } else { feel(s, -0.1, -0.1); self.acts.push(Upshot::Attack); self.over = true; say(s, Topic::Threat, r) }
            }
            Ask::Threaten if won => {
                let n = (s.p(id).coins * r.range(0.3, 0.8)).floor();
                s.p_mut(id).coins -= n;
                s.p_mut(PLAYER).coins += n;
                let at = s.p(PLAYER).at;
                s.deed(Deed::Robbed, PLAYER, id, town, None, String::new());
                s.wrong(Deed::Robbed, PLAYER, id, -0.6, at, &[]);
                let t = s.p_mut(id).tie_mut(PLAYER, now);
                t.fear = (t.fear + 0.5).min(1.0);
                self.acts.push(Upshot::Paid(n));
                self.over = true;
                // (in front of the very thing that was done to them, they say something else)
                match self.arms.yours.filter(|p| self.arms.out && s.p(id).flinches(&p.facts(), now) > 0.2) {
                    Some(p) => say(s, Topic::Arms(Say::Again, p.class.name().into()), r),
                    None => say(s, Topic::Yield, r),
                }
            }
            Ask::Threaten => { feel(s, -0.35, -0.4); let at = s.p(PLAYER).at; s.wrong(Deed::Trespass, PLAYER, id, -0.4, at, &[]); self.hostile = true; if s.p(id).role.armed() { self.acts.push(Upshot::Attack); self.over = true; } say(s, Topic::Threat, r) }
            Ask::Calm | Ask::Apologise if won => { feel(s, 0.10, 0.06); self.settle(s, true); "Fine. Fine! Just... stay where I can see you.".into() }
            Ask::Calm | Ask::Apologise => { s.p_mut(id).mood.anger = (s.p(id).mood.anger + 0.05).min(1.0); r.pick(&["Too late for that.", "Words.", "You should have said that before."]).to_string() }
            Ask::Pay if won => { s.p_mut(PLAYER).coins -= 15.0; s.p_mut(id).coins += 15.0; self.settle(s, true); "I never saw you.".into() }
            Ask::Pay => { feel(s, -0.05, -0.1); "You think that's what this is about?".into() }
            // (of these nobody is asked who does not know the answer: `coax`)
            Ask::Make | Ask::Whose | Ask::Before | Ask::Hurts | Ask::Want | Ask::Set | Ask::Vouch | Ask::Danger | Ask::NoOrder | Ask::Return | Ask::Mend | Ask::Fit | Ask::Off | Ask::Wake | Ask::Quiet | Ask::Free | Ask::Cost | Ask::Buy | Ask::SellOne | Ask::Theirs | Ask::Androids | Ask::Defend | Ask::Decry | Ask::Face | Ask::WhoseWas | Ask::GiveBack | Ask::Bail | Ask::Plead | Ask::Mill(_) | Ask::Does(_) => "I don't know what you mean.".into(),
            Ask::Bye => {
                self.over = true;
                if self.hostile && !self.calmed { self.acts.push(Upshot::Attack); say(s, Topic::Threat, r) } else { self.acts.push(Upshot::Leave); say(s, Topic::Bye, r) }
            }
        };
        let text = if s.p(id).made() { self.over_the_counter(s, c.ask, text, r) } else { text };
        self.said.push((false, little.unwrap_or(text)));
        if self.used.len() == 1 && !self.hostile {
            s.p_mut(id).remember(Memory { when: now, act: Deed::Talked, by: PLAYER, to: id, place: town, feel: 0.1, sure: 1.0, from: 0, note: String::new() });
        }
    }

    fn settle(&mut self, s: &mut Society, willing: bool) {
        self.calmed = true;
        self.acts.push(Upshot::StandDown);
        let p = s.p_mut(self.with);
        p.mood.anger *= 0.25;
        if !willing {
            p.mood.fear = (p.mood.fear + 0.4).min(1.0);
        }
    }
}

/// With a capital where a sentence begins.
pub fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
fn clock(h: f32) -> String {
    let h = h % 24.0;
    match h.round() as i32 { 0 | 24 => "midnight".into(), 12 => "noon".into(), n if n < 12 => format!("{n} in the morning"), n if n < 18 => format!("{} in the afternoon", n - 12), n => format!("{} at night", n - 12) }
}
pub fn compass(dx: i32, dz: i32) -> &'static str {
    let a = (dx as f32).atan2(-dz as f32).to_degrees().rem_euclid(360.0);
    ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"][((a + 22.5) / 45.0) as usize % 8]
}

/// What the player has come to be known as, in a town or in the world at large.
pub fn standing(s: &Society, town: Option<u16>) -> Vec<(&'static str, f32)> {
    let folk: Vec<&Person> = match town {
        Some(t) => s.towns[t as usize].folk.iter().map(|i| s.p(*i)).collect(),
        None => s.people.iter().skip(2).filter(|p| p.alive()).collect(),
    };
    // (of those who were made only such as have an opinion are counted: the others are not people whom one has still to get to know)
    let n = folk.iter().filter(|p| !p.made() || p.tie(PLAYER).is_some()).count().max(1) as f32;
    let (mut like, mut fear, mut love, mut known) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for t in folk.iter().filter_map(|p| p.tie(PLAYER)) {
        like += t.like;
        fear += t.fear;
        love += t.love;
        known += 1.0;
    }
    let me = s.p(PLAYER);
    let count = |a: Deed| me.memory.iter().filter(|m| m.act == a && m.by == PLAYER).count() as f32;
    let k = known.max(1.0);
    let mut v = vec![
        ("hero", (count(Deed::Saved) * 0.35 + count(Deed::Healed) * 0.12).min(1.0)),
        ("murderer", (count(Deed::Killed) * 0.4).min(1.0)),
        ("thief", (count(Deed::Stole) * 0.25).min(1.0)),
        ("thug", (count(Deed::Hit) * 0.12 + count(Deed::Shocked) * 0.10 + count(Deed::Shot) * 0.2).min(1.0)),
        ("heartbreaker", (love / k * 1.5 + count(Deed::Parted) * 0.2).min(1.0)),
        ("wayfarer", (count(Deed::Explored) * 0.1).min(1.0)),
        ("master builder", (count(Deed::Built) * 0.2).min(1.0)),
        ("well liked", (like / k).max(0.0)),
        ("despised", (-like / k).max(0.0)),
        ("feared", (fear / k).min(1.0)),
        ("wealthy", ((me.coins - 300.0) / 2000.0).clamp(0.0, 1.0)),
        ("stranger", (1.0 - known / n * 3.0).max(0.0)),
    ];
    v.retain(|x| x.1 > 0.12);
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;

    #[test]
    fn plain_words_are_understood() {
        for (t, a) in [("Who are you, then?", Some(Ask::Name)), ("Marry me!", Some(Ask::Marry)), ("What do you know about the machines?", Some(Ask::Machines)), ("I must go.", Some(Ask::Bye)), ("The moon is a rumbling cheese.", None)] {
            assert_eq!(meant(t), a, "{t}");
        }
    }

    #[test]
    fn people_have_things_to_say() {
        let mut s = world(5);
        let mut r = Rng::new(3);
        s.advance(s.clock.t + 300.0);
        let mut seen = std::collections::HashSet::new();
        let mut often: std::collections::BTreeMap<String, u32> = Default::default();
        for i in (20..2000).step_by(7) {
            let a = i as Id;
            let Some(b) = s.p(a).ties.iter().map(|t| t.who).find(|b| *b > 1) else { continue };
            let t = topic(&s, a, b, &mut r);
            let l = s.small_talk(a, b, &t, &mut r);
            assert!(!l.contains('{') && !l.is_empty(), "{t:?}: {l}");
            let k = reply(&s, b, a, &t, &mut r);
            let l2 = line(&s, b, a, &k, &mut r);
            assert!(!l2.contains('{'), "{k:?}: {l2}");
            if seen.len() < 9 && i % 91 == 6 || matches!(t, Topic::Tale(_)) && seen.len() < 9 {
                eprintln!("{} ({}): {l}\n    {} ({}): {l2}", s.p(a).given, s.p(a).role.title(), s.p(b).given, s.p(b).role.title());
            }
            *often.entry(l.clone()).or_default() += 1;
            seen.insert(l);
        }
        let mut v: Vec<_> = often.into_iter().collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1));
        eprintln!("{} different lines; said most: {:?}", seen.len(), &v[..3]);
        assert!(seen.len() > 170 && v[0].1 < 9, "only {} different lines", seen.len());
        // and what they say of their town is something true, in whole words
        for i in (30..3000).step_by(53) {
            let a = i as Id;
            let l = line(&s, a, 0, &Topic::Town, &mut r);
            assert!(!l.contains('{') && !l.contains("  "), "{l}");
            if i % 159 < 53 {
                eprintln!("{} ({}, {}): {l}", s.p(a).given, s.p(a).role.title(), s.land.history.places[s.p(a).town as usize].name);
            }
        }
    }

    #[test]
    fn children_are_spoken_to_as_children() {
        let mut s = world(5);
        s.people[1].died = None;
        let mut r = Rng::new(9);
        let of = |s: &Society, lo: f32, hi: f32| s.people.iter().skip(2).find(|p| p.alive() && !p.made() && (lo..hi).contains(&p.age(&s.clock))).expect("somebody that age").id;
        for (lo, hi, most) in [(1.0, 4.0, 3), (5.0, 12.0, 10)] {
            let kid = of(&s, lo, hi);
            let mut p = Parley::open(&s, kid, false, &mut r);
            let v = p.choices(&s);
            assert!(v.len() <= most && v.iter().all(|c| !matches!(c.ask, Ask::Flirt | Ask::Threaten | Ask::Insult | Ask::Trade | Ask::Join)), "{v:?}");
            for c in v.iter().filter(|c| c.ask != Ask::Bye) {
                p.say(&mut s, c, &mut r);
            }
            eprintln!("{:.0}: {:?}", s.p(kid).age(&s.clock), p.said.iter().map(|x| x.1.as_str()).collect::<Vec<_>>());
            assert!(!p.over);
            // typed in one's own words, it gets the answer it deserves
            let had = s.p(PLAYER).coins;
            p.say(&mut s, &Choice { ask: Ask::Threaten, text: "Or else.".into(), check: None }, &mut r);
            assert!(p.over && s.p(PLAYER).coins == had);
        }
        // ---- in a city that nobody has found nobody has been counted, little or grown, and there is nobody next door
        let c = s.clock;
        let city = (0..s.towns.len()).find(|t| s.land.history.places[*t].kept()).expect("a city that was never empty");
        let one = |s: &Society, lo: f32, hi: f32| s.towns[city].folk.iter().copied().find(|i| (lo..hi).contains(&s.p(*i).age(&c)));
        let grown = one(&s, 18.0, 90.0).expect("somebody grown");
        // (in a small one there may be nobody of that age just now)
        let little = one(&s, 4.0, 13.0).unwrap_or_else(|| {
            let i = *s.towns[city].folk.iter().rev().find(|i| **i != grown).expect("somebody else");
            s.p_mut(i).born = c.t - 9.0 * 48.0 * crate::time::DAY;
            i
        });
        let mut heard = std::collections::BTreeSet::new();
        for who in [grown, little] {
            for ask in [Ask::Machines, Ask::Neighbours] {
                for _ in 0..12 {
                    let mut p = Parley::open(&s, who, false, &mut r);
                    p.say(&mut s, &Choice { ask, text: "?".into(), check: None }, &mut r);
                    heard.insert((who, format!("{ask:?}"), p.said.last().expect("an answer").1.clone()));
                }
            }
        }
        eprintln!("{heard:?}");
        assert!(!heard.iter().any(|x| ["count", "They come", "that word", "worth talking about"].iter().any(|w| x.2.contains(w))), "{heard:?}");
        assert!(heard.iter().filter(|x| x.0 == grown).all(|x| patter::no_such_word().contains(&x.2.as_str()) || patter::no_way_on().contains(&x.2.as_str())), "{heard:?}");
        // (nor is it anything that a child there would tell one as a secret, or come out with for no reason)
        let v: Vec<String> = (0..60).flat_map(|_| [patter::small_answer(&s, little, Ask::Rumour, &mut r).expect("a secret"), line(&s, little, 0, &Topic::Small, &mut r)]).collect();
        assert!(!v.iter().any(|l| l.contains("they can count")), "{v:?}");
        let mut p = Parley::open(&s, grown, false, &mut r);
        assert!(p.choices(&s).iter().any(|c| c.ask == Ask::Neighbours));
        p.used.push(Ask::Neighbours);
        assert!(!p.choices(&s).iter().any(|c| c.ask == Ask::Neighbours), "there are no others to ask after");
    }

    #[test]
    fn an_angry_man_can_be_talked_down() {
        let mut s = world(5);
        let mut r = Rng::new(8);
        s.people[1].died = None;
        s.people[1].given = "Ash".into();
        s.people[1].born = s.clock.t - 25.0 * 48.0 * 1440.0;
        s.people[1].skills[Skill::Talk as usize] = 0.7;
        let id = (20..4000).find(|i| !s.p(*i).made() && s.p(*i).adult(&s.clock) && s.p(*i).role == Role::Guard).expect("a guard");
        let (mut calm, mut blows) = (0, 0);
        for _ in 0..200 {
            s.p_mut(id).ties.retain(|t| t.who != PLAYER);
            s.p_mut(id).mood.anger = 0.6;
            let mut p = Parley::open(&s, id, true, &mut r);
            for _ in 0..3 {
                let v = p.choices(&s);
                assert!(v.iter().all(|c| c.check.is_none_or(|(_, o)| (0.0..=1.0).contains(&o))));
                let c = v[0].clone();
                p.say(&mut s, &c, &mut r);
                if p.over || p.calmed {
                    break;
                }
            }
            if p.calmed { calm += 1 } else { blows += 1 }
            assert_eq!(p.calmed, p.acts.contains(&Upshot::StandDown));
        }
        eprintln!("talked down {calm}, not {blows}");
        assert!(calm > 60 && blows > 5);
        // and an ordinary chat has plenty to offer
        let p = Parley::open(&s, id, false, &mut r);
        let v = p.choices(&s);
        assert!(v.len() > 9);
        eprintln!("{:?}", v.iter().map(|c| c.text.as_str()).collect::<Vec<_>>());
        // no child is ever offered romance
        let kid = (20..9000).find(|i| { let a = s.p(*i).age(&s.clock); s.p(*i).alive() && a > 8.0 && a < 17.0 }).expect("a child");
        let k = Parley::open(&s, kid, false, &mut r);
        assert!(k.choices(&s).iter().all(|c| !matches!(c.ask, Ask::Flirt | Ask::Date | Ask::Marry | Ask::Child | Ask::Join)));
    }
}
