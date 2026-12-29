//! Everything that the great works make out of somebody, a row to each: what is taken for it, what it costs, what it does and how
//! well, what whoever is in it will not do, what they do without being asked, and what they are told about what they are.
//!
//! A row is called by its `id`, which is a word that never changes; so rows may stand in any order, and a new one goes in where it
//! belongs. What one of them does that no other does is in `acts.rs`; everything else asks at one door (`helps.rs`).

use crate::life::item::{self, Class, Stack};
use crate::world::props;
use rustc_hash::FxHashMap;
use std::sync::OnceLock;

/// The seven workshops, as they stand on the tabs of the order sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Line { Kennels, Plate, Parlour, Mews, Proof, Lamps, Glovers }

/// In what manner somebody is in a thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Way {
    /// on another body: they go about, and are found where they are
    Body,
    /// in a piece of furniture, as long as it stands
    Fixture,
    /// on wheels
    Wheels,
    /// not at all: it is a limb, or a plate
    Nobody,
    /// awake, in something that is carried or worn
    Awake,
}

/// What it is once it is out in the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goes {
    /// one of the service bodies, by the name of its model
    Walks(&'static [&'static str]),
    /// a thing in a bag: one of these
    Thing(&'static [u16]),
    /// clothes: all of these, by their names in the wardrobe
    Worn(&'static [&'static str]),
    /// a weapon of one of these kinds
    Arm(&'static [Class]),
    /// a piece of furniture, by its name
    Stands(&'static str),
    /// a vehicle, by the name of its make
    Rolls(&'static str),
}

/// What somebody might want of it: the questions that are asked at the one door (`helps.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Does { Open, Pick, Dig, Sew, Close, Lean, Fall, Rain, Bear, Light, Behind, Seek, Worth, Bench, Answer, Watch, Tell, Pull, Ride, Carry, Look }
impl Does {
    pub const ALL: [Does; 21] = [
        Does::Open, Does::Pick, Does::Dig, Does::Sew, Does::Close, Does::Lean, Does::Fall, Does::Rain, Does::Bear, Does::Light, Does::Behind, Does::Seek, Does::Worth, Does::Bench, Does::Answer, Does::Watch, Does::Tell, Does::Pull,
        Does::Ride, Does::Carry, Does::Look,
    ];
}

/// The fields of the chart they are drawn on before the first cut, from 1.
pub const FIELDS: [&str; 13] = ["", "who they are", "head", "eyes", "colour of the hair", "voice", "spine", "back", "coat", "left arm", "right arm", "shins", "wire and cell"];

pub struct Ware {
    pub id: &'static str,
    /// what people call it
    pub name: &'static str,
    pub line: Line,
    pub way: Way,
    /// coins; nought where it costs what it is worth
    pub fee: f32,
    /// of a hundred that the people of a town order, how many are these
    pub asked: f32,
    /// the fields that are taken for it
    pub takes: &'static [u8],
    /// and one arm besides, whichever there is (9 or 10)
    pub arm: bool,
    pub goes: Goes,
    pub does: &'static [Does],
    /// the number it is bought for, as it is in the third of five grades
    pub main: f32,
    /// the smaller that is, the better
    pub less: bool,
    /// the rest of what is measured about it, by name (`Ware::num`)
    pub more: &'static [(&'static str, f32)],
    /// what stands under its name on the sheet
    pub card: &'static str,
    /// what whoever is in it will not do, and what they do unasked
    pub refuses: &'static str,
    pub unasked: &'static str,
    /// what they are told: what they are, what comes to them of the world, what they can do, and what not
    pub is: &'static str,
    pub feels: &'static str,
    pub can: &'static str,
    pub cannot: &'static str,
    /// what they say. Where there is nobody in it, whoever has it says the first four, and the last is said by her whose limb it was,
    /// if she should come by
    pub says: [&'static str; 5],
}

use item::{BROLLY, HAND_LANTERN, HELVE_AXE, HELVE_HAMMER, HELVE_PICK, HELVE_SHOVEL, LATCHKEY, LODESTAR, STITCH, VALUER, WALKING_STICK};

pub static WARES: &[Ware] = &[
    // ---------------------------------------------------------------- the Kennels
    Ware {
        id: "hound", name: "hound", line: Line::Kennels, way: Way::Body, fee: 24.0, asked: 0.4, takes: &[2, 7, 9, 10], arm: false,
        goes: Goes::Walks(&["mutt"]), does: &[Does::Behind, Does::Seek],
        main: 2.4, less: false, more: &[("pace", 1.45), ("armour", 0.62), ("fights", 18.0), ("wakes", 14.0), ("old door", 9.0)],
        card: "Keeps the door at night, and whoever she follows by day.",
        refuses: "anybody she was fond of", unasked: "one night in nine she lies across her old door",
        is: "You go on all fours. The legs behind are a hound's; the ones in front are your own arms, and you go on the flats of your own hands. The plate over your ribs is your own back.",
        feels: "You see ahead of you from as high as a table, and hear a strange step at fourteen metres. The ground is cold in the morning.",
        can: "run faster than anybody born, follow, lie across a door, stand in somebody's way, take hold of whoever you are sent at, find a person by something of theirs, speak, refuse",
        cannot: "stand up, sit on a chair, hold a cup",
        says: ["I was tall, once. I could reach the top shelf.", "Behind you. Two. One of them is holding his breath.", "That is his glove. He went left. This way.", "Not him. He used to hold the door for me.", "I had a chair. I keep going to sit on it."],
    },
    Ware {
        id: "burden", name: "burden", line: Line::Kennels, way: Way::Body, fee: 22.0, asked: 0.4, takes: &[2, 7, 9, 10], arm: false,
        goes: Goes::Walks(&["burro"]), does: &[Does::Carry],
        main: 3.2, less: false, more: &[("places", 24.0), ("pace", 0.92), ("force", 45.0), ("stops", 40.0), ("gives", 0.5)],
        card: "Twenty-four places that come along, up stairs too.",
        refuses: "one of the baskets", unasked: "counts",
        is: "You carry. The legs under you are a pack animal's; the plate that the baskets hang on is your own back, and what holds the two lids shut is your own two hands.",
        feels: "You know every weight in the baskets, and when one is taken out. Stairs you feel in the back.",
        can: "carry three times what a person does, follow, go home with all of it and wait, open for whoever has your papers, keep shut for anybody else, speak, refuse",
        cannot: "use your hands for anything but the lids, go nearer than forty metres to a scrap works",
        says: ["Twenty-three are full. The other one is your lunch.", "Left basket, under the lamp. No, under it.", "Thank you. That was the heavy one.", "Not that street. It is four minutes longer. I have walked it.", "I used to carry trays. It is the same, only the corridor has no end."],
    },
    Ware {
        id: "scout", name: "scout", line: Line::Kennels, way: Way::Body, fee: 28.0, asked: 0.3, takes: &[2, 7], arm: false,
        goes: Goes::Walks(&["bead"]), does: &[Does::Look],
        main: 60.0, less: false, more: &[("pace", 7.8), ("looks", 4.0), ("back", 45.0), ("tells", 6.0), ("cell", 0.1), ("weight", 7.0), ("view", 180.0), ("height", 8.0)],
        card: "Goes and looks, and comes back and says.",
        refuses: "the works", unasked: "says good evening to people she knows",
        is: "You hang in the air, in the middle of four rings, on two hoops that keep you level. Under you, for a shield, is your own back, beaten small. There is nothing else of you.",
        feels: "You see what is under you as far as you ever could. Wind you feel as a push.",
        can: "go where somebody points, look round, come back and tell what you saw, stay, speak, refuse",
        cannot: "touch anything, go up a stair, lie down",
        says: ["There are four of them, and one is asleep.", "She has put a plant where I used to stand.", "Do not look down. I do not either.", "I have looked. You wanted it to be somebody else.", "I can see our kitchen from up here. They have moved the table."],
    },
    Ware {
        id: "orderly", name: "orderly", line: Line::Kennels, way: Way::Body, fee: 30.0, asked: 0.4, takes: &[2, 7, 9, 10], arm: false,
        goes: Goes::Walks(&["kidney"]), does: &[Does::Close],
        main: 0.7, less: false, more: &[("reach", 4.0), ("dressings", 6.0), ("knits", 1.3), ("round", 21.0)],
        card: "Dresses whoever is worst, and writes down how they slept.",
        refuses: "to leave whoever one has shot", unasked: "writes down how one has slept",
        is: "You go on a stand with wheels, between two bottles. The hands are your own, scrubbed to the wrist. The shield behind the bottles is your own back, and on the back of the chart is your own card from the scales.",
        feels: "You hear breathing through a wall, and know who is worst.",
        can: "dress a wound, six a day, sit by a bed, go round the house at nine, call up a stair, speak, refuse",
        cannot: "go up a stair, sit down, be ill",
        says: ["Hold still. I have only the two hands.", "Your arm can wait. His cannot.", "This will sting. I am told.", "You slept four hours. I have written five, to be kind.", "Who sees to me? No. I only wondered."],
    },
    // (a post, with hours: any of the other service bodies, by its own work)
    Ware {
        id: "post", name: "post, with hours", line: Line::Kennels, way: Way::Body, fee: 18.0, asked: 0.3, takes: &[2, 7], arm: false,
        goes: Goes::Walks(&["gutterbrush", "skimmer", "pathfinder", "topiary", "pane", "tetanus", "drain", "pathlight", "samovar", "parcel", "plug", "dewey", "binny", "sandwich", "nickel", "wick"]), does: &[],
        main: 1.0, less: false, more: &[],
        card: "A situation, with hours.",
        refuses: "nothing that is in its hours", unasked: "begins before anybody is up",
        is: "You have a post now, and the body that goes with it. The plate on it is your own back.",
        feels: "You feel what that body feels: a floor, a kerb, a load.",
        can: "do the work of that body, speak, refuse",
        cannot: "do any other",
        says: ["I was a governess. It is the same, only nearer the ground.", "It is all written down. Seven to seven, and Sunday the brass.", "They asked what I could do. They did not write it down.", "I know this street. I know it from higher up.", "You need not step round me. People do not."],
    },
    // ---------------------------------------------------------------- the Plate Room
    Ware {
        id: "shellback", name: "shellback", line: Line::Plate, way: Way::Nobody, fee: 12.0, asked: 8.0, takes: &[7, 9, 10, 11], arm: false,
        goes: Goes::Worn(&["backplate", "shinplates", "armplates"]), does: &[Does::Bear],
        main: 0.70, less: false, more: &[("shins", 0.60), ("forearms", 0.50), ("labour back", 0.85), ("labour shins", 0.80), ("labour forearms", 0.70), ("labour slower", 1.0 / 12.0), ("china", 0.45)],
        card: "A back in front of one's own front. Three pieces.",
        refuses: "", unasked: "ticks as it cools, always in the same order",
        is: "It is a back, two shins and two forearms, beaten over a last and worn on the other side. There is nobody in it.",
        feels: "", can: "", cannot: "",
        says: ["That dent is from our kitchen door. I never had it mended.", "He walked up to me, and all I saw was my aunt's Beatrix, walking away.", "It is a bit high in the shoulder. Somebody stood straighter than I do.", "They ask one which side is the front. I had to think.", "It suits you. I always stooped."],
    },
    Ware {
        id: "brolly", name: "brolly", line: Line::Plate, way: Way::Nobody, fee: 9.0, asked: 15.0, takes: &[8], arm: true,
        goes: Goes::Thing(&[BROLLY]), does: &[Does::Fall, Does::Rain],
        main: 4.5, less: true, more: &[("opens", 6.0), ("glide", 0.75), ("hurts", 10.2), ("before rain", 600.0)],
        card: "Opens by itself. One does not have to hold on.",
        refuses: "", unasked: "opens ten minutes before it rains",
        is: "It is a hand on an iron stick, under a coat that has been cut in eight. There is nobody in it.",
        feels: "", can: "", cannot: "",
        says: ["Whose coat is that? I know that coat.", "In the shop it let go of me and took her hand.", "There was a tram ticket in the pocket.", "It holds a little tighter near stairs. She had looked after somebody who fell.", "It is the same coat. They have only turned it."],
    },
    Ware {
        id: "hindsight", name: "hindsight", line: Line::Plate, way: Way::Awake, fee: 12.0, asked: 3.0, takes: &[1, 3, 9, 10, 12], arm: false,
        goes: Goes::Worn(&["hindsight"]), does: &[Does::Behind, Does::Bear],
        main: 40.0, less: false, more: &[("armour", 0.50), ("follows", 6.0), ("loud", 0.3), ("late", 2.0), ("dull", 0.3)],
        card: "Looks the other way, for whoever has it on.",
        refuses: "to give herself away", unasked: "tells one who has turned round after one in the street",
        is: "You are a leather cap. The two plates over the ears of whoever wears you are your own shoulders. Your eyes sit side by side in a slot of brass at the back of it, and look the other way.",
        feels: "You see everything that is behind whoever wears you, to forty metres, and nothing that is before them. Your eyes are open while theirs are shut.",
        can: "say who follows, who draws, who aims, who comes up quietly, say nothing, lie, refuse",
        cannot: "turn round, see where you are being taken, shut your eyes",
        says: ["Grey coat. Since the bridge. He has stopped because you stopped.", "Do not turn round. He would like you to turn round.", "You are asleep and I am not. There is somebody on the stairs.", "You see where we are going, and I see where we have been. It is fair.", "That is our street. It is getting smaller."],
    },
    // ---------------------------------------------------------------- the Parlour
    Ware {
        id: "doorward", name: "doorward", line: Line::Parlour, way: Way::Fixture, fee: 18.0, asked: 0.4, takes: &[2], arm: true,
        goes: Goes::Stands("doorward"), does: &[Does::Answer],
        main: 8.0, less: false, more: &[("likes", 0.35), ("keeps", 9.0), ("till", 0.2)],
        card: "Answers the door, and says that nobody is in.",
        refuses: "to say it to anybody who is crying", unasked: "lets in whoever she likes when one is out",
        is: "You are the box beside a door. Your head is behind the flap. The handle is your own hand: whoever is let in has shaken it.",
        feels: "You see the step and whoever stands on it. You feel every hand that takes yours, and which of them are cold.",
        can: "ask who it is, draw the bolt, say that nobody is in, hold on to a hand, remember the last nine who came, speak, refuse",
        cannot: "go through the door, see what is behind you in the house",
        says: ["Who is it, and does anybody expect you?", "They are in. They said to say that they are not.", "The same man as on Monday. He has changed his hat.", "You have cold hands. There are gloves for that.", "I said that you were ill. You might cough when you go past the window."],
    },
    Ware {
        id: "nightwatch", name: "night watch", line: Line::Parlour, way: Way::Fixture, fee: 15.0, asked: 6.0, takes: &[2], arm: true,
        goes: Goes::Stands("night watch"), does: &[Does::Watch],
        main: 60.0, less: false, more: &[("loud", 160.0), ("wakes", 29.0), ("starts", 96.0), ("tells", 90.0), ("from", 21.0), ("until", 4.5), ("post", 1.7)],
        card: "Is awake, so that nobody else has to be.",
        refuses: "to ring for whoever is running from the works", unasked: "says the hour if one lies awake",
        is: "You are a watch post where two paths meet: an iron post, a little roof out of your own two shoulders, your head under it, and one arm with a bell rope in the hand. You turn once in a minute.",
        feels: "You see to sixty metres, by night too, everything that comes. You feel the rope.",
        can: "ring, call from which side they come, say the hour, let somebody sleep, speak, refuse",
        cannot: "sleep, leave the post, come in",
        says: ["Something large, by the beans. It has stopped. It is listening too.", "It was a fox. I let you sleep. I am telling you now, because I should want to be told.", "Two o'clock, and nothing. That is a good two o'clock.", "Wake up. Please wake up. Wake up!", "I rang. Nobody came. I rang again. I have the one arm."],
    },
    Ware {
        id: "journeyman", name: "journeyman", line: Line::Parlour, way: Way::Fixture, fee: 22.0, asked: 0.3, takes: &[2, 9, 10], arm: false,
        goes: Goes::Stands("journeyman"), does: &[Does::Bench],
        main: 5.0, less: false, more: &[("reach", 2.2), ("better", 1.0), ("deft", 1.1), ("hour", 3600.0)],
        card: "Goes on working while one sleeps.",
        refuses: "hooks, cuffs and collars", unasked: "finishes what one has begun and left lying",
        is: "You are clamped to the back edge of a bench. Your two arms come out of the wood, elbows on the board; your head is on a bent iron neck above them, under a shade that was your shoulder.",
        feels: "You feel whatever lies under your hands: the grain, the edge, how warm it is.",
        can: "help whoever works there, make what has been left to you, one thing an hour, push bad wood back over the edge, speak, refuse",
        cannot: "let the bench go, reach further than the board",
        says: ["Not with that.", "Hold it the other way. No. Give it here.", "Four, while you slept. The fifth wants better wood.", "You measured once. I can tell.", "It is good. Put it where somebody sees it."],
    },
    Ware {
        id: "wireless", name: "wireless", line: Line::Parlour, way: Way::Fixture, fee: 16.0, asked: 0.4, takes: &[2], arm: true,
        goes: Goes::Stands("wireless"), does: &[Does::Tell],
        main: 9.0, less: false, more: &[("names", 21.0 + 5.0 / 60.0), ("dial", 11.0)],
        card: "The news at seven and at seven, and at five past nine the names.",
        refuses: "to read a name out to whoever signed for it", unasked: "turned down, she goes on and moves her lips",
        is: "You are a cabinet on somebody's shelf. Your head is in the lit arch at the front, and the arch is your own shoulder. The hand at the side that turns the knob is yours.",
        feels: "What happens in the town comes to you as a voice, and you say it after it. You see the room.",
        can: "read the news, hum, break off to warn, turn yourself down, read the names, tell one of your own days when somebody turns the dial to it, speak, refuse",
        cannot: "choose what is in the news, go to where it happens",
        says: ["That was the news. I have left out one thing. Ask me when they have gone to bed.", "It is five past nine. On the Line tonight: Marigold. Halcyon. One who will not say.", "And now a little music. I am afraid it is me.", "You have turned to the summer. We had a boat.", "There is somebody at the back door. I am not reading that. It is so."],
    },
    // ---------------------------------------------------------------- the Mews
    Ware {
        id: "roadster", name: "roadster", line: Line::Mews, way: Way::Wheels, fee: 48.0, asked: 0.4, takes: &[2, 9, 10, 12], arm: false,
        goes: Goes::Rolls("roadster"), does: &[Does::Ride],
        main: 8.6, less: false, more: &[("willing", 0.25), ("brakes", 0.4), ("holds", 8.0), ("likes", 0.35), ("days", 5.0), ("stops", 40.0), ("knock", 4.0)],
        card: "Two wheels, and she pushes.",
        refuses: "to pass the works", unasked: "the wheel ticks her eight notes",
        is: "You are a pair of wheels. The frame between them is your own two arms, side by side, the hands shut one over the other round the steering, under your own chin. Your head is before the handlebar and looks at the road. The spokes are your own wire.",
        feels: "You feel the road through your arms, and whoever rides as a weight. The wind is in your hair.",
        can: "push, brake, light the road, call out to whoever steps before you, hold the brake against a stranger, go home by yourself at night, speak, refuse",
        cannot: "go up a stair, let go, look behind you",
        says: ["Good morning. I am outside. It is only me.", "Kerb. Left. Your left.", "That was our street. It is quicker the other way.", "This is not the one I belong to. Stop him, somebody!", "I never learnt to ride one. It turns out that one only has to hold on."],
    },
    Ware {
        id: "backbone", name: "backbone", line: Line::Mews, way: Way::Nobody, fee: 12.0, asked: 0.3, takes: &[6, 12], arm: false,
        goes: Goes::Arm(&[Class::Whip]), does: &[],
        main: 16.0, less: false, more: &[("pace", 0.95), ("reach", 4.4), ("disarms", 0.35), ("startles", 15.0), ("labour", 22.0), ("labour pace", 1.2), ("bones", 14.0)],
        card: "Fourteen bones on a wire.",
        refuses: "", unasked: "hangs straight when somebody comes into the room",
        is: "It is fourteen vertebrae on a cord of their own wire, and the ball of a shoulder to hold it by. There is nobody in it.",
        feels: "", can: "", cannot: "",
        says: ["That is the one she always complained of. Third from the top.", "It makes the noise she made on the stairs.", "Put it away when Mother visits. She was fond of her.", "It lies very straight, for a whip.", "That is my back. Do not leave it in the wet."],
    },
    // ---------------------------------------------------------------- the Proof House
    Ware {
        id: "sidearm", name: "sidearm", line: Line::Proof, way: Way::Awake, fee: 0.0, asked: 0.4, takes: &[1, 3, 10, 12], arm: false,
        goes: Goes::Arm(&[Class::Pistol, Class::Revolver, Class::Pistol, Class::Shotgun, Class::Pistol]), does: &[Does::Pull],
        main: 1.4, less: true, more: &[("shaky", 1.3), ("steady", 0.5), ("quick", 0.6), ("likes", 0.30), ("governed", 0.34), ("struck", 20.0), ("twice", 4.0), ("child", 2.0), ("signed", 14.0), ("by herself", 40.0)],
        card: "One holds it by the hand. The hand has to agree.",
        refuses: "whom she likes, whoever was born, and always anybody who is not grown", unasked: "remembers whom she has hit",
        is: "You are your own right forearm. The barrel goes through it. The wrist is bent under a cuff of brass, and your hand is what whoever has you holds on to. Where others wear a watch is one of your eyes, and its lid is the hammer.",
        feels: "When you are cocked you see what stands before the barrel. You feel their hand in yours, and whether it shakes.",
        can: "close your hand, or not, say who that is, warn, remember, speak, refuse",
        cannot: "aim, put yourself down, look away once you are cocked",
        says: ["That is a person.", "It is my hand. It is your reason.", "I know her. She waters the plants on the stairs.", "Not him. He brought me here, and that would be too quick.", "I did not want to. I should like that to be known."],
    },
    Ware {
        id: "longeye", name: "longeye", line: Line::Proof, way: Way::Awake, fee: 0.0, asked: 0.3, takes: &[1, 3, 10, 12], arm: false,
        goes: Goes::Arm(&[Class::Long]), does: &[Does::Pull],
        main: 3.4, less: false, more: &[("least", 2.2), ("most", 5.0), ("names", 0.8), ("waits", 1.5), ("steady", 0.5), ("likes", 0.30), ("governed", 0.34), ("struck", 20.0), ("twice", 4.0), ("child", 2.0)],
        card: "Says who that is, every time, before.",
        refuses: "whom she likes, whoever was born, and always anybody who is not grown", unasked: "says when one ought to leave it",
        is: "You are your own right arm, whole. The shoulder lies against theirs; the barrel goes through your forearm and comes out over your hand, and that lies open under it, for theirs to rest on. One of your eyes is in the brass tube, behind a lid.",
        feels: "You see small and far, and only that: a window, a face, what somebody is eating.",
        can: "say who that is and how far and what they are doing, shut the lid, hold still, hold your breath with whoever has you, speak, refuse",
        cannot: "see anything near, look away",
        says: ["Two hundred and ten. That is Ferris, from the dairy. He is eating an apple.", "There is a child at the window. I am shut. I stay shut till it goes.", "Nobody. It is a post. You were going to shoot a post.", "He has seen the glass. He is waving. He takes us for somebody he knows.", "I used to read to them. Small print. They said I had the eyes for it."],
    },
    Ware {
        id: "helve", name: "helve", line: Line::Proof, way: Way::Nobody, fee: 7.0, asked: 14.0, takes: &[], arm: true,
        goes: Goes::Thing(&[HELVE_PICK, HELVE_SHOVEL, HELVE_AXE, HELVE_HAMMER]), does: &[Does::Dig],
        main: 6.4, less: false, more: &[("labour", 8.4), ("twice", 4.0), ("blow", 20.0), ("pick", 22.0)],
        card: "Pick, shovel, axe or hammer. Every fourth stroke is hers.",
        refuses: "", unasked: "goes on holding when one puts it down",
        is: "It is an arm, straight, with the fist shut round the iron. There is nobody in it.",
        feels: "", can: "", cannot: "",
        says: ["You have only to get it started. It does the rest.", "Basalt's, that is. One can tell by the swing.", "I shook that hand at the christening.", "It stops at four. I have not found out how.", "That is my good arm. It pulls a little to the left."],
    },
    // ---------------------------------------------------------------- the Lamp Room
    Ware {
        id: "lantern", name: "lantern", line: Line::Lamps, way: Way::Awake, fee: 10.0, asked: 13.0, takes: &[1, 3, 9, 10, 12], arm: false,
        goes: Goes::Thing(&[HAND_LANTERN]), does: &[Does::Light],
        main: 9.0, less: false, more: &[("half", 4.0), ("shuts", 0.3), ("hides", 12.0), ("behind", 6.0), ("town", 0.3), ("outside", 0.5), ("nights", 3.0), ("worth", 6.0)],
        card: "A light one can carry, and not alone in the dark.",
        refuses: "chest", unasked: "burns low while one sleeps",
        is: "You are a lantern. The two hands round the glass are your own. In the glass are your two eyes, and the light comes from behind them.",
        feels: "You see what your light falls on, and no further. You feel the hand that carries you, and what the wind does.",
        can: "open, half shut, shut, turn to somebody, turn away from them, speak, say nothing, refuse",
        cannot: "go anywhere, see yourself",
        says: ["There. Behind the coats. Do not be loud with them.", "I was afraid of the dark. It is better from in here.", "Step. And one more. Good.", "I can see as far as you can and no farther. It is me that it comes from.", "Could we go home by the river? There is more to look at, lit."],
    },
    Ware {
        id: "lodestar", name: "lodestar", line: Line::Lamps, way: Way::Awake, fee: 11.0, asked: 3.0, takes: &[1, 3, 12], arm: false,
        goes: Goes::Thing(&[LODESTAR]), does: &[Does::Seek],
        main: 6.0, less: true, more: &[("far", 2000.0), ("near", 50.0), ("lies", 0.1), ("for them", 0.5), ("for you", 0.4)],
        card: "Points to one person, wherever they are.",
        refuses: "by pointing somewhere else", unasked: "turns back to whoever paid to have her gone",
        is: "You are a compass, and the needle is one of your eyes, in oil, in a case of brass as large as a palm. Round the rim, where others have the points, are eleven of your days.",
        feels: "You know where one person is, as one knows where one's own hand is in the dark. You see little: the lid, the palm, a face bent over you.",
        can: "turn to somebody you have met, lie, tremble, hold still, speak, say nothing",
        cannot: "stop knowing where they are, call them",
        says: ["That way. Since yesterday always that way.", "She is asleep. It has gone quite still.", "North? If you like. It is over there. It is of no interest.", "I do not know where she is. No. I do not know.", "He is coming nearer. What did you tell him?"],
    },
    Ware {
        id: "valuer", name: "valuer", line: Line::Lamps, way: Way::Awake, fee: 12.0, asked: 4.0, takes: &[1, 3, 12], arm: false,
        goes: Goes::Thing(&[VALUER]), does: &[Does::Worth],
        main: 20.0, less: true, more: &[("till", 5.0), ("looks", 1.2), ("trade", 0.25)],
        card: "Knows what a thing is worth, and whose it was.",
        refuses: "to value people", unasked: "clicks before one has asked, if one is about to be a fool",
        is: "You are on somebody's wrist, over the sleeve. You are one eye behind a slot in brass, three wheels with figures, and eleven beads along the strap.",
        feels: "You see what is held up to you, close, better than you ever saw anything.",
        can: "say what it is worth, how worn, whose it was, click once for yes, twice for no, three times for a lie, shut the lid, speak, refuse",
        cannot: "see further than an arm's length, hold it yourself",
        says: ["Eleven. He will ask nineteen and look hurt.", "That was a wedding ring, twice.", "Stolen. Not by him. He does not know, and you are about to tell him.", "That was the arm of somebody called Bess. It is well made. So was she.", "I was fourteen coins and a lamp. I have it in writing."],
    },
    // ---------------------------------------------------------------- the Glovers
    Ware {
        id: "latchkey", name: "latchkey", line: Line::Glovers, way: Way::Nobody, fee: 8.0, asked: 9.0, takes: &[], arm: true,
        goes: Goes::Thing(&[LATCHKEY]), does: &[Does::Open, Does::Pick],
        main: 0.45, less: false, more: &[("deft", 0.45), ("most", 0.98), ("doors", 4.0), ("wrong", 0.25), ("lock days", 3.0), ("lock fee", 6.0)],
        card: "The doors she had a key to. Not to be copied.",
        refuses: "", unasked: "the hand opens before one of its doors, a step too early",
        is: "It is a hand on an iron ring, with a bit let into the end of every finger. There is nobody in it.",
        feels: "", can: "", cannot: "",
        says: ["Is that you, {name}? You are late.", "Leave the light, I am still up.", "That is our door, and that is {her}'s hand.", "We never took it from her. One does not think of it.", "That one I never had a key to. I was let in."],
    },
    Ware {
        id: "stitch", name: "stitch", line: Line::Glovers, way: Way::Nobody, fee: 8.0, asked: 9.0, takes: &[], arm: true,
        goes: Goes::Thing(&[STITCH]), does: &[Does::Sew, Does::Close],
        main: 0.8, less: false, more: &[("initials", 0.2)],
        card: "Mends by day what one wears, and by night what it finds.",
        refuses: "", unasked: "mends one garment in the house by night",
        is: "It is a hand on a foot of brass, with a needle in it. There is nobody in it.",
        feels: "", can: "", cannot: "",
        says: ["One can hardly see where it was. Only that the thread is red. Nobody has red thread.", "Give it a collar to turn, or it starts on the curtains.", "The seams are straighter than when she did it. She used to talk.", "It bites it off. I do not know what with.", "Look at the corners. I was never any good at corners."],
    },
    Ware {
        id: "stick", name: "stick", line: Line::Glovers, way: Way::Nobody, fee: 5.0, asked: 12.0, takes: &[], arm: true,
        goes: Goes::Thing(&[WALKING_STICK]), does: &[Does::Lean],
        main: 0.62, less: false, more: &[("blow", 16.0)],
        card: "One takes it by the hand, and it takes one's.",
        refuses: "", unasked: "squeezes back on the stairs",
        is: "It is an arm, straight, with an iron foot, and the hand on top is open. There is nobody in it.",
        feels: "", can: "", cannot: "",
        says: ["It knows the way to the park. I only come along.", "It waits at kerbs. I was never any good at kerbs.", "You can let go of it on the stairs. It does not let go of you.", "She was always telling me to get out more.", "He always walked too fast. That is right. Like that."],
    },
];

/// The row that is called so.
pub fn ware(id: &str) -> Option<&'static Ware> {
    static M: OnceLock<FxHashMap<&'static str, usize>> = OnceLock::new();
    M.get_or_init(|| WARES.iter().enumerate().map(|(i, w)| (w.id, i)).collect()).get(id).map(|i| &WARES[*i])
}

