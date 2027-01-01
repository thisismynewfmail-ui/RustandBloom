//! What is said in a nest, and about it: by those it has, in whatever they have been made into ([`said`]), what a language model is told who speaks for one of them ([`straits`]), and what stands on the plate beside
//! somebody ([`plate`]).

use super::{At, Form, Nest, Works};
use crate::life::fast::{Ache, Say, Way};
use crate::life::person::{Deed, Id, PLAYER, Role};
use crate::life::society::Society;
use crate::time::{DAY, HOUR};

/// What somebody remembers of being fetched. (It is put after "I was taken:", and told on.)
pub const FETCHED: [&str; 12] = [
    "his hand was as cold as the pump",
    "he smiled, and his eyes did not know about it",
    "it was below nought and I could see my breath, and I could not see his",
    "it said my mother's name, and her mother's, and then one I had never heard",
    "there was a light over the road, and not a sound with it",
    "he had been so kind, and he had never once blinked",
    "the dogs would not come near him, and I laughed at them",
    "something went round my neck that was warm, and it knew which way I meant to run",
    "he took his face off when we were over the hill, as one takes off a hat",
    "they took my shoes first, and folded my stockings",
    "it counted my teeth, and it was pleased",
    "I had met him twice, and the other one was in the next town all the while",
];

/// What there is to be said by somebody a nest has.
pub fn said(s: &Society, nest: &Nest, a: Id, b: Id, k: Say) -> Vec<&'static str> {
    let Some(h) = nest.held.get(&a) else { return vec!["Which way is out?", "Is there anybody behind us?"] };
    let days = ((s.clock.t - h.gone) / DAY) as f32;
    let by_you = b == PLAYER;
    let mut v: Vec<&'static str> = vec![];
    // ---- what goes with where they are
    match h.at {
        At::Rack(_) => match k {
            Say::Way(Way::Look) => v.extend(["It goes round. That's the stair again. That's the third time, the stair.", "There's one in front and one behind, and none of us can turn round.", "Down there. That's tables. There are people at the tables.", "It slows down before the arches. That's where they take one off."]),
            Say::Way(Way::Shout) => v.extend(["You down there! YOU! Stop the rail!", "Is anybody at the switch? Stop it! STOP it!"]),
            Say::Way(Way::Warn) => v.extend(["Keep back from the arches!", "Don't let them see you! Get off the floor, it FEELS you!"]),
            Say::Way(Way::Count) => v.extend(["Seventy-three hooks. Thirty-one empty. Seventy-three.", "Stair, tables, choir, dark. Stair, tables, choir, dark."]),
            Say::Way(Way::Plead) if by_you => v.extend(["Please. There must be a lever. Please find the lever.", "Lift me off. I weigh nothing any more. Please."]),
            Say::Way(Way::Rest) => v.push("One gets used to swinging. That's a dreadful thing to be able to say."),
            _ => {}
        },
        At::In(w) => match k {
            Say::Way(Way::Look | Way::Dazed) => v.extend(match w {
                Works::Count => vec!["It's only weighing me. It's only weighing me.", "It's reading something. There's nothing written on me."],
                Works::Table => vec!["Those are MINE. Give that back.", "Leave the ring. Leave the ring. Take the rest and leave the ring."],
                Works::Turn => vec!["Why are my knees up here? Why can't I put my knees down?", "It's turning. It's winding something round me."],
                Works::Square => vec!["The walls are coming in. All four. They're coming in!", "I can't straighten. I can't STRAIGHTEN."],
                Works::Roll => vec!["There's something coming up behind my back. It's warm. It's SOFT.", "I can't get my hands off it."],
                Works::Set => vec!["That's up to my knees. It's setting. It's up to my KNEES.", "Another ring. Another one. Don't. Don't put on another one."],
                Works::Glass => vec!["What's that over me? Is that a bell?", "It's so bright. It's so bright, and I can't look up."],
                Works::Crown => vec!["Not my head. Not my head.", "There's somebody else in here. There's somebody else thinking in here."],
                Works::Tap => vec!["What's in the hose? Is that me in the hose?", "It's cold where it goes in, and it's warm where it comes back."],
                Works::Fit => vec!["It breathes. It breathes, and I have to breathe with it."],
                Works::Thread => vec!["My hands are going round. I'm not doing that. I'm NOT DOING THAT."],
                Works::Helm => vec!["My leg moved. I didn't move it.", "No. No, no. I can feel it looking for my feet."],
                Works::Vat => vec!["It's not cold. Why isn't it cold? Don't let it get to my mouth."],
                Works::Undo => vec!["It's coming off. Oh, it's coming off. I've got ELBOWS.", "Gently. Gently. That bit's me."],
                Works::Hang | Works::Let => vec!["Careful. CAREFUL. Not up there.", "Put me down. Down is the other way!"],
                Works::Comb => vec!["It's a drawer. They're putting me in a DRAWER."],
            }),
            Say::Way(Way::Wrench | Way::Rage) => v.extend(["Get OFF me!", "I'll bend it. I'll bend it if it takes me all night!"]),
            Say::Way(Way::Shout) => v.extend(["Turn it off! Somebody turn it OFF!", "HELP me! It's started!"]),
            Say::Way(Way::Plead) if by_you => v.extend(["There's a handle. On the desk. The big one. Pull it. PULL it!", "Please, before it's finished. Before it's finished!"]),
            _ => {}
        },
        At::On(_) => match k {
            Say::Way(Way::Look | Way::Dazed) => v.extend(["It's got legs. The bed has LEGS.", "It doesn't stop at the corners. It knows its way.", "Ceiling. Ceiling. A lamp. That lamp had a face."]),
            Say::Way(Way::Shout) => v.push("Stop it! It's carrying me off! Stand in its way!"),
            _ => {}
        },
        At::Led(..) => match k {
            Say::Way(Way::Look | Way::Dazed) => v.extend(["Is that a mouth? Are we going into a MOUTH?", "Remember the way. Down, and round, and down.", "There were cages out there. Did you see who was in the cages?"]),
            _ => v.extend(["I'm walking. I'm walking. Don't pull.", "Where are you taking me? You could at least SAY."]),
        },
        At::Lifted(_) => v.extend(["I'm not touching anything! I'm not TOUCHING anything!", "Hold on to me! Somebody hold ON to me!", "The roof. There was a roof. Where's the ROOF?", "Mother. MOTHER!"]),
        At::Aboard(_) => v.extend(["Where's the ground?"]),
        At::Fetched(..) => v.extend(["It's got a hand like a rake. Don't look at the hand.", "There's a wall. It's got TEETH on it.", "Those are cages. Those are CAGES."]),
        At::Walked(_) => v.extend(["You haven't blinked. All this way you haven't blinked once.", "Whose face is that? That's not your face, is it. Whose FACE is that?", "Slower. I've lost a shoe. Please, slower.", "They'll see us from the road. Somebody will see us from the road!"]),
        At::Loose => v.extend(["Which way is up?", "Don't run on the patterned bits. It feels it.", "Quiet. The pillars. They're awake."]),
        At::Seat(Form::Balled, _) if nest.game.is_some_and(|g| g.who == a && g.rests <= 0.0) => v.extend(rolled(by_you)),
        At::Seat(f, _) => v.extend(sat(f, k, by_you)),
    }
    // ---- and what anybody would say, wherever it is
    let bad = matches!(h.at, At::In(_));
    match k {
        Say::Way(Way::Limp) => { v.extend(["I'm still here. That's all there is to say about it.", "They're quite careful with one. That's what frightens me."]); if days > 6.0 { v.extend(["I've stopped counting. I got to a good number, and I stopped.", "I can't remember what our street smells like."]) } }
        Say::Way(Way::Weep) => { v.extend(["I want my own bed. I want my own stupid bed.", "They'll have stopped looking."]); if days < 2.0 { v.push("I only went out for the milk.") } }
        Say::Way(Way::Pray) => v.extend(["Let somebody have seen it. Let somebody have written it down.", "Not me. I don't ask for me. But let them come for the young ones over there. No. Let them come for me."]),
        Say::Way(Way::Count) if !bad => v.extend(["Mother was Ilse. Her mother was Berthe. It wanted to know the one before, and I don't KNOW the one before.", "It's my name. It's still my name. It's the only thing they didn't fold up and put in a box."]),
        Say::Way(Way::Plead) if by_you && !bad => v.extend(["You're not one of them. You're not, are you? Breathe on something. Let me see you breathe.", "Get me out. I'll walk. I'll carry you if I have to. Only get me out.", "Don't leave me with them. Please. You can't just look and go."]),
        Say::Way(Way::Reason) if by_you => v.extend(["Listen. The one at the back, with the leaves, it does it all backwards. Get us to that one.", "Don't break anything. If the air stops, it stops for all of us. Take it slowly.", "There's one up on the steps who's holding all of it together. If she goes to sleep, it all does."]),
        Say::Way(Way::Rage) => v.extend(["I'm a PERSON! You great lump of gristle, I'm a PERSON!", "I hope it chokes on me!"]),
        Say::Way(Way::Shout) if !bad => v.extend(["HELLO! We're down here! We're all down HERE!", "Somebody go and tell them! We're under the HILL!"]),
        Say::Way(Way::Warn) if v.is_empty() => v.extend(["Go! They'll have you too! Not the stair, there's one on the stair!", "Don't let him touch you. Look at his breath. LOOK AT HIS BREATH."]),
        Say::Way(Way::Sing) => v.extend(["Hm, hm. The one with the boat in it. Hm, hm, hm.", "...and we'll all be home by morning, by morning, by morning..."]),
        Say::Way(Way::Shut) => v.extend(["It's our kitchen. It's raining. The window's open a hand's breadth.", "I'm not in."]),
        Say::Way(Way::Rest) if v.is_empty() => v.extend(["It's warm in here. That's how it gets one.", "If I breathe when it breathes, it's easier."]),
        Say::Way(Way::Jest) => v.extend(["Do I look like a hat stand to you? Don't answer that.", "I always said I'd end up part of the furniture."]),
        Say::Way(Way::Dazed) if v.is_empty() => v.extend(["Where. Where is this. Who are all these people?", "It smells of teeth."]),
        Say::Way(Way::Wrench) if v.is_empty() => v.extend(["Come ON. Come ON, you horrible thing.", "It gives, and then it takes it back."]),
        Say::Way(Way::Look) if v.is_empty() => v.extend(["Nothing in here has a corner.", "It's grown. Nobody made this. It's GROWN."]),
        Say::Ache(Ache::Tight) => v.extend(["It's too close. I can only have small breaths.", "It's round me like a shoe that's a size too small, all over."]),
        Say::Ache(Ache::Arms) => v.extend(["My arms are somebody else's by now.", "Let me put them down. One minute. Only let me put them DOWN."]),
        Say::Ache(Ache::Giddy) => v.extend(["Which way up am I?", "Don't roll me. Please, please don't roll me again."]),
        Say::Ache(Ache::Lean) => v.push("All the blood's in my face."),
        Say::Ache(Ache::High) => v.push("Don't look down. There's such a lot of down."),
        Say::Ache(_) => v.extend(["It hurts.", "It isn't that it hurts. It's that it isn't going to stop."]),
        Say::Better => v.extend(["Oh. That's. Oh. Thank you.", "It let go a bit. Was that you? Do that again."]),
        Say::Worse => v.extend(["No! What did you turn? Turn it BACK!", "It's got tighter. Why has it got tighter?"]),
        Say::Round => v.push("There you are. I thought I'd made you up."),
        _ => {}
    }
    v
}
/// Whoever is being rolled about this very moment.
fn rolled(by_you: bool) -> Vec<&'static str> {
    let mut v = vec!["No. No no no no no no.", "Ceiling! Floor! Ceiling! Floor!", "Put me BACK! Put me back in the BIN!", "I'm going to be sick, and I don't even think I still can.", "I'm not a ball! I'm a PERSON! I'm the wrong way UP!"];
    if by_you { v.extend(["Stop them! Can't you see what they're doing? STOP them!", "You there! You, whoever you... are you... STOP it!"]); }
    v
}
/// The same, for each of the things that one can be in there.
fn sat(f: Form, k: Say, by_you: bool) -> Vec<&'static str> {
    let Say::Way(w) = k else { return vec![] };
    match (f, w) {
        (Form::Caged, Way::Look) => vec!["The one with the spear walks round. Gate, cages, gate. I've been counting how long that takes.", "They look at us as if we were cabbages.", "That's not a hut. It's breathing."],
        (Form::Caged, Way::Wrench) => vec!["It's bone. The bars are BONE.", "Help me with this one. It's loose. It's a bit loose!"],
        (Form::Caged, Way::Plead) if by_you => vec!["The catch is on the outside. It's right THERE.", "Quick. While it's got its back to us. Lift the catch."],
        (Form::Caged, Way::Warn) => vec!["Get DOWN, it's looking!", "Not through the gate! Two of them at the gate!"],
        (Form::Celled, Way::Look | Way::Rest) => vec!["There's a pane. There's somebody in the one across. She waved.", "It's exactly as long as I am."],
        (Form::Celled, Way::Wrench | Way::Shout) => vec!["Let me OUT of here!", "I can't sit up! I can't sit UP!"],
        (Form::Cubed, Way::Look) => vec!["I'm in a wall. I'm part of a WALL.", "It's warm on the other side. I think I'm what's making it warm.", "That one down there used to be the schoolmistress."],
        (Form::Cubed, Way::Limp | Way::Rest) => vec!["I can't tell any more which of it is my knees.", "One keeps the ones either side warm. That's something."],
        (Form::Cubed, Way::Plead) => vec!["Don't chip it. Don't chip it. It's joined on.", "Take the whole block. I know it's heavy. Take the whole block."],
        (Form::Balled, Way::Look | Way::Dazed) => vec!["They bowl with us. They BOWL with us.", "Floor. Ceiling. You. Floor. Ceiling."],
        (Form::Balled, Way::Plead) => vec!["Stop me rolling. Put your foot against it. Just put your foot against it."],
        (Form::Balled, Way::Limp) => vec!["I used to have a front and a back."],
        (Form::Leaved, Way::Look) => vec!["I know them all by their hands now. Everyone who comes through puts their hand on me.", "I open. I don't want to, and I open."],
        (Form::Leaved, Way::Warn) => vec!["Don't push it! I'll feel it, and then THEY know!", "There's one coming. Get behind me. I'll stay shut. I'll try to stay shut."],
        (Form::Leaved, Way::Plead) => vec!["You could take the hinges off. I'd be a door, but I'd be a door OUTSIDE."],
        (Form::Posted, Way::Look | Way::Count) => vec!["Three on the stair. One of them limps.", "I can feel everybody's feet. All the way down. You're new.", "You walk softly. I still have to tell them."],
        (Form::Posted, Way::Warn) => vec!["Stand still. If you stand still I've got nothing to tell them.", "I can't help it. It goes through me and then it KNOWS. Walk on the plain bits."],
        (Form::Posted, Way::Limp) => vec!["There's a roof on my head. If I shrugged, I suppose. If I could shrug."],
        (Form::Lamped, Way::Look) => vec!["I can see all of it from up here. I didn't want to see all of it.", "I look at something, and it gets light there."],
        (Form::Lamped, Way::Warn) => vec!["Not there, I'm looking there! Get out of the LIGHT!", "I'll shut my eyes. When I shut them, run."],
        (Form::Lamped, Way::Shut) => vec!["If I shut them it's dark for everybody. That's one thing I've got left."],
        (Form::Voiced, Way::Count | Way::Sing | Way::Look) => vec!["Four hundred and twelve thousand and nine. I don't know what of. Four hundred and twelve thousand and ten.", "We're counting. All of us. It isn't our sum.", "She to my left can do harmonies. I didn't know that about her."],
        (Form::Voiced, Way::Plead | Way::Limp) => vec!["Say something to me that isn't a number.", "I had a thought of my own yesterday. It got carried over."],
        (Form::Tapped, Way::Look) => vec!["They come out purple. I didn't know there was anything purple in me.", "Listen. Tick. Tick. That's one of mine, in the box."],
        (Form::Tapped, Way::Limp) => vec!["It takes it out and puts it back. It's only what it keeps that I miss."],
        (Form::Reeded, _) => vec!["(It breathes in for her, and it breathes out.)"],
        (Form::Spun, Way::Look | Way::Wrench) => vec!["Stop. Hands, STOP. They don't listen.", "It goes all the way up into the roof. I've made all that. I've made miles of it."],
        (Form::Spun, Way::Limp | Way::Count) => vec!["Round. And round. And round. And somebody's going to be tied up with this."],
        (Form::Helmed, Way::Plead | Way::Shout) => vec!["Get it OFF me! Not my hair, the thing, get the THING off!", "I'm going the wrong way. I keep going the wrong way. Turn me round!"],
        (Form::Helmed, Way::Look | Way::Dazed) => vec!["My feet know where they're going. Nobody's told me.", "I'm so sorry. I'm so sorry. It wants the box carried. I'm so sorry."],
        (Form::Helmed, Way::Warn) => vec!["Out of the way, I can't stop!", "Don't let me touch you, I don't know what it'll have me do!"],
        (Form::Hearted, Way::Look | Way::Rest) => vec!["When I'm frightened it all goes faster. So I try not to be frightened.", "I can hear every one of them. They're all in time with me.", "It's mine. It's my heart. They've only built on to it."],
        (Form::Hearted, Way::Plead) => vec!["Talk to me quietly. If I'm calm, it goes slowly. If it goes slowly, you've got time.", "Sing something. Sing something slow."],
        (Form::Hearted, Way::Warn) => vec!["Don't shout! When you shout it wakes up!"],
        (Form::Shown, Way::Look) => vec!["They come in the evenings and look at us. They don't say anything. One of them brought a chair.", "There's a card. What does it say on the card?"],
        (Form::Shown, Way::Rage) => vec!["I'm not a COLLECTION!"],
        (Form::Jarred, _) => vec!["(Her lips move behind the glass, and nothing comes out but a bubble.)"],
        _ => vec![],
    }
}