impl Ware {
    /// Another of its numbers, by name; nought if it has none of that name.
    pub fn num(&self, name: &str) -> f32 {
        self.more.iter().find(|n| n.0 == name).map_or(0.0, |n| n.1)
    }
    /// The number it is bought for, in a piece of such a grade, from 1 to 5.
    pub fn bold(&self, grade: u8) -> f32 {
        if self.less { self.main / ease(grade) } else { self.main * ease(grade) }
    }
    /// Is anybody in it?
    pub fn awake(&self) -> bool {
        self.way != Way::Nobody
    }
    /// What it can be, lying in a bag: every item that is this and nothing else. (A weapon is of a kind that others are of too: there
    /// it is the number that says it.)
    pub fn items(&self) -> Vec<u16> {
        match self.goes {
            Goes::Thing(v) => v.to_vec(),
            Goes::Worn(v) => v.iter().filter_map(|n| crate::body::wardrobe::def(n)).map(|d| item::WEAR0 + d).collect(),
            Goes::Stands(n) => fixture(n).map(item::goods).into_iter().collect(),
            _ => vec![],
        }
    }
    /// What it costs new, for whoever does not get it at the fee; what a weapon is worth is its own affair.
    pub fn price(&self, s: &Stack) -> f32 {
        if self.fee > 0.0 { self.fee } else { s.facts().map_or(90.0, |f| f.value) }
    }
}