/// In a few words what somebody is there, for the plate beside them.
pub fn plate(n: &Nest, id: Id) -> String {
    let Some(h) = n.held.get(&id) else { return String::new() };
    if let Some(q) = n.toil.get(&id) {
        let (what, to) = (q.what.name(), match q.what { super::Load::Parts(w) => format!("to the {}", w.name()), super::Load::Husks => "to the fire".into(), super::Load::Stones(_) => "up into the store".into() });
        return match q.leg { 0 => format!("under a helmet, and has to fetch {what}"), 4 => "under a helmet, on the way back to where it stands her".into(), _ => format!("under a helmet, and has to carry {what} {to}") }
    }
    match h.at {
        At::Seat(f, _) => match f {
            Form::Caged => "in a cage in the yard, and nobody has looked at her yet",
            Form::Celled => "in the combs, lying behind a pane until there is a use for her",
            Form::Cubed => "a brick in the wall of the stoke: the house is warm from her",
            Form::Balled => "a ball: something turns on her, or they play with her",
            Form::Leaved => "the leaf of a door that knows everybody it lets through",
            Form::Posted => "a pillar: she feels every step on that floor, and passes it on",
            Form::Lamped => "a lamp: it is light wherever she looks",
            Form::Voiced => "one of the choir that counts for them",
            Form::Tapped => "on the line: stones grow out of what is let round through her",
            Form::Reeded => "breathing for the bellows of the great duct",
            Form::Spun => "at the wheel, spinning cord",
            Form::Helmed => "under a helmet, and going where it goes",
            Form::Hearted => "the heart of the place: everything goes by hers",
            Form::Shown => "on a stand, to be looked at in the evening",
            Form::Jarred => "in a vessel, being put right",
        }.into(),
        At::Rack(_) => match h.next { Some(f) => format!("on the rail, and to be {}", f.name()), None => "on the rail, and nobody has thought of anything yet".into() },
        At::In(w) => { let b = &n.benches[w as usize]; format!("in the {}, {}", w.name(), if !b.on { "which stands still" } else if b.back { "which is taking off again what it put on her" } else { match w { Works::Count => "being weighed and read", Works::Table => "while it takes what she has with her", Works::Hang | Works::Let => "between the floor and the rail", _ => "which is at work on her" } }) }
        At::On(i) => if i as usize == super::CRANE { "in the hands of the crane".into() } else { "on one of the bearers, on the way somewhere".into() },
        At::Led(..) => "on a lead, on her own feet".into(),
        At::Loose => "loose".into(),
        At::Lifted(_) => "in the light, on her way up".into(),
        At::Aboard(_) => "in the craft".into(),
        At::Fetched(..) => "on a lead across the yard, to a cage".into(),
        At::Walked(_) => "on a lead, somewhere between a town and here".into(),
    }
}

impl Society {
    /// That somebody has been carried off, as somebody who knows them would say it: who it was, if that is known.
    pub fn who_has_them(&self, knows: Id, who: Id) -> String {
        let q = self.p(who);
        if self.nest_of(who).is_none() { return format!("The machines have {}.", q.given) }
        let [she, ..] = q.spoken_of();
        let heard = self.p(knows).memory.iter().any(|m| matches!(m.act, Deed::Snatched | Deed::Watched | Deed::Unmasked));
        if heard { format!("Something has taken {} that goes about with a man's face on and is no man. {} is alive, in that place of theirs under the ground.", q.given, crate::life::talk::cap(she)) } else { format!("{} is gone. {} went out and did not come home, and nobody can say who has {}.", q.given, crate::life::talk::cap(she), q.spoken_of()[1]) }
    }
}

/// What a language model is told who speaks for somebody a nest has: what she knows of it herself, and nothing else.
pub fn straits(s: &Society, nest: &Nest, id: Id) -> Option<String> {
    let h = nest.held.get(&id)?;
    let hours = ((s.clock.t - h.gone) / HOUR) as f32;
    let since = if hours < 20.0 { format!("some {} hours", hours.max(1.0).round()) } else { format!("about {} days", (hours / 24.0).round().max(1.0)) };
    let place = "You were abducted, by something that wore a man's face, and are deep under the ground in a nest of creatures that are not human. Everything in it is grown: bone, ribs, black pipes, violet signs. It is full of other women they have taken. They have been careful with you, which frightens you more than anything. They wanted to know who your mother was, and hers.";
    let now = match h.at {
        At::Seat(Form::Caged, _) => "You are in a cage of bone in their yard, under the open sky, inside their wall. The catch is on the outside. They have emptied your pockets; you still have your own clothes on. A thing with a spear walks round.",
        At::Seat(Form::Celled, _) => "You lie on your back in a drawer in a wall of drawers, five high, behind a pane. It is exactly as long as you are and you cannot sit up. Hardly anything you say gets out.",
        At::Seat(Form::Cubed, _) => "You have been folded up, knees to the chest, and closed into a warm block with only your face free, and the block has been built into a wall. The heat of your body warms the place. You cannot straighten a finger.",
        At::Seat(Form::Balled, _) => "You have been folded up and closed into a ball with only your face free. They roll you. You no longer know which way is up.",
        At::Seat(Form::Leaved, _) => "You have been set into the leaf of a door, your arms out along it, your face looking out of it. When somebody comes whom it knows, you feel yourself open.",
        At::Seat(Form::Posted, _) => "You have been set into a pillar up to the neck. You feel every footstep on the floor through your own bones, and cannot stop it from telling them.",
        At::Seat(Form::Lamped, _) => "You hang high up under a glass bell with a light over your head, and look down. Wherever you look it gets light. If you shut your eyes it gets dark.",
        At::Seat(Form::Voiced, _) => "You sit strapped in a row of women with a crown of cables on your head, and something counts with your thoughts. Numbers keep coming out of your mouth that are not yours.",
        At::Seat(Form::Tapped, _) => "You lean in a frame with a line in the crook of each arm. Your blood goes out through a lattice and comes back, and on the lattice purple stones grow and drop on a belt. You are weak and cold.",
        At::Seat(Form::Reeded, _) => "You are strapped upright with ribs round your chest and a mask over your mouth, and a bellows breathes with you. You can hardly speak, only a word between two breaths.",
        At::Seat(Form::Spun, _) => "You sit at a great wheel with your hands strapped to it, and your hands turn it, and you are not the one who is turning them. It spins cord. You know what the cord is for.",
        At::Seat(Form::Helmed, _) => "There is a helmet closed about your head that moves your legs and your hands. You are awake in it. You see where you are going and cannot stop, and you say you are sorry to those you have to pass.",
        At::Seat(Form::Hearted, _) => "You hang above the steps at the end of the great hall with cables in a crown about you, and the whole place goes by the beat of your heart. When you are frightened everything goes faster, when you are calm it goes slowly.",
        At::Seat(Form::Shown, _) => "You are held in the air over a plate by a field of light in a room where they come in the evening to look. There is a card beside you in signs you cannot read.",
        At::Seat(Form::Jarred, _) => "You float in a vessel of something warm that you can breathe, and are being mended. Nothing you say gets out.",
        At::Rack(_) => "You hang by the wrists, ankles and chest in a frame on a rail under the ceiling, one in a long row of women, and it goes slowly round through all the rooms. At the arches arms take people off it.",
        At::In(_) => "A machine has hold of you and is at work on you, this very moment.",
        At::On(_) => "You are strapped down on something that has six legs and carries you through the halls.",
        At::Led(..) => "You walk on a lead behind one of them, down into the place, and try to remember the way.",
        At::Lifted(_) => "A light came down on you out of something that hangs in the sky, and you are rising in it. There is nothing to hold on to.",
        At::Aboard(_) => "You lie on your back in something that flies, held down by the wrists and ankles, with others beside you. You felt it leave the ground.",
        At::Fetched(..) => "You have just been taken out of the thing that flew. A tall creature leads you by a warm cord round your neck across a yard inside a wall of tusks, towards a row of cages.",
        At::Walked(_) => "You are being led away from your town at night on a cord round your neck, that is warm and moves. The man who has the other end is not a man: he does not blink, and his hand is as cold as iron.",
        At::Loose => "You are out of it. Nothing has hold of you. But you are still down there, and they are looking.",
    };
    let more = match h.at {
        At::Seat(Form::Shown, k) => nest.plates.get(k as usize).map_or(String::new(), |p| format!(" {}", p.set.told())),
        At::Seat(Form::Balled, _) if nest.game.is_some_and(|g| g.who == id) => " This very moment several of them stand round and roll you from one to the other, for fun, and you see the floor and the ceiling in turn.".into(),
        _ => String::new(),
    };
    let hope = if h.wear > 0.6 { "You are worn out, and it comes out in half sentences." } else if hours > 24.0 * 8.0 { "You have been here so long that you are startled when somebody says your name." } else { "You have not given up." };
    Some(format!("{place} That was {since} ago. {now}{more} {hope} You want nothing so much as to get out, and you would warn anybody who is not one of them. (One can tell them: they do not breathe out steam in the cold, they do not blink, their hands are cold, dogs hate them.)"))
}