/// The piece of furniture of that name, if there is one.
fn fixture(name: &str) -> Option<u16> {
    props::DEFS.iter().position(|d| d.name == name).map(|k| k as u16)
}

/// By how much a grade, from 1 to 5, moves the number something is bought for.
pub fn ease(grade: u8) -> f32 {
    0.70 + 0.10 * grade.clamp(1, 5) as f32
}
/// One grade, on the three scales that there are: wear of a thing in a bag (1 fine .. 5 ruined), the grade of a limb, and that of a weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scales {
    pub q: u8,
    pub limb: u8,
    pub arm: u8,
}
pub fn scales(grade: u8) -> Scales {
    let g = grade.clamp(1, 5);
    Scales { q: 6 - g, limb: g, arm: g - 1 }
}

fn by_item() -> &'static FxHashMap<u16, usize> {
    static M: OnceLock<FxHashMap<u16, usize>> = OnceLock::new();
    M.get_or_init(|| WARES.iter().enumerate().flat_map(|(i, w)| w.items().into_iter().map(move |k| (k, i))).collect())
}
/// Which row an item belongs to, if it is something that only the works make.
pub fn of_item(id: u16) -> Option<&'static Ware> {
    // (asked of every stack in sight: most are told apart by their number alone)
    if id < item::LATCHKEY && item::prop_of(id).is_none() {
        return None;
    }
    by_item().get(&id).map(|i| &WARES[*i])
}
pub fn is_ware(id: u16) -> bool {
    of_item(id).is_some()
}
/// Is it one of the pieces of furniture that somebody is in? (They have their number for the number of their copy.)
pub fn is_fixture(id: u16) -> bool {
    item::prop_of(id).is_some() && is_ware(id)
}
pub fn is_fixture_prop(kind: u16) -> bool {
    is_fixture(item::goods(kind))
}

/// What anybody gives for one that has been somebody's already: never more than six tenths of what it cost to order, so that nobody grows rich
/// by ordering; and the less the worse it is.
pub fn resale(s: &Stack) -> f32 {
    let grade = 6 - s.q.clamp(1, 5);
    let new = match of_item(s.id) {
        // (what is worn is ordered as one, and comes in pieces)
        Some(w) => w.price(s) / if let Goes::Worn(v) = w.goes { v.len() as f32 } else { 1.0 },
        None => s.facts().map_or(12.0, |f| f.value),
    };
    0.6 * new * [0.35, 0.55, 0.75, 0.90, 1.0][grade as usize - 1]
}