/// What one of them says, and what about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// about the work, and what there is too little of
    Shop,
    /// about those they have
    Them,
    /// about faces, and the places where they wear them
    Out,
    /// to nobody
    Alone,
    /// to somebody who is on a lead
    Come,
    /// to the others, over the ball that they roll
    Game,
    /// to whoever has torn somebody off the cord in its hand
    Torn,
    /// something is in here that has no number; it is gone again; and it is had
    Sees,
    Lost,
    Caught,
    /// its face has come off, before people
    Seen,
}
impl Society {
    /// One of them speaks. They have learnt it by listening at windows, and leave out what they think is only there for show.
    pub fn cuckoo_says(&self, nest: u16, by: Id, w: Word, r: &mut crate::rng::Rng) -> String {
        let mut v: Vec<String> = vec![];
        let mut say = |l: &[&str]| v.extend(l.iter().map(|s| s.to_string()));
        let n = self.nest(nest);
        match w {
            Word::Shop => {
                say(&["The rail is late by one breath.", "Joint, and joint, and joint. It fits.", "I have made a door today. It was a baker.", "Turn. Turn. Set. Turn.", "The small bone goes where the large bone was.", "They wear out from the top.", "Put her back to rest. One does not burn the book to read by it.", "Whose hands are these? They are good hands.", "It wants oil. No. The other thing."]);
                if let Some(n) = n {
                    if n.stock.air < 0.5 { say(&["The air is thin. Somebody is breathing badly.", "Twelve reeds, and the fourth one whistles."]); }
                    if n.stock.heat < 0.5 { say(&["The wall is cold. It wants more in it.", "I can feel my feet. I should not be able to feel my feet."]); }
                    if n.stock.light < 0.5 { say(&["Half the hall has its eyes shut. Wake a lamp.", "They close them on purpose. Clever."]); }
                    if n.stock.count < 0.5 { say(&["The choir has lost its place. It was at four hundred thousand.", "Without the count I do not know how many I am."]); }
                    if n.stock.cord < 40.0 { say(&["There is not enough cord. There is never enough cord."]); }
                    if n.room() < 60 { say(&["It is getting full. We will want another hall."]); }
                    if !n.held.values().any(|h| matches!(h.at, At::Seat(Form::Hearted, _))) { say(&["There is no heart in it. Listen. Nothing.", "Hang somebody up there who is patient. Quickly."]); }
                }
            }
            Word::Them => {
                say(&["They carry their mothers about in their bones, and do not know it.", "One of them sings when it is dark. I go and stand beside that one.", "They leak from the eyes when nothing is wrong with the eyes.", "She has a name for me. I will not tell you what it is.", "I told her it does not hurt. Is that what one tells them?", "She counts me when I go by.", "They hold hands through the bars. What does that do?", "This one asked me what I was for. I have been thinking about it since."]);
                if let Some(id) = n.and_then(|n| { let k: Vec<Id> = n.held.keys().copied().collect(); (!k.is_empty()).then(|| *r.pick(&k)) }) {
                    let p = self.p(id);
                    let line = p.genome.mt % 90 + 40;
                    v.push(format!("{}. Unbroken for {line} mothers. She {}.", p.given, match n.and_then(|n| n.held.get(&id)).and_then(|h| h.was) { Some(Role::Baker) => "baked bread".into(), Some(q) => format!("was a {}", q.title()), None => "sold buttons".into() }));
                    v.push(format!("The one called {} has stopped asking. I liked it better when she asked.", p.given));
                }
            }
            Word::Out => say(&["He says good morning to me every day. The man whose face it is, I mean. I was him on Tuesday.", "Near a stove the face goes soft. Do not stand near a stove.", "They shake hands. Wear the gloves.", "The dog knows. It is always the dog.", "You must blink. Every fourth breath. And you must breathe.", "I smiled for an hour. It does not go down by itself.", "I have stood under every window of it. They leave a lamp on for whoever is late.", "Say something about the weather. It does not matter what. They only want to hear that you have noticed it.", "They look at one's feet when one lies. Look at their feet.", "I told a woman I was cold. She gave me her scarf. I have it still."]),
            Word::Alone => say(&["Mother of mother of mother of.", "Forty-one. Forty-two. Where is forty-three?", "Warm. Warm. Cold. Warm.", "Good morning. Good MORNING. Good morning, isn't it.", "Hm. It is almost a tune."]),
            Word::Come => say(&["Come.", "It is not far. It is only down.", "Mind the step. We have put in steps for you.", "Do not pull. It likes it when you pull.", "What was your mother called? And hers?", "You walk well. That will be a pity."]),
            Word::Sees => say(&["Something walks that has no number.", "It is warm. I can taste where it has been.", "There. THERE.", "You are not counted. Come and be counted.", "Two feet. In shoes. By the wall."]),
            Word::Lost => say(&["It was here. The floor says that it was here.", "Count them. Count them again.", "Stand still. Let it breathe first.", "Gone in behind something. It is holding its breath."]),
            Word::Seen => {}
            Word::Game => say(&["To me. To me.", "It sings when it rolls. Do you hear it sing?", "Not so hard. There is a face in it.", "That was mine. It was before MY feet.", "Round it goes. What does it see, do you think?", "This one squeaks. I like the one that squeaks.", "Once more. Once more and then the rail."]),
            Word::Torn => say(&["It has come off. It has COME OFF.", "I had her in my hand. I had her IN MY HAND.", "That is not yours. Give it back. It is counted."]),
            Word::Caught => say(&["Stand still. One is so much less afraid if one stands still.", "Warm. Look how warm it is.", "Mine. Tell the others: mine.", "There you are. There you are. There you are."]),
        }
        if w == Word::Seen { v.extend(["You looked too long.", "It is only a face.", "I had so nearly got it right.", "Do not tell the others. No. You have told the others.", "Was it the smile? It was the smile."].map(String::from)); }
        let _ = by;
        v.swap_remove(r.below(v.len().max(1)))
    }
}

/// What people say who see one of them: 0 as it is, and for the first time; 1 under a man's face; 2 to somebody else, who has not; 3 who have been where it comes from.
pub fn of_them(s: &Society, a: Id, k: u8, r: &mut crate::rng::Rng) -> String {
    let cold = s.cold > 0.45;
    let mut v: Vec<&'static str> = match k {
        0 => vec!["What IS that? What IS THAT?", "It's got horns. It's looking at me. It's LOOKING at me!", "Get inside! Everybody get INSIDE!", "That's not an animal. Animals don't stand like that!", "Oh no. Oh no. It's got hands."],
        1 => vec!["His face! Look at his FACE!", "That's not him! I know him, and that's NOT him!", "It came loose. I saw it. His face came LOOSE!", "He never blinks! Haven't any of you SEEN? He never BLINKS!", "Don't let him touch you!"],
        2 => vec!["Don't go with anybody you don't know. Not after dark.", "If he gives you his hand and it's cold, you run.", "Count how often he blinks. Go on. I'll wait.", "They come from over the hill. There's a light there at night. Nobody goes and looks.", "My sister's girl went out to the pump. That was in the spring."],
        _ => vec!["No. No no no. Not again. NOT AGAIN!", "It's one of THEM! I know what that is! RUN!", "I'm not going back there. I'm not going BACK THERE!"],
    };
    if k == 1 && cold { v.extend(["He hasn't got any breath! It's freezing, and he hasn't got any BREATH!", "Breathe on something! Go on! Let us see you BREATHE!"]); }
    if k == 2 && s.has_been_theirs(a) { v = vec!["I hung on a hook for days. I went round and round over a room full of tables.", "It's under the ground. There's a mouth one goes in by.", "There are still some of them down there. I can say their names. I say them every night.", "If somebody you don't know is very kind to you, look at his breath."]; }
    v[r.below(v.len())].to_string()
}

/// What one of a sort is for, in a line.
pub fn caste(c: super::Caste) -> &'static str {
    use super::Caste::*;
    match c {
        Skimmer => "Goes out at night and looks where there is light. It finds the places",
        Caller => "Takes a man's face off the wall and goes to live among people, until one of them comes along",
        Drover => "Lies beside the road; and leads whoever has been brought to where they are to be",
        Ferrier => "Has the craft",
        Teller => "Reads what is written in somebody, and writes it down",
        Wright => "Makes one thing out of another, at the machines and at the long tables",
        Tender => "Sees to it that nobody is worn out altogether",
        Warder => "Stands at the gate, and goes after whoever has no number",
        Proctor => "Says what is wanted. There is one in every nest",
    }
}
/// How it is with a nest, for whoever looks down on it from above: what goes on in it, and what it knows.
pub fn in_a_line(s: &Society, n: &Nest) -> [String; 2] {
    let out: Vec<Id> = s.people.iter().filter(|p| p.alive() && p.cuckoo.as_ref().is_some_and(|c| c.nest == n.town && c.out.is_some())).map(|p| p.id).collect();
    let hung = n.held.values().filter(|h| matches!(h.at, At::Rack(_))).count();
    let loose = n.held.values().filter(|h| h.at == At::Loose).count();
    let mut does = if n.craft.is_out() { "The craft is out. ".to_string() } else { String::new() };
    does += &match out.len() { 0 => "All at home".to_string(), 1 => "One of them is out".to_string(), k => format!("{k} of them are out") };
    does += &format!(", {hung} on the rail");
    if loose > 0 { does += &format!(", {loose} loose"); }
    let mut v: Vec<(f32, String)> = n.known.iter().filter(|k| k.1.sure > 0.2).map(|(t, k)| (k.sure, format!("{}{}", s.land.history.places[*t as usize].name, if k.heat > 0.5 { " (on its guard)" } else if k.taken > 0 { " (they have been)" } else { "" }))).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    let more = v.len().saturating_sub(4);
    v.truncate(4);
    let knows = if v.is_empty() { "They have not found anybody yet.".into() } else { format!("They know of {}{}.", crate::life::folk::list(&v.into_iter().map(|q| q.1).collect::<Vec<_>>()), if more > 0 { format!(", and {more} more") } else { String::new() }) };
    [does, knows]
}
/// What one of the machines does, for whoever stands at its desk and watches.
pub fn does(w: Works) -> &'static str {
    match w {
        Works::Count => "Somebody stands on it, and it weighs her, and reads what goes from mother to daughter in her.",
        Works::Table => "Arms that take everything off somebody that she has with her, fold it, and send it up to the coffers.",
        Works::Comb => "Lays somebody in a tray, on her back, for the crane to put away in the combs; or takes her out of one.",
        Works::Square => "Folds somebody up, knees to the chin, and closes four walls round her. What comes out is a brick with a face in it, and it is warm.",
        Works::Turn => "Turns somebody who has been folded up, and winds something round her while she goes round. What comes out rolls.",
        Works::Roll => "Two rollers, and somebody between them. What comes out is the leaf of a door, and knows people by their hands.",
        Works::Set => "Ring upon ring, from her feet to her neck. What comes out holds a balcony up, and feels every step on the floor.",
        Works::Glass => "Blows a bell round somebody. Wherever she looks it gets light.",
        Works::Crown => "Puts a crown of cables on somebody, for the choir.",
        Works::Tap => "A line into the crook of each arm, and one back. Stones grow on what goes round.",
        Works::Fit => "Fits a mask and ribs to somebody, for the bellows.",
        Works::Thread => "Ties two hands to a wheel, and teaches them to go round with it.",
        Works::Helm => "Closes a helmet round somebody's head. After that her feet know where they are going, and she does not.",
        Works::Vat => "Something warm that one can breathe. Whoever has been in it for a while is as good as new.",
        Works::Undo => "It does all the others backwards. It is the one with the leaves.",
        Works::Hang => "Hangs somebody up in a frame, on the rail.",
        Works::Let => "Takes somebody down from the rail.",
    }
}
/// What a language model is told who speaks for one of them: with its own face, or under a man's.
pub fn what_it_is(s: &Society, id: Id) -> Option<String> {
    let p = s.p(id);
    let c = p.cuckoo.as_deref()?;
    let nest = s.land.history.places.get(c.nest as usize).map_or("the nest", |q| q.name.as_str());
    let about = "Your kind came from somewhere else, and lives in a nest under the ground. You collect lines: what goes from mother to daughter and has never been broken. You take grown women along for that, and never a child, and nobody who is expecting one. You bear them no malice; you talk of people as one talks of books, or of good tools.";
    Some(match &c.mask {
        Some(m) => {
            let of = s.p(m.of);
            let from = &s.land.history.places[of.town as usize].name;
            let mark = c.out.as_ref().filter(|o| o.mark != 0).map(|o| s.p(o.mark).given.clone());
            let how = if m.slip > 0.6 { " Your face has begun to come loose along the jaw; keep your collar up, and do not stay long." } else { "" };
            format!("\nWHAT NOBODY HERE KNOWS: you are not {0}. You are a cuckoo, from {nest}, with his face on. The real {0} lives in {from}, and knows nothing of it. {about} You are here because you look for one who is a good deal alone{1}, and you are patient. You pass for a stranger who is looking for work. You are friendly, a little too correct, and a very good listener; you like it when people talk of their mothers, and of their mothers' mothers, and ask how far back that is known. You make small mistakes: you do not know what things smell like, you are never cold or hungry, you say that the weather is there. If somebody asks why you do not blink, or why one cannot see your breath, you have an explanation. You never say outright what you are, you never threaten, and you are never forward with anybody.{how}", p.given, mark.map_or(String::new(), |g| format!("; just now that is {g}")))
        }
        None => format!("\nYou are not a human being. You are a cuckoo, a {}, and at home in {nest}. {about} You learnt to speak by standing under windows, and leave out what you think is only there for show. You say little, in short exact sentences, and count things. Now and then something people do puzzles you, and you think about it for longer than you would like.", c.caste.name()),
    })
}
