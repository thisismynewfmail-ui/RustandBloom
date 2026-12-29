//! The words themselves: what is said about weapons, to them, and by whoever has just met one.
//!
//! One arm of [`lines`] for each thing that can be meant ([`Say`]). In each, first what anybody would say, then what
//! each people would, then what somebody like this would, or somebody of this trade, or about a thing of this kind.
//! The particular is said more readily than the general, so that a baker with a rifle in his face sounds like a
//! baker. Who is speaking, about what, and what was once done to them is worked out in `life/say.rs`; the words in
//! braces are filled in there.
//!
//! `{thing}` revolver, `{a}` a revolver, `{kind}` a revolver called Old Mercy, `{name}` as it is called ("Old Mercy", "an M-41 ‘Harvester’"), `{maker}`,
//! `{feed}` what goes into it, `{does}` what is peculiar about it, `{price}`; `{part}` arm, `{side}` left arm, `{with}` "one
//! of those cattle prods", `{who}` did it, `{ago}`, `{times}`, `{since}`; `{have}` who has the one they want.
//!
//! One or two short sentences, plain, a little sideways. Nothing that is not so: a line about a hand belongs behind
//! `m.hand()`.

use super::item::{Class, How, Maker};
use super::person::Role::*;
use super::say::Matter;
use super::talk::Say;
use bloom_arms::Load;

pub type Lines = &'static [&'static str];

/// The ways of saying it that are open to somebody, and how readily each comes to mind.
#[derive(Default)]
pub struct Pool {
    pub v: Vec<(f32, &'static str)>,
}
impl Pool {
    fn put(&mut self, w: f32, l: Lines) {
        self.v.extend(l.iter().map(|l| (w, *l)));
    }
    fn any(&mut self, l: Lines) {
        self.put(1.0, l);
    }
    /// What these people would say: in the order of `civ::style`, and last those who have been numbered.
    fn folk(&mut self, m: &Matter, l: [Lines; 10]) {
        self.put(2.2, l[(m.me.culture as usize).min(9)]);
    }
    fn when(&mut self, yes: bool, l: Lines) {
        if yes {
            self.put(2.4, l);
        }
    }
    /// Only this, whatever else there was.
    fn only(&mut self, yes: bool, l: Lines) {
        if yes {
            self.v.clear();
            self.put(1.0, l);
        }
    }
}

/// Everything there is to say on the matter.
pub fn lines(k: Say, m: &Matter) -> Pool {
    let mut p = Pool::default();
    let is = |t: &str| m.is(t);
    let v = &mut p;
    match k {
        // ------------------------------------------------------------- with one pointed at them
        Say::Covered => {
            v.any(&[
                "Please. Please, don't.", "All right. All right! My hands are up.", "You can have whatever I've got.", "Easy. Easy now.", "Don't. I've people waiting at home.", "I haven't done anything!", "Look. Hands. Both of them. Empty.",
                "Whatever it was, I'm sorry for it.", "I'm not moving. See? Not moving.", "Tell me what you want and it's yours.", "You don't need that. We're only talking.", "Could we do this without the {thing}?", "I'll go. Just let me go.",
            ]);
            v.folk(m, [
                &["Put it down, love. We can talk about it with it down.", "There's no call for that. Not in the lane.", "My mother's looking out of that window. Don't do it in front of my mother."],
                &["Is it the money? It is always the money. Take it.", "One generally writes first.", "I should prefer not to be shot in this coat."],
                &["Okay. Okay, okay, okay. We're fine. Are we fine?", "Take the purse. Take the coat. It isn't even my coat.", "I've got rent due, if that helps."],
                &["You've got the drop. Say your piece.", "Coins, left pocket. I'm not reaching for them. You are.", "If this is about Forgeday, I wasn't there."],
                &["If you mean to, then do it properly.", "I have a plot already. It is paid for.", "So. This is the day. It looked like any other."],
                &["There is no need. I will stand quite still.", "Please. The snow is so clean this morning.", "Somebody will have to sweep the step, after. Think of them."],
                &["Steady on! I owe half the town money, you'd be very unpopular!", "I've had roofs come down on me with better manners.", "Whoa! Whoa. Let's have a beer and no holes in anybody."],
                &["Not on a falling tide. It's bad luck. For both of us.", "Easy on the helm there. Easy.", "Take the purse, and I never saw your sails."],
                &["The sun is looking. Think what it will see.", "Lower it. I am older than your quarrel.", "A guest does not do this. Nor does a thief, by daylight."],
                &["I am standing. I am standing still. That is what is wanted.", "One of you. One of me. Please.", "I went where they told me. I always go where they tell me."],
            ]);
            v.when(is("anxious"), &["Oh no. Oh no, oh no, oh no.", "I can't breathe. I can't breathe.", "Please please please please please.", "I'm going to be sick. I'm really going to be sick."]);
            v.when(is("hot-tempered"), &["You'd better use it, then, because I'm remembering your face.", "Put that down and say it again.", "Oh, you're VERY brave behind that."]);
            v.when(is("steady"), &["Let's all be slow about this.", "Your finger. Take it off there. Good. Now, what do you want?", "Nobody's running. Nobody's shouting. What is it you need?"]);
            v.when(is("joker"), &["Is this a bad time?", "I knew I should have worn the other shirt.", "If it's about the goose, it was like that when I found it."]);
            v.when(is("vain"), &["Not the face.", "Do you know what this coat cost?"]);
            v.when(is("devout"), &["Keep me, keep me, whoever's listening.", "I said my prayers this morning. I thought that was for today."]);
            v.when(is("thrifty") || is("greedy"), &["There's three coins in it for you. Four.", "You'd spend more on burying me than you'd get out of my pockets."]);
            v.when(is("sly"), &["You'll want to look behind you. No? Worth a try.", "I know somebody with much more money than me. I'll draw you a map."]);
            v.when(is("brave"), &["Do it, or don't. My arms are getting tired.", "I've been looked at worse than that by geese."]);
            v.when(is("squeamish"), &["I can't look at it. Tell me when it's gone.", "Is there going to be blood? I can't be here if there's blood."]);
            v.when(is("kind"), &["You don't want to do this. I can see you don't.", "You're shaking. Let me help you put it down."]);
            v.when(is("stubborn"), &["I'm not putting my hands up. I'm just not.", "No. Whatever it is, no. You'll have to think of something else."]);
            v.when(is("honest"), &["I'll tell you exactly what I've got. It's four coins and a button."]);
            v.when(is("bookish") || is("clever"), &["I read about this once. You're meant to keep them talking. How are you?"]);
            v.when(m.law(), &["You're pointing that at the watch. Think about it.", "That's a year in the cells you've got in your hand.", "Put it on the ground. This is the last time I'll be polite."]);
            v.when(m.feeds(), &["I'm only the {role}. Who'd do the supper?", "It's flour. It's only flour on my hands."]);
            v.when(m.healer(), &["I've dug those out of people. Please don't make me do me.", "I'm the one they'd send for. Think about that a minute."]);
            v.when(m.holy(), &["I'll pray for you either way.", "In front of the candles? Really?"]);
            v.when(m.sells(), &["The till's under the counter. It isn't much.", "Everything in the shop. Take the shop."]);
            v.when(m.reads(), &["There are nineteen children who'll want to know where I am.", "I've only ink. You can have the ink."]);
            v.when(m.me.role == Gravedigger, &["I've dug three this week. I don't need a fourth.", "You'll have to do your own digging. I'm the one who does it."]);
            v.when(m.pours(), &["Drinks are on the house. All of them.", "I've had that pointed at me over a bar tab. Is it about a bar tab?"]);
            v.when(m.rules(), &["Do you know who I am? No? Good. I'm nobody.", "There are forms for complaints. That is not one of them."]);
            v.when(m.idle(), &["You're robbing me? ME?", "I've got half a loaf and a cough. Take your pick."]);
            v.when(m.land(), &["The beasts want feeding at six. After that, do as you like.", "I've been kicked by things I liked better than you."]);
            v.when(m.plays(), &["I've died better than this on a stage.", "Not the hands. I need the hands."]);
            v.when(m.smith() && m.w.is_some(), &["That catch wants filing, by the way. Don't shoot.", "Who fitted that? It's crooked. Please don't be cross, it's crooked."]);
            v.when(m.digs(), &["I've been buried twice. I didn't care for it.", "Go on, then. It's warmer down there anyway."]);
            v.when(m.shock(), &["Not that. I've seen what that does to a bullock.", "Is it on? Is that thing ON?", "Keep that off me. I'll go where you like, only keep that off me."]);
            v.when(m.fire(), &["Not fire. Anything but fire.", "There's straw everywhere! Are you mad?"]);
            v.when(m.big(), &["What do you need one that SIZE for?", "You'll bring the whole street down!"]);
            v.when(m.string(), &["Your arm will get tired before I do. Please.", "Don't sneeze. Please don't sneeze."]);
            v.when(m.blade(), &["Mind the edge. Mind the edge!", "Keep the point off me."]);
            v.when(m.class == Some(Class::Whip), &["I'm not a mule.", "Put that away. We're not in a yard."]);
            v.when(matches!(m.class, Some(Class::Shotgun | Class::Scatter)), &["At this range? There'd be nothing left to rob.", "Both barrels? For me? I'm not that wide."]);
            v.when(m.blunt(), &["Put the {thing} down before you do your back in.", "You're holding a {thing}. Think how that'll sound in court."]);
            v.when(m.of(Maker::Husbandry), &["Where did you get that? That's one of THEIRS.", "That's what they use. In the pens. Don't you point that at a person."]);
            v.when(m.rough() && m.flies(), &["Is that thing safe? For you, I mean.", "That'll take your own hand off. I'm only saying."]);
            v.when(m.knows() && m.of(Maker::Verrier), &["A Verrier? On ME? I'm almost flattered."]);
            v.when(m.star() && m.knows(), &["I know what came of the last one who pointed one of those."]);
            v.when(m.like < -0.3, &["I always knew it would be you.", "So that's how you finish an argument."]);
            v.when(m.known > 0.3 && m.like > -0.2, &["{you}. It's me. You KNOW me.", "{you}? What are you doing? {you}!"]);
            v.when(m.you.role.law(), &["I'm going quietly. Look. This is me going quietly.", "I'll come with you. You don't need that. I'll come."]);
        }

        // ------------------------------------------------------------- and they know what it does
        Say::Again => {
            v.any(&[
                "Not that. Not that thing again. Please.", "No. No, no, no. Keep it away from me.", "I'll do it. Whatever it is, I'll do it, only put that away.", "Not again. I can still feel the last time.", "I know what that does. I know exactly what that does.",
                "Not the {part} again. Please, not the {part}.", "You don't have to use it. You only have to hold it. I'll do anything.", "Please. I counted, last time. I can't count that high again.", "Not {with}. Please, not one of those.",
                "I still wake up with it. Please.",
            ]);
            v.when(m.days() < 7.0, &["It was {ago}. It was only {ago}. Please."]);
            v.when(m.hand() || m.leg(), &["My {part} remembers. Look at it. It's shaking by itself.", "You've only to show it me, and the {part} goes. Look. Look at it."]);
            v.folk(m, [
                &["Not again, love. I've only just stopped jumping at the kettle.", "I still can't lie on that {part}. Please.", "I'll be good. I'll be good as bread."],
                &["I beg you. I do not beg. I am begging you.", "Not twice. Nobody should be asked to bear it twice.", "Name any other price. Any other."],
                &["No. Nope. We did this. We did this {ago}.", "I've only just stopped hearing it.", "I can't do that again, I've got work, I can't, I can't."],
                &["Not the {part}. I just had it looked at.", "Name your price. Only switch that off.", "I'll talk. See? Talking."],
                &["Once I bore. Twice I will not.", "I know its voice. Put it away.", "I had thought I was finished with that. I see it was not finished with me."],
                &["I had only just begun to sleep on that side.","I have been very quiet since. I will be quieter.", "I will do as you ask. There is no need to show me again."],
                &["By the rock, no! I went down like a rotten prop last time!", "I'll dig, I'll haul, I'll sing. Not that.", "Not the {part}, you swine, that's my good {part}!"],
                &["I'd sooner go over the side.", "That one's cursed. It knows me now.", "It's had its bite. Throw it something else."],
                &["A burnt hand does not need the fire explained.", "My ancestors heard me scream. Do not wake them twice.", "I remember. The sand forgets. I do not."],
                &["I remember the number. Please do not count on from it.", "I will stand. I will turn. You do not have to use it.", "It said it would not hurt if I stood. I stood."],
            ]);
            v.when(m.times == 1, &["Once was enough. Once was enough for my whole life."]);
            v.when(m.times > 1, &["That's {times} already. Please. That's enough.", "{times}. How many do you want? How many is it going to be?"]);
            v.when(m.yours, &[
                "You did this {ago}. I thought that was the end of it.", "Not you. Not you, and not that.", "I did what you wanted last time. I DID what you wanted.", "I still see you doing it. Every time I shut my eyes.", "What have I done now? Tell me what I've done.",
                "You've HAD the {part}. You had it {ago}. What more do you want?", "You smiled. Last time. You smiled.",
            ]);
            v.when(!m.yours && m.blame(), &["{who} had one of those. Please don't be like {who}.", "It was {who} the last time. I thought you were different."]);
            v.when(m.sore_from(How::Shock), &["Please don't put the current in me again.", "I bit my tongue through. Please.", "It doesn't stop when you take it away. You don't know that. It doesn't STOP.", "I could hear my own teeth. Don't make me hear that."]);
            v.when(m.sore_from(How::Fire), &["I can smell it. I can still smell it.", "Not burning. Anything. Not burning."]);
            v.when(m.sore_from(How::Whip), &["I've still got the stripes. Do you want to see the stripes?", "Not across the back. Please. There's nowhere left on the back."]);
            v.when(m.sore_lead(), &["They got it out with a spoon. A SPOON. Please.", "I heard that go off once with me in front of it."]);
            v.when((m.sore_from(How::Edge) || m.sore_from(How::Point)) && m.days() < 13.0, &["The stitches are hardly out. Please."]);
            v.when(m.sore_from(How::Edge) || m.sore_from(How::Point), &["I can see where it's going to go. I know exactly where it's going to go."]);
            v.when(m.sore_from(How::Acid), &["It went on all night. You don't know. It went on all NIGHT."]);
            v.when(m.sore_from(How::Cold), &["My {part} went white. It went white like a candle."]);
            v.when(m.sore_from(How::Sonic) || m.sore_from(How::Blast), &["I still can't hear the birds. Please. Leave me something."]);
            v.when(m.hand() && m.days() < 4.0, &["I can't close my hand yet. It hasn't come back yet."]);
            v.when(m.leg(), &["I can't run. You know I can't run. Look at the leg."]);
            v.when(is("hot-tempered"), &["Do it and I'll find you. I'll CRAWL if I have to.", "Go on, then! Go on! It's no worse than you are!"]);
            v.when(is("steady"), &["I'll do exactly as you say. There's no need to show me.", "I'm listening. I'm listening very carefully. Point it down."]);
            v.when(is("brave"), &["Not that {part}. Do the other one. Give this one a rest."]);
            v.when(is("joker"), &["I've had the full treatment, thank you. No seconds.", "I've gone off it, actually. It was very moreish at the time."]);
            v.when(is("anxious"), &["N-no. Please no. Please. Please.", "I can't. I can't, I can't, I can't, I can't."]);
            v.when(is("devout"), &["I prayed for it to stop. It stopped when YOU liked."]);
            v.when(m.law(), &["I'm the watch. You can't... it doesn't matter that I'm the watch, does it."]);
        }

        // ------------------------------------------------------------- and they have no idea what it is
        Say::What => {
            v.any(&[
                "What is that supposed to be?", "Is that... what does it do?", "What's that you've got? A lamp?", "Is it meant to be pointing this way?", "You'll have to tell me what I'm looking at.", "Which end do I look at?",
                "Did you make that yourself?", "Is it on?", "What's that, when it's at home?", "It looks heavy. Is it heavy?", "Does it do anything, or is it only for show?", "I've never seen one of those. Is it new?",
            ]);
            v.folk(m, [
                &["Is it for the hens?", "My gran had one like that for icing cakes. I think it was for icing cakes.", "Does the milk go in the top?"],
                &["How very modern. Does it play music?", "Is that what they're wearing at court now?", "Do forgive me. Is one meant to know what that is?"],
                &["Is that an art thing?", "Is this one of those street promotions? I'll miss my tram.", "Did that come with the flat?"],
                &["Never seen that model. Grey import?", "That's not on any list I know.", "Cute. What's it run?"],
                &["What is it? It has no point on it.", "I do not know it. I do not like it.", "In my grandfather's day things looked like what they were."],
                &["It is a strange season for lanterns.", "Forgive me. Should I know what that is?", "It is very... smooth."],
                &["What's that, a new sort of lamp?", "If it's a drill, you're holding it backwards.", "Where's the handle? There's always a handle."],
                &["That's come out of the sea, that has. Put it back.", "I've seen a fish with a light like that on it.", "Don't tell me it's lucky. I can see it isn't."],
                &["The old walls have a picture of that. Nobody could ever say what it was.", "Is it a gift? One should say so first.", "My grandmother would have covered it with a cloth."],
                &["It has no number on it. What is it?", "They have those. In the far hall. I never saw what for.", "Is it for us?"],
            ]);
            v.when(is("curious"), &["Can I see? No, hold it still. What's that bit?", "Oh, what does this part do?", "Turn it round. Go on. Does it open?"]);
            v.when(is("superstitious"), &["Don't point that at me till I know what it is.", "It's looking at me. Why is it looking at me?"]);
            v.when(is("anxious"), &["Is it dangerous? It's not dangerous, is it? Is it?"]);
            v.when(is("joker"), &["Let me guess. A trumpet.", "Is it a boy or a girl?"]);
            v.when(is("clever") || is("bookish"), &["There's no join in it. How is there no join in it?"]);
            v.when(is("vain"), &["Does it come in other colours?"]);
            v.when(is("hot-tempered"), &["Get that gadget out of my face."]);
            v.when(is("sceptical"), &["Go on, then. What's it supposed to do?"]);
            v.when(is("shy"), &["Um. Sorry. What's that?"]);
            v.when(m.smith(), &["Who cast that? That's not cast. What IS that?", "Where are the screws? Everything has screws."]);
            v.when(m.me.role == Scientist || m.me.role == Scholar, &["Where did you dig that up? Don't move. Where EXACTLY?", "That's not a metal. That's not even trying to be a metal."]);
            v.when(m.feeds(), &["Is it for pastry?", "If that's a whisk I'll take two."]);
            v.when(m.holy(), &["Is it holy? Or is it the other thing?"]);
            v.when(m.healer(), &["I've a cupboard full of instruments and not one of them glows."]);
            v.when(m.land(), &["Will it keep the crows off?", "What's it eat?"]);
            v.when(m.plays(), &["What key is it in?"]);
            v.when(m.sells(), &["What would you want for it? What IS it?", "I could sell that. I don't know as what, but I could sell it."]);
            v.when(m.law(), &["I'll need to know what that is, please.", "Is there a permit for that? Is there a word for that?"]);
            v.when(m.hums(), &["It's humming. Is it humming at me?", "Pretty. Does it always hum like that?"]);
            v.when(m.star(), &["It's warm from here. Why can I feel it from here?", "Did that come down with the star? They said something came down with the star."]);
            v.when(m.of(Maker::Husbandry), &["It smells like a barn. Like a barn that's gone wrong.", "Is that... skin?"]);
        }

        // ------------------------------------------------------------- pointed at them by somebody they like
        Say::Elsewhere => {
            v.any(&[
                "Would you mind pointing that somewhere else?", "Mind where you wave that, {you}.", "That's not funny, {you}. Put it down.", "{you}. The end. Mind the end.", "Is it loaded? Don't tell me. Just move it.", "I'd like to keep all of this, if it's the same to you.",
                "Point it at something you don't like.", "Down a bit. And left. And away.", "You'll have somebody's eye out.", "What did I do to deserve that end of it?",
            ]);
            v.folk(m, [
                &["Not in the lane, {you}.", "Put that away before you frighten the hens.", "Were you raised in a barn? Even in a barn you'd point it at the floor."],
                &["Darling. The muzzle.", "You are pointing your accident at me, {you}.", "I see we are dispensing with hello."],
                &["{you}. Finger. Off. The trigger.", "Can you not? I've just had this cleaned.", "Hi! Hello! That's a {thing}!"],
                &["Wrong target, {you}.", "Safety. That's the little switch.", "You flag me again, you're buying the noodles."],
                &["We point that at enemies, {you}. Are we enemies?", "My mother said you would be the death of me.", "Lower it. I have not finished my list."],
                &["The wind is blowing your {thing} this way, {you}.", "Among friends it looks at the floor.", "I am sure you did not notice where it was looking."],
                &["Oi! Point your end at the wall, {you}!", "You owe me a beer for that. And a clean pair of breeches.", "Mind that! I'm not insured!"],
                &["Swing your bows round, {you}.", "Not at your friends. Not on any day.", "Stow it, {you}, before it goes off and we both feel silly."],
                &["Let it look at the sand, {you}.", "Friends show each other the handle.", "The sun is in your eyes, I think. That is me."],
                &["That is the wrong end, {you}. I know the ends.", "Please turn it. I do not like to be in front."],
            ]);
            v.when(is("joker"), &["If I die I'm haunting your kitchen.", "Is this about the money I owe you?"]);
            v.when(is("anxious"), &["{you}, please, please mind that.", "It could go off. They go off. You hear about it all the time."]);
            v.when(is("hot-tempered"), &["Move it, or I'll move it for you."]);
            v.when(is("steady"), &["Muzzle down, {you}. There. Thank you."]);
            v.when(is("vain"), &["Not the hair."]);
            v.when(m.law() || m.fights(), &["Two rules, {you}. That's both of them.", "Treat them all as loaded. Especially when they aren't."]);
            v.when(m.healer(), &["I've sewn up three friends of friends this year. Down, please."]);
            v.when(m.kin_child(), &["I brought you into this world, {you}. Point it at the floor.", "I taught you better than that. Did I teach you better than that?"]);
            v.when(m.kin_spouse(), &["Is this about the washing-up?", "We could simply talk, {you}. Other couples talk."]);
            v.when(m.blade(), &["You could peel somebody with that. Not me, please."]);
            v.when(m.shock(), &["Is it on, {you}? {you}. Is it ON?"]);
        }

        // ------------------------------------------------------------- shown, so that it need not be used
        Say::Warn => {
            v.any(&[
                "You see this? One step more.", "I don't want to use it. I will, though.", "Back. Back, I said.", "This is the polite bit.", "That's near enough.", "I'll only say it once.", "It's not for show.", "Turn round. Keep walking.", "Don't make me find out if I can.",
                "You can still go home. That's the best offer you'll have today.",
            ]);
            v.folk(m, [
                &["I've used this on bigger things than you, and they had horns.", "Off you go home, now.", "You'll not come one step nearer that door."],
                &["I should hate to have to apologise to your mother.", "I count to three. I was taught to do it slowly.", "There is still time for you to have been somewhere else."],
                &["Not today. I'm on the clock.", "Walk away. It's free.", "Seriously? Over this? Seriously?"],
                &["Look at it. Now look at the door.", "You've got a nice face. Take it somewhere.", "Last stop. Everybody off."],
                &["There is room in the ground. There is always room.", "I will not ask a second time. I have never had to.", "Go. Live a little longer. It is not much, but it is yours."],
                &["It has been drawn. It does not like to be drawn for nothing.", "Go home before the snow covers your tracks.", "I would be sorry. I would be sorry for a whole season."],
                &["Fancy it? No? Good. Hop it.", "I've a hard head and this. What have you got?", "I've moved bigger rocks than you before breakfast!"],
                &["Put about, or go down.", "I've buried better at sea.", "There's a tide going out. Be on it."],
                &["The shadow knows when to leave. Be the shadow.", "I have warned you. The sun heard me.", "Step back. The vultures are not particular."],
                &["Stand. Stay. It will not hurt if you stand.", "That is the line. You are at the line."],
            ]);
            v.when(is("hot-tempered"), &["Go on. GO ON. Give me a reason.", "I've been wanting to all DAY."]);
            v.when(is("anxious") || is("shy"), &["S-stay there! I mean it! I think I mean it!", "I don't know how hard this hits. Please don't let's find out."]);
            v.when(is("steady"), &["No.", "Think it over. I've got all evening."]);
            v.when(is("kind"), &["Please don't make me. Please."]);
            v.when(is("joker"), &["Do you want to see a trick?"]);
            v.when(m.law(), &["Watch! Stand where you are.", "Drop it, and we'll call this a warning.", "You know what this is. Everybody knows what this is."]);
            v.when(m.pours(), &["Bar's shut. For you."]);
            v.when(m.land(), &["This is for foxes. You're starting to look like a fox."]);
            v.when(m.shock(), &["Hear that? That's forty sheep's worth.", "It only takes a touch. Ask anybody who's had one.", "One touch and your legs go home without you."]);
            v.when(m.fire(), &["Do you like that coat?"]);
            v.when(m.gun(), &["There's one of you, and I've {feed} left over.", "It goes through doors. You're not even a door."]);
            v.when(m.blade(), &["It's sharper than I am."]);
            v.when(m.rough() && m.flies(), &["I've no idea what it'll do. Have you?"]);
        }

        // ------------------------------------------------------------- a fine one, on somebody else
        Say::Nice => {
            v.any(&[
                "That's a fine {thing} you have there.", "Where did you get that?", "Now that is what I call a {thing}.", "I'd give a month's pay for one like that.", "May I? No. No, I'd only want one.", "Somebody loved that when they made it.", "Look at that. No, LOOK at it.",
                "That suits you, that does.", "You don't see many of those about.", "If you ever get tired of it, you know where I live.", "That's not a {thing}. That's a piece of furniture. I mean it kindly.",
            ]);
            v.folk(m, [
                &["That's somebody's best work, that is.", "You want to hang that over a mantel.", "I'd be frightened to use it. I'd just sit and look at it."],
                &["What exquisite taste. In weapons, I mean.", "One sees so few that are properly proportioned.", "I had an uncle who would have wept."],
                &["Okay, that's actually gorgeous.", "What did that set you back? Don't tell me. How much?", "I'd never dare take that on the tram."],
                &["Clean. Very clean.", "Nice iron. Don't carry it like that in this street.", "That's real? That's not a copy?"],
                &["That is a serious object.", "Such a thing one leaves to somebody.", "At last. Something with a little weight to it."],
                &["It is quiet, for a weapon. I mean that well.", "Whoever made that was not in a hurry.", "One would like to see it on a stand, with nothing else in the room."],
                &["Now THAT'S a bit of metal!", "Look at the joins on that. LOOK at them!", "Give us a hold! Go on! I'll give it back!"],
                &["She's a beauty. What do you call her?", "I'd trade you a boat for it. A small boat.", "That's been somewhere, that has."],
                &["The hands that made that knew something.", "The sun sits well on it.", "My grandfather had one, and was buried holding it. I see why."],
                &["It has a good finish. One. Two. No faults.", "You are allowed to carry that? You are allowed?"],
            ]);
            v.when(is("vain") || is("preppy"), &["It goes with your coat. Did you plan that? I'd have planned it.", "Would it go with my coat, do you think?"]);
            v.when(is("greedy"), &["What's it worth? Roughly. No, exactly."]);
            v.when(is("anxious"), &["It's lovely. Is it loaded? It's lovely."]);
            v.when(is("joker"), &["Mine's going to be so jealous."]);
            v.when(is("thrifty"), &["That's a year's rent hanging off your shoulder."]);
            v.when(is("romantic"), &["That's got a story, that has. What's the story?"]);
            v.when(is("curious"), &["Does it pull to one side? They say those pull to one side."]);
            v.when(m.smith(), &["Who did the joints on that? I'd like to shake their hand. Or break it.", "That's proper work. I can hear how it was done."]);
            v.when(m.law() || m.me.role == Soldier, &["They issue us nothing like that.", "I carried one nearly like it for six years. Mine pulled left."]);
            v.when(m.me.role == Hunter || m.me.role == Explorer, &["What's it weigh? I'd carry that up a hill."]);
            v.when(m.sells(), &["I could find a buyer for that by supper. Say the word."]);
            v.when(m.holy(), &["The workmanship, I mean. Only the workmanship."]);
            v.when(matches!(m.me.role, Painter | Jeweller | Glazier | Potter), &["The colour on that. How do they get that colour?"]);
            v.when(m.reads(), &["There's a drawing of one like it in the library. It doesn't do it justice."]);
            if m.knows() {
                v.when(m.of(Maker::Hob), &["That's one of Hob's. You can tell by the patience in it."]);
                v.when(m.of(Maker::Verrier), &["A Verrier! Do they still make you wait two years?", "Verrier. You could be buried in that. With that, I mean."]);
                v.when(m.of(Maker::Union), &["Union Arms. My dad had one. It still works. He doesn't."]);
                v.when(m.of(Maker::Quietline), &["I didn't even see that. That's how you know it's a Quietline."]);
                v.when(m.of(Maker::Raijin), &["Is that a Raijin? Does it do the noise?"]);
                v.when(m.of(Maker::Eisenbart), &["Eisenbart. You could hold a castle door shut with that."]);
                v.when(m.of(Maker::Shirakawa), &["That's from Shirakawa, isn't it? Has it ever been drawn?"]);
                v.when(m.of(Maker::Cinderlock), &["That's Cinderlock brass. You can smell it from here."]);
                v.when(m.of(Maker::Wrackham), &["A Wrackham! How many barrels has she got? All of them?"]);
                v.when(m.of(Maker::Sethar), &["House of Sethar. Mind who's behind you at noon."]);
                v.when(m.of(Maker::Gutter), &["You made that? Out of THAT?"]);
                v.when(m.of(Maker::Tarnish), &["Is that a Tarnish? Whose was it? Never mind."]);
                v.when(m.of(Maker::Visitor), &["That came down with the star, didn't it? Can I stand near it?"]);
                v.when(m.of(Maker::Husbandry), &["That's one of theirs. You took that off one of THEM?"]);
                v.when(m.of(Maker::Elder), &["It makes my fillings ache. It's beautiful."]);
            }
            v.when(m.of(Maker::Nobody), &["That's a very good stick. I mean it. That's a VERY good stick."]);
            v.when(matches!(m.class, Some(Class::Sword | Class::Curved | Class::Great)), &["What an edge. I can feel it from here."]);
            v.when(m.class == Some(Class::Bow), &["What does she draw? I couldn't bend that."]);
            v.when(m.class == Some(Class::Revolver), &["I like a thing you can hear the clicks on."]);
            v.when(matches!(m.class, Some(Class::Long | Class::Rail)), &["You could knock on a door in the next town with that."]);
            v.when(m.class == Some(Class::Rotary), &["Do you need a permit for that, or a cart?"]);
            v.any(&["Well, that's handsome.", "You could hang that in a hall.", "I'd know that {thing} again anywhere.", "They don't make them like that. They never did, come to think.", "Now I feel underdressed.", "Somebody went without sleep for that.", "Turn it round. Slowly. Oh, that's nice.", "I want to say something clever, and all I've got is: look at that.", "My neighbour has one. Not like that. Nobody's is like that.", "I'd polish that every evening, and twice on Restdays.", "Is it heavy? It looks as if it ought to be.", "You'll have people following you down the street. I already am.", "If that had a chair, I'd offer it a drink.", "That's the first sensible thing I've seen all day.", "That would look well on me. Everything does, but that would.", "Leave it to me in your will. I'm only half joking.", "It's got a face, that one. A good one.", "Would you mind walking past again?", "One doesn't need a {thing}. One does want that {thing}.", "I'd have it framed.", "That's how a {thing} ought to look. I didn't know until now.", "Does it know how good it looks? It looks as if it knows.", "I'd be nicer to you than I usually am, with that on you.", "Whoever sold you that is sorry by now."]);
            v.folk(m, [
                &["That'd stop a fox by being looked at.", "Our smith would cry into his apron."], &["It makes the rest of the room look borrowed.", "I believe that is what they call restraint. Or the opposite."],
                &["Can I get a picture? Not for anything. Just to have.", "That's nicer than my flat."], &["Someone's been saving up. Or someone's been busy.", "I'd lock my door with that inside."],
                &["It would be an honour to be shot with that. A short one.", "Black goes with everything. So does that."], &["I should like to see it when it snows.", "It has good manners."],
                &["My gran would've pulled a cart for that!", "That's not metal, that's music!"], &["I'd not throw that overboard for ballast.", "She'd fetch a harbour, and change."],
                &["You carry a small piece of noon.", "I would walk a day for a look at that."], &["It has been kept clean. Somebody was allowed to.", "I like it. I am allowed to like things now."],
            ]);
        }

        // ------------------------------------------------------------- and one they would not be seen dead with
        Say::Ugly => {
            v.any(&[
                "You carry that about? On purpose?", "I wouldn't be buried with that.", "Somebody ought to put that out of its misery.", "What happened to it?", "Did it come like that?", "Is it a weapon, or an accident?", "Does your mother know you go out with that?",
                "I've seen better things come up in a bucket.", "I'd keep it under the coat, if I were you.",
            ]);
            v.folk(m, [
                &["We've a scarecrow with a better one.", "I'd not poke the fire with that.", "Bless you. Did you find it in a hedge?"],
                &["How brave of you to be seen with it.", "Is it an heirloom? My condolences to the family.", "One could wear gloves, I suppose."],
                &["That's a look, I suppose.", "Is it ironic?", "Did you lose a bet?"],
                &["That's not street. That's gutter.", "Throw it in the canal. The canal won't mind.", "Bold. Wrong, but bold."],
                &["It offends. Cover it.", "That is not a weapon. That is an apology.", "I have seen coffins with more joy in them."],
                &["It has... character.", "One could plant something in it.", "The maker must have been very tired."],
                &["I've shovelled better than that!", "What's it made of, regrets?", "That's not rust, that's a cry for help!"],
                &["I'd not use that for ballast.", "That's come off a wreck, and ought to go back on one.", "Even the crabs would leave it."],
                &["Even the vulture leaves something.", "Bury it. Perhaps it will grow into a better one.", "There is a proverb about that. It is not a kind one."],
                &["That would not pass. They would put it in the other bin."],
            ]);
            v.when(is("kind") || is("gentle"), &["It's... well. I'm sure it's very practical.", "Is it comfortable, at least?"]);
            v.when(is("hot-tempered"), &["Get that ugly thing away from me."]);
            v.when(is("joker"), &["I'm not laughing at it. I'm laughing near it."]);
            v.when(is("vain"), &["With THAT coat?", "It doesn't even go with the boots."]);
            v.when(m.smith(), &["Who did that? Give me the name. I want to see their hands."]);
            v.when(m.me.role == Soldier || m.law(), &["I've seen recruits with worse. Briefly."]);
            v.when(m.w.as_ref().is_some_and(|w| w.piece.worn > 60), &["Is that rust, or is that what's holding it together?"]);
            v.when(m.of(Maker::Gutter), &["Did you win a fight with a drainpipe?"]);
            v.when(m.of(Maker::Husbandry), &["You'd carry THAT? After what they do with them?"]);
        }

        // ------------------------------------------------------------- just picked up, and pleased with it
        Say::Mine => {
            v.any(&[
                "Oh, you're coming home with me.", "Well now. Look at you.", "Finders keepers.", "That will do nicely.", "Nobody's, is it? It is now.", "Hello, you.", "What sort of fool leaves that lying about? A generous one.", "I'll just look after this.", "Mine.",
                "It's not stealing if it's on the floor.",
            ]);
            v.folk(m, [
                &["Waste not, want not.", "You'll do for the foxes.", "Look at that. And I only came out for eggs."],
                &["Abandoned! How shocking. Come here.", "It would be rude to leave it.", "Every orphan deserves a good home."],
                &["Street find. Best kind.", "No tag, no ticket, no problem.", "Okay. OKAY. Good day so far."],
                &["Nobody saw that. Good.", "Number's filed off. Perfect.", "Finally. Something goes my way."],
                &["The dead do not need it.", "I will carry it until somebody takes it from me.", "So. You also were left behind."],
                &["You were cold there, weren't you.", "Somebody put you down. I will not ask why.", "It fits the hand. That is a kind of answer."],
                &["Ha! First bit of luck since payday!", "Up you come! There's room in the barrow!", "Look at the weight on that!"],
                &["Salvage. That's the law of the sea. This counts as sea.", "Flotsam's flotsam.", "The tide giveth."],
                &["What is left in the road belongs to the road. I am on the road.", "I take it, and I say thank you to whoever is listening.", "Fate has dropped something. I have picked it up."],
                &["It is not counted. It is not on any list. It is mine.", "I have never had one thing. This is one thing."],
            ]);
            v.when(m.own_name(), &["{name}. It's written on it. Hello, {name}.", "{name}, is it? Well, I'm {me}."]);
            v.when(is("greedy"), &["That's worth... oh, that's worth a LOT."]);
            v.when(is("honest"), &["I'll ask if it's anybody's. In a bit."]);
            v.when(is("sly"), &["I was never here. Neither was this."]);
            v.when(is("superstitious"), &["If you're cursed, I'll put you back. After."]);
            v.when(is("vain"), &["Where's a mirror when you want one?"]);
            v.when(is("anxious"), &["There. Now I feel better. Do I feel better? A bit."]);
            v.when(is("thrifty"), &["Not a coin. Not ONE coin."]);
            v.when(m.me.role == Soldier || m.me.role == Raider, &["That's better than what they issue."]);
            v.when(m.law() && m.me.role != Soldier, &["Evidence. For now."]);
            v.when(m.idle(), &["That's a month of suppers, that is."]);
            v.when(m.smith(), &["Bit of oil, new spring. You'll be all right."]);
        }

        // ------------------------------------------------------------- in the hand, and no idea
        Say::Puzzle => {
            v.any(&[
                "Which end does it come out of?", "What in the world...", "How does one even hold it?", "Does this... no. Does THIS...", "There ought to be a book with it.", "It clicked. Should it click?",
                "Is it on? How would I know if it's on?", "Perhaps it's only half of something.", "If I press that, and it's the wrong one...", "It's looking at me.",
            ]);
            v.folk(m, [
                &["I can work a churn. How hard can it be?", "Somebody's going to have to come and show me."],
                &["One must simply hold it as if one knew.", "There is usually a servant for this."],
                &["Where's the switch? There's always a switch.", "Do I shake it? I feel like I'm meant to shake it."],
                &["No port, no screen, no label. Rude.", "Boot, you ugly thing."],
                &["Who makes a thing and does not say what it is for?", "It keeps its secret. I respect that. A little."],
                &["It does not want to be understood today.", "Forgive me. I am holding you wrong, I think."],
                &["When in doubt, hit it. No. Maybe not.", "Righty tighty. Lefty... that's not a screw."],
                &["There's no rope on it. How can it work with no rope?", "She's got no bow and no stern. How d'you steer her?"],
                &["The old ones left no instructions. They never do.", "I will ask it nicely. Then I will ask it in the old tongue."],
                &["No number. No tag. What are you for?"],
            ]);
            v.when(is("curious"), &["Oh, you are INTERESTING.", "That bit turns. Oh, THAT bit turns as well."]);
            v.when(is("anxious"), &["I'm going to put it down. Slowly.", "Don't go off. Please don't go off."]);
            v.when(is("joker"), &["Abracadabra.", "It's either a weapon or a very bad flute."]);
            v.when(is("clever"), &["That turns. So that turns that. So...", "Air goes in there. So what comes out?"]);
            v.when(is("hot-tempered"), &["Work, you stupid thing!"]);
            v.when(is("superstitious"), &["I don't like how light it is."]);
            v.when(m.star(), &["There's no trigger. Is this the trigger?", "It's warm. Why is it warm?", "There's not one screw in it."]);
            v.when(m.hums(), &["It's humming a tune. I KNOW that tune."]);
            v.when(m.of(Maker::Elder), &["It's heavier than it was a minute ago."]);
            v.when(m.of(Maker::Husbandry), &["It's breathing. Is it breathing?"]);
            v.when(m.gun(), &["So the little things go in there, and come out... oh."]);
        }

        // ------------------------------------------------------------- nothing left in it
        Say::Dry => {
            v.any(&["Loading!", "I'm out!", "Give me a moment!", "Empty!", "One second!", "Keep them off me, I'm loading!", "Don't anybody move!", "That was the last one!"]);
            v.folk(m, [
                &["Half a tick!", "Hold on, hold on, I'm all thumbs!"], &["One moment, if you'd be so good!", "A brief interval!"], &["Loading! Don't shoot me while I'm, loading!", "Time out!"], &["Dry. Cover me.", "Cycling."], &["Wait. I said WAIT.", "It is empty. So was the last one."],
                &["A moment.", "Please. A moment."], &["Hang on, hang on, butterfingers!", "Who's got my, never mind, found it!"], &["She's empty! Stand by to load!", "All hands to the powder!"], &["Patience! Patience!", "The jar is empty. I fill the jar."], &["None left. None. Counting again."],
            ]);
            v.when(is("anxious"), &["Where do they go? Where do they GO?", "I dropped it. I dropped it, I dropped it!"]);
            v.when(is("joker"), &["Talk among yourselves!"]);
            v.when(is("steady"), &["Loading. Stay down."]);
            v.when(m.string(), &["Arrows! Who's got arrows?"]);
            v.when(m.class == Some(Class::Scatter), &["This takes a while!", "Powder, wad, ball. Powder, wad... no, ball!"]);
            v.when(m.fire(), &["Tank's dry!"]);
            v.when(matches!(m.class, Some(Class::Arc | Class::Emitter | Class::Baton | Class::Prod | Class::Stick)), &["It's flat! Cell's flat!"]);
            v.when(m.class == Some(Class::Rotary), &["That was ALL of them?"]);
        }
        Say::Jam => {
            v.any(&["Damn this thing!", "Oh, come on!", "Stuck. It's stuck!", "Not now. Not NOW.", "Click? What do you mean, click?", "Come ON, you lump!", "It worked yesterday!", "Of all the times!", "Who cleaned this? Did anybody clean this?"]);
            v.folk(m, [
                &["Behave, you daft article!", "You had a new spring at Sickle! What more do you want?"], &["Oh, for pity's sake!", "How perfectly typical!"], &["Are you KIDDING me?", "I want my money back!"], &["Cheap junk.", "Of course. Of course it does."],
                &["It fails. Naturally.", "Even iron has given up."], &["It is sulking.", "Not now, little one. Not now."], &["Shift, you rusty swine!", "MOVE, you son of a bucket!"], &["She's fouled!", "Cursed. I SAID it was cursed."], &["It too has its day of rest.", "The wise man would now walk away."],
                &["It has stopped. Things stop."],
            ]);
            v.when(is("hot-tempered"), &["WORK! WORK, you piece of...!"]);
            v.when(is("anxious"), &["No no no no, not now, please not now."]);
            v.when(is("steady"), &["Stoppage.", "Tap. Pull. Look. There."]);
            v.when(is("joker"), &["Nobody panic. I'll do it for all of us."]);
            v.when(m.of(Maker::Gutter), &["It's not meant to make that noise.", "There goes a bit of it."]);
            v.when(m.of(Maker::Union), &["It never jams! They SAID it never jams!"]);
            v.when(m.of(Maker::Tarnish), &["One careful owner, my foot!"]);
            v.when(m.of(Maker::Verrier), &["For this PRICE!"]);
            v.when(m.of(Maker::Cinderlock), &["Too hot! She's seized!"]);
            v.when(m.string(), &["The string's slipped! The STRING'S slipped!"]);
        }
        Say::Oops => {
            v.any(&[
                "It just went off!", "I didn't touch anything! I swear I didn't!", "Is everybody... is anybody hurt?", "That wasn't me. That was IT.", "So THAT'S what that does.", "I'm sorry! I'm sorry! I'm so sorry!", "Nobody saw that.", "Well. It works.", "Don't look at me!",
            ]);
            v.folk(m, [
                &["There goes the thatch.", "Oh my stars, the chickens!"], &["I meant to do that. No, I didn't.", "Do excuse me."], &["Who leaves these things LOADED?", "Sorry! Sorry! Learning curve!"], &["You saw nothing.", "Huh. Kicks."], &["So. It works.", "It was the wall or me. I regret the wall."],
                &["Forgive me. Forgive me. Forgive me.", "The echo is still going. Listen."], &["HA! Did you SEE that?", "Everybody still got everything? Good!"], &["Shot across the bows! Sorry! Sorry!", "Man the pumps!"], &["It spoke. I did not ask it to.", "I am ashamed before the wall."], &["It counted one. Was it one of us?"],
            ]);
            v.when(is("anxious"), &["Take it. Somebody take it off me. TAKE it!", "I can't put it down. What if it does it again when I put it down?"]);
            v.when(is("joker"), &["Ta-daa.", "And for my next trick."]);
            v.when(is("clever"), &["Right. That's the trigger, then."]);
            v.when(is("squeamish"), &["Is that blood? Is that MY blood?"]);
            v.when(is("vain"), &["My eyebrows!"]);
            v.when(m.fire(), &["Is that on fire? Is that meant to be on fire?"]);
            v.when(m.shock(), &["My hair's standing up. All of it."]);
            v.when(m.harm() == Some(How::Blast), &["Was that wall important?"]);
            v.when(matches!(m.harm(), Some(How::Beam | How::Plasma)), &["There's a hole in that. A very neat one."]);
        }

        // ------------------------------------------------------------- what is wrong with them now
        Say::Numb => {
            v.any(&[
                "My {limb}. I can't feel my {limb}.", "It won't move. Why won't it move?", "My {limb}'s gone dead.", "It's just hanging there. Look at it. It's just hanging there.", "Come on. Come on, MOVE.", "That's not my {limb}. It doesn't feel like my {limb}.",
                "Pins and needles. No. Knives.", "I'm telling it to and it won't.",
            ]);
            v.folk(m, [
                &["It's like a ham. It's like somebody hung a ham on me.", "Wake up, you great lump. Wake up."], &["How undignified. It simply hangs there.", "I seem to have mislaid my {limb}."], &["It's asleep. It's just asleep. Right?", "Okay, that's not normal. Is that normal?"], &["{limb}'s offline.", "No signal. No signal in that at all."],
                &["It is not dead. It is only pretending.", "So. One of us has gone ahead."], &["It feels like somebody else's.", "It has gone somewhere without me."], &["Wake UP, you lump of meat!", "I've had props go like that. Then the roof goes."], &["It's gone slack as a wet sail.", "I'm listing. I'm LISTING."],
                &["It sleeps. Let it sleep. Let it wake.", "My {limb} has gone to visit the ancestors."], &["One does not answer. The others do.", "They will mark that down."],
            ]);
            v.when(m.limb == "arm", &["I can't shut my hand.", "I dropped it. My fingers just let go."]);
            v.when(m.limb == "leg", &["My knee's gone. It just folded.", "I can't stand on it. I can't stand on it!"]);
            v.when(is("anxious"), &["What if it doesn't come back? What if it NEVER comes back?"]);
            v.when(is("joker"), &["Could somebody scratch my nose?"]);
            v.when(m.healer(), &["It's the nerve. It's only the nerve. It'll come back. It'll come back."]);
            v.when(m.plays(), &["Not that one. I need that one. I NEED that one."]);
        }
        Say::Burning => {
            v.any(&["Put it out! Put it out!", "I'm burning! Help me!", "Aaah! Water! Somebody!", "Get it off! Get it OFF!", "It won't go out!", "WATER!", "Oh God, oh God, my coat!", "Roll. Roll! Somebody said ROLL!", "Help me! HELP me!", "It's on my back! Is it on my back?"]);
            v.folk(m, [&["The trough! Where's the trough!"], &["My sleeves! My SLEEVES!"], &["Somebody DO something!"], &["Kill it! KILL it!"], &["Not like this! Not like THIS!"], &["Snow! SNOW!"], &["Sand! Get the sand!"], &["The sea! Where's the SEA!"], &["The sand! Throw SAND!"], &["Please! PLEASE!"]]);
            v.when(is("vain"), &["Not my hair! NOT MY HAIR!"]);
            v.when(is("joker"), &["This isn't funny! This isn't FUNNY!"]);
        }
        // the moment it is done to them. (Teeth that chatter cut it up by themselves: `talk::tone`)
        Say::Struck => {
            v.any(&[
                "Agh!", "Aah! Ah. Ah.", "Why? WHY?", "Help me. Please.", "It hurts. God, it hurts.", "My {part}! My {part}!", "Ow! OW!", "No! No, no, NO!", "What did you DO?", "Somebody! SOMEBODY!", "I haven't done anything! I haven't DONE anything!",
                "Get away! Get AWAY from me!", "Oh. Oh no. Oh no.", "Stop it! Just STOP it!", "I'm hurt. I'm really hurt.", "Is it bad? Tell me it's not bad.", "That... that really...", "Not my {part}! I need that!", "I felt that go in. I FELT that.", "You're mad! You're stark MAD!",
                "Ah! Ah, that's... ah!", "Enough! ENOUGH!", "Mercy! Have some MERCY!", "I give up! I give UP!", "Don't let me fall. Don't let me...",
            ]);
            v.folk(m, [
                &["Oh, mother! Oh, MOTHER!", "The bell! Somebody ring the BELL!", "I've got animals to feed! You can't... ah!"], &["You dare! You DARE!", "This is... this is an OUTRAGE!", "Fetch somebody! Fetch EVERYBODY!"],
                &["What is WRONG with you?", "Call someone! Call SOMEONE!", "This isn't happening. This isn't HAPPENING."], &["Should have... should have ducked.", "You're dead. You hear me? You're DEAD.", "Cheap shot! That was a CHEAP...!"],
                &["Good. GOOD. I was nearly bored.", "Is this how it is? Is this how it ENDS?", "I will write your name down. I will WRITE it."], &["Ah. ...Ah.", "I did not see that. I should have seen that.", "Forgive me. I must... I must sit."],
                &["You ROTTEN...!", "I'll have your BEARD for that!", "Right in the {part}! Right in the ROTTEN {part}!"], &["I'm holed! I'm HOLED!", "All hands! ALL HANDS!", "I'll see you drown! I'll see you DROWN!"],
                &["The sun SAW that!", "My blood is on your sand! On YOURS!", "May your well go DRY!"], &["One. Please let it only be one.", "I complied! I COMPLIED!", "Which rule was it? WHICH RULE?"],
            ]);
            match m.sore.map(|d| d.how) {
                Some(How::Shock) => {
                    v.only(true, &["Nnngh! No more! NO MORE!", "Stop! STOP! Please!", "My teeth! My TEETH!", "Get it off me! Get it OFF!", "I can't let go! I can't...!", "It's in my {part}! It's still in my {part}!", "I can TASTE it!", "No more. No more, no more, no more.", "My hands won't... my hands won't...", "Turn it off! Turn it OFF!"]);
                    v.when(m.times > 1, &["Not again! Not AGAIN!", "Not the {part}! Not the {part} again!", "I said I'd DO it! I SAID!"]);
                }
                Some(How::Gun | How::Heavy) => v.when(true, &["I'm hit!", "You shot me. You SHOT me.", "It's in my {part}!", "Is that mine? Is that blood mine?", "Oh. Oh, that's not good."]),
                Some(How::Shot) => v.when(true, &["I'm full of it! I'm full of HOLES!", "My {part}! There's more than one! There's a LOT of them!"]),
                Some(How::Bow) => v.when(true, &["There's an arrow in me!", "Don't pull it! DON'T pull it!"]),
                Some(How::Edge | How::Point) => v.when(true, &["You cut me!", "It's open! My {part}, it's OPEN!", "Hold it shut! Somebody hold it shut!"]),
                Some(How::Club | How::Blunt) => v.when(true, &["My {part}! I heard it go!", "All right! ALL RIGHT!", "I'm down! I'm down already!"]),
                Some(How::Crush) => v.when(true, &["It's broken. It's broken. I HEARD it.", "It's bending the wrong way!"]),
                Some(How::Whip) => v.when(true, &["That's skin! That's my SKIN!", "I'm not a beast! I'm not a BEAST!"]),
                Some(How::Fire) => v.when(true, &["It burns! It BURNS!", "I'm alight! I'm ALIGHT!"]),
                Some(How::Cold) => v.when(true, &["It's cold! Why is it so COLD?", "I can't bend it! It's gone stiff!"]),
                Some(How::Acid) => v.when(true, &["It's eating me! Get it OFF!", "It's still going! Why is it still GOING?"]),
                Some(How::Plasma | How::Beam) => v.when(true, &["It went straight through. It went straight THROUGH me.", "I can see... I can see through my {part}."]),
                Some(How::Sonic) => v.when(true, &["My ears! MY EARS!", "Make it stop! It's in my HEAD!"]),
                Some(How::Force) => v.when(true, &["What... what HIT me?", "Who pushed me? WHO PUSHED ME?"]),
                Some(How::Toxin) => v.when(true, &["Something stung me. What was in that? WHAT WAS IN THAT?", "It's going up my {part}. I can feel it going up."]),
                Some(How::Blast) => v.when(true, &["I can't hear! I can't hear ANYTHING!", "Where's... where's my other boot?"]),
                _ => {}
            }
            v.when(m.times > 1, &["Again? AGAIN?"]);
            v.when(m.known > 0.2 && m.like > 0.05, &["{you}! It's ME!", "{you}, WHY?"]);
            v.when(is("brave") && !m.sore_from(How::Shock), &["Is that all? Is that ALL?"]);
        }

        // ------------------------------------------------------------- after
        Say::Still => {
            v.any(&["They say it heals. The skin does.", "It's not the {part}. It's that I couldn't do anything. I couldn't do ANYTHING.", "I go the long way round now. I don't tell people why.", "I count things, since. Railings. Steps. It helps."]);
            v.when(m.who_known() && !m.sore_lead(), &["{who} put {with} to my {part}. That was {ago}."]);
            v.when(m.who_known() && m.sore_lead(), &["{who} shot me in the {part}. That was {ago}. We'd been getting on so well."]);
            v.when(m.who_known(), &["It was {who}. I'd said good morning to them, the day before.", "You know what {who} did to me? With {with}?", "I crossed the road to get away from {who} this morning. I'm a grown {adult} and I crossed the road."]);
            v.when(!m.who_known() && m.blame(), &["Somebody I'd never seen before. With {with}. Just like that.", "I never even knew their name. You'd think you'd get a name."]);
            v.when(m.class.is_some(), &["You see that mark? That's from {with}.", "It was {with}, {ago}. I'd never been afraid of a THING before."]);
            v.when(m.times > 1, &["{times}. You'd think one would get used to it. One doesn't.", "It's been {times} now. The first is the worst, and then they're all the worst."]);
            v.when(m.sore_from(How::Shock), &["I can't hear one of those crackle without my teeth hurting.", "I taste pennies. All the time. Nothing else tastes of anything.", "I dropped a cup when the kettle clicked. A CLICK."]);
            v.when(m.sore_from(How::Shock) && (m.hand() || m.leg()), &["It still goes numb when the weather turns.", "My {part} jumps by itself, some nights. I lie there and watch it."]);
            v.when(m.hand(), &["I still can't feel the ends of my fingers.", "I pour with the other hand now. Had you noticed?"]);
            v.when(m.leg(), &["I take the stairs one at a time now. Like my gran."]);
            v.when(m.sore_lead(), &["I was shot in the {part}. You'd think there'd be more to say about it.", "There's a bit of it still in there. It tells me when it's going to rain."]);
            v.when(m.sore_from(How::Fire), &["Every time somebody strikes a match.", "I've no candles in the house now. I sit in the dark and call it restful."]);
            v.when(m.sore_from(How::Whip), &["I don't take my shirt off by the river any more."]);
            v.when(m.sore_from(How::Edge) || m.sore_from(How::Point), &["It opens a little when I laugh. So I've stopped."]);
            v.when(m.sore_from(How::Sonic) || m.sore_from(How::Blast), &["There's a bell in my left ear and nobody ringing it."]);
            v.when(m.sore_from(How::Acid), &["It healed like candle wax. Do you want to see? No. No, you don't."]);
            v.when(m.sore_from(How::Cold), &["I wear two gloves on that side now. It's never been warm since."]);
            v.folk(m, [
                &["I'm all right with the bread. It's when I'm waiting for the bread.", "My gran would say put butter on it. There isn't enough butter."],
                &["One keeps one's cuffs buttoned and one says nothing.", "I was asked to dance. I said I had a headache. I had a {part}."],
                &["I'm fine. I changed my route to work. I'm fine.", "I've stopped taking the late tram."],
                &["Doc says it's all in the wiring now.", "I don't sit with my back to doors. Not since."],
                &["It aches. I am used to things that ache.", "I have put it on the list. It is a long list."],
                &["The scar is the shape of a small bird. I try to think of it as a bird.", "In cold weather it speaks. I do not answer."],
                &["I laugh about it down the pit. Then I go and stand in a side tunnel for a bit.", "I've told it as a joke so often I nearly believe it's one!"],
                &["It pulls when the wind's in the east. Better than any glass.", "I've had it blessed, and salted, and it still wakes me."],
                &["The wound closes. The door does not.", "My mother says the sun will mend it. I sit in the sun."],
                &["They wrote it down. Date, place, how long I shook.", "It is a good mark. Very clear. You could read me from across a yard."],
            ]);
            v.when(is("stubborn"), &["I'm fine. I said I'm fine. Pass me that. No, the other hand."]);
            v.when(is("joker"), &["I can tell when it's going to rain now. So that's something."]);
            v.when(is("hot-tempered") && m.who_known(), &["If I ever get {who} on their own. That's all. If I ever."]);
            v.when(is("devout"), &["I prayed for it to stop. It stopped when they were ready."]);
        }
        Say::Dreamt => {
            v.any(&[
                "I dreamt of that {thing} again.", "I didn't sleep. I heard it. It wasn't there, and I heard it.", "In the dream I say please. It's always the same please.", "I was back there. Only there were more of them.", "I got up and checked the door. Four times.",
                "In the dream it's my own hand that's holding it.", "I don't lie down till I'm falling down, now.", "I woke up on the floor. I don't know how long I'd been on the floor.",
            ]);
            v.when(m.sore_from(How::Shock), &["I woke up and my {part} was jumping by itself.", "I heard it crackle. In my sleep. I HEARD it."]);
            v.when(m.sore_from(How::Fire), &["I woke up beating out the blanket. It was only a blanket."]);
            v.when(m.sore_lead(), &["In the dream I can see it coming. That's all. It just keeps coming."]);
            v.when(m.who_known(), &["{who} was at the end of the bed. Just standing. I threw a shoe at the curtains."]);
            v.when(m.me.partner != 0, &["{mate} had to wake me. I'd been shouting."]);
            v.folk(m, [
                &["I dreamt it was in the barn. Just leaning there, like a rake."], &["I dreamt I was at a ball, and everybody had one."], &["Slept two hours. Same dream. Do you want a coffee? I want a coffee."], &["Bad loop last night. Same clip, over and over."], &["The dream came again. I told it to wait outside."],
                &["I dreamt of snow. Then the snow began to hum."], &["Dreamt the roof came down, and it was SINGING."], &["I dreamt I was a fish, and somebody had the line."], &["My grandmother was in the dream. She told me to wake up. So I did."], &["I dreamt I was counted. I was the wrong number."],
            ]);
        }
        // said in their sleep, before it wakes them
        Say::Asleep => {
            v.any(&["No. No, I said I would...", "Not the {part}... not the {part}...", "Turn it off. Turn it... off...", "No more. No more.", "Mmm. Don't. Don't, don't...", "I'm standing. I'm standing still...", "Who's there? Who's... no..."]);
            v.when(m.who_known(), &["{who}... no. {who}, please..."]);
            v.any(&["I'll be good. I'll be good...", "It's only the wind. It's only... no...", "Mum. Mum, the light...", "They're up. My hands are up...", "Not by the window...", "I can't move. I can't...", "Where's my other... where's...", "Run. Why aren't we running...", "Put it... put it down...", "Let go. Let go of the {part}...", "I heard it. It's in the... it's in the wall...", "One more step. One more... no.", "Shut the door. Shut it. Shut the...", "It's not mine. It isn't mine...", "Behind you. Behind... mm."]);
            v.when(m.shock(), &["It's crackling. Make it stop crackling...", "My teeth. My teeth are... no..."]);
            v.when(m.gun(), &["Get down. Get down, get down...", "That was close. That was... that was close..."]);
            v.when(m.harm() == Some(How::Fire), &["It's burning. Somebody. It's burning..."]);
        }
        Say::Away => {
            v.any(&[
                "Put that away and we'll talk.", "I can't think with that there.", "Not while you've got that on you.", "Could you leave that outside? Please?", "I'll stand over here, if it's all the same.", "I'm listening. I'm just not coming any nearer.", "Is it off? Would you mind just... having it off?",
            ]);
            v.folk(m, [
                &["You'll not bring that to my table.", "Leave it by the gate, there's a dear."], &["One leaves such things with the coats.", "Forgive me if I do not sit."], &["Can you put that in a bag or something?", "I'm fine. I'm fine! Just, that side. Stay on that side."], &["Hands where they are. Voice is fine from there.", "That stays holstered, or I walk."],
                &["Not with that in the room.", "I will speak with you. I will not speak with it."], &["Perhaps it could rest somewhere else while we talk.", "There is a stand by the door. For umbrellas."], &["Shove that behind the barrel and I'll pour!", "Not next to me, eh? Not next to me."], &["Not on my side of the boat.", "Stow it below, and then we'll see."],
                &["Set it down in the shade. Then come into the shade.", "It has a long shadow, that. Stand further off."], &["Please hold it so I can see both ends."],
            ]);
            v.when(m.yours, &["You've got a nerve. Standing there with that.", "Say it from there. I'll hear you from there.", "I know what you do with that. Say what you want and go."]);
        }
        Say::Flinch => {
            v.any(&["Oh no. Not them.", "Don't look round. Don't look round. Keep walking.", "It's them. It's them, it's them.", "I've got to be somewhere. Anywhere.", "Not today. Please, not today."]);
            v.when(m.b != 0, &["Stay there. You stay THERE.", "I've nothing for you. I've nothing. Leave me alone.", "Keep your hands where I can see them. Both of them."]);
            v.when(is("hot-tempered"), &["You. You've got a nerve, showing your face in this street."]);
            v.when(is("steady"), &["That's close enough, {you}."]);
            v.any(&["My legs have already decided. I'm going.", "If I don't look at them they're not there.", "I've left something on the stove. Somewhere else.", "There's another street. There's always another street.", "Breathe. Only breathe. They'll walk past.", "Of all the people. Of all the streets.", "I can feel it in my {part} from here.", "Somebody stand next to me. Anybody.", "They've seen me. Have they seen me?", "I knew it would be a bad day. The cat knew.", "It's got the same walk. It's got the same boots. It's them."]);
            v.folk(m, [
                &["Round the back. Through the beans. Quick."], &["I find I have a previous engagement. As of now."],
                &["I'm getting off here. I'm not on anything. I'm getting off."], &["Eyes down. Just passing."],
                &["Stand straight. They like it when one bends."], &["Let there be a street between us. Two streets."],
                &["Not me. Not twice. Down the shaft I go."], &["Hard about! Hard about!"],
                &["May the sun be in their eyes."], &["I am not here. I am not on the list."],
            ]);
        }

        // on their feet again, and whoever did it is still there
        Say::After => {
            v.any(&[
                "What is wrong with you?!", "Keep that thing away from me!", "Don't. Don't you dare come closer.", "I did nothing to you. Nothing!", "Somebody! Somebody stop them!", "What did I do? What did I DO?",
                "Stay there. Just... stay there.", "You could have killed me!",
            ]);
            v.when(m.shock(), &["I can still feel it. Oh God, I can still feel it.", "My teeth. I can taste my teeth.", "That's for cattle. That is for CATTLE!", "Not again. Not {with} again."]);
            v.folk(m, [
                &["I'll have the whole village on you. The whole village!", "I held your horse for you once. I think I did. Never again."], &["You will hear from my family. You will hear from all of them.", "This was a good coat. This was a very good coat."],
                &["I'm calling somebody. I'm calling everybody.", "There are cameras here. There must be cameras here."], &["That's assault. That's assault and I've got your face.", "You're finished. You hear? I know people who know people."],
                &["So that is what you are.", "I have been hit by better."], &["You have made a mistake. Not a small one.", "I will remember the date."], &["You'd not have dared if my brothers were up from the shaft!", "I've had worse from a pit pony. I have NOT had worse from a pit pony."],
                &["Man overboard, you see if I throw you a line!", "I've been struck by lightning and it was politer."], &["The sun saw that. The sun saw you do it.", "May you be thirsty."], &["I will report. It will be in the report.", "Compliant. I was compliant!"],
            ]);
            v.when(is("hot-tempered"), &["You'll be sorry. I don't know how yet. You'll be SORRY."]);
            v.when(is("gentle"), &["Why? Only tell me why."]);
            v.when(is("brave"), &["Is that all of it? Is that all you've got?"]);
            v.when(m.healer(), &["I put people like you back together. I'd like you to think about that."]);
            v.when(m.holy(), &["I forgive you. Now go away. Please. Quickly."]);
        }
        // one of the watch, to somebody walking about with one in their hand
        Say::PutAway => {
            v.any(&["Put that away. Not in the street.", "The {thing}. Out of my sight, if you please.", "We carry those. You don't, not like that.", "I'll not ask twice about the {thing}.", "On your back, on your belt, in your bag. Not in your hand."]);
            v.folk(m, [
                &["You'll frighten the geese with that. Away with it.", "There's no wolves on the high street. Put it by."], &["Not before the ladies. Not after them either.", "This is a promenade, not a parade."],
                &["Hi there! Weapon in the bag, please. Thank you. Now, please.", "There's a sign. There are four signs."], &["Holster it or lose it.", "You're on my street with that out. Bold."],
                &["Sheathe it. You are among the living.", "We bury people for less. Put it up."], &["It is raining. It will rust. So will you.", "In the street it stays covered."], &["Down with the {thing}! There's children about, and beer!", "Not at the pithead. House rule."],
                &["Stow that. We're ashore.", "Belay that thing before it goes off in somebody's soup."], &["Cover it. It is not noon.", "The market is for buying. Put it up."], &["Item is to be stowed.", "Stow it. Hands visible. Walk on."],
            ]);
            v.when(m.star(), &["Whatever that is. Put it away, and don't let it look at me."]);
            v.when(m.big(), &["Where are you going with THAT? No. Don't tell me. Put it down."]);
        }

        // ------------------------------------------------------------- selling, buying, and what one says to that
        Say::Offer => {
            v.any(&[
                "I've {a} I could part with.", "You look as if you could use {a}.", "Have a hold of it. Go on. It won't bite.", "Feel the weight of that. That's not weight, that's quality.", "It's {price} coins, and I'm robbing myself.", "I'd keep it myself, if I had three hands.", "It's not for everybody.",
                "I only show this one to people who'd look after it.", "{name}. {price} coins, and I'll throw in the string it's wrapped in.",
            ]);
            v.when(m.own_name(), &["{name}, that one's called. There isn't another.", "You won't find another {name}. There isn't one."]);
            v.when(m.peculiar(), &["{does}. You try and find that for {price}.", "This one's a bit special. {does}.", "Know what's clever about it? {does}."]);
            v.folk(m, [
                &["It's seen three harvests and never once complained.", "I'd let you have it for {price}. For you. Because of your mother."], &["One does not ask the price. But it is {price}.", "It has been to better houses than this one."], &["{price}, and it's yours by lunch.", "You could shop around. You won't, though, will you."],
                &["{price}. No names, no paper.", "Clean. As far as anybody can prove."], &["It is honest iron. {price}. I do not haggle.", "It will outlive you. Most things will."], &["It has been waiting for somebody. I thought perhaps you.", "{price}. I am sorry it is not less."],
                &["{price}, and I'll stand you a beer on top!", "Drop it down a shaft. Go on! It'll still work!"], &["Never lost a hand yet. Not one of MINE.", "{price}, and I'll not tell you what boat it came off."], &["The price is {price}. The first price is {price}. We have all afternoon.", "Its maker's hands are dust. Its price is only {price}."],
                &["It has been inspected. It passed. {price}."],
            ]);
            v.when(m.of(Maker::Hob), &["Hob and her girls made that. It'll see us both out."]);
            v.when(m.of(Maker::Verrier), &["A Verrier. The first shot goes where you're looking. So look nicely."]);
            v.when(m.of(Maker::Union), &["Union Arms. You could run a tram over it. Somebody did."]);
            v.when(m.of(Maker::Quietline), &["Nobody'll know you've got it on. Your own mother won't know."]);
            v.when(m.of(Maker::Raijin), &["Hold that down and listen to it wind up. That's a Raijin."]);
            v.when(m.of(Maker::Eisenbart), &["Whatever you hit with an Eisenbart lies down. That's the whole of the sales talk."]);
            v.when(m.of(Maker::Shirakawa), &["It was made by somebody who fasted first. You can tell, can't you?"]);
            v.when(m.of(Maker::Cinderlock), &["Cinderlock works. The hotter she runs, the harder she hits."]);
            v.when(m.of(Maker::Wrackham), &["Wrackham never saw a barrel he didn't want two of."]);
            v.when(m.of(Maker::Sethar), &["Take it out at noon. You'll never want another."]);
            v.when(m.of(Maker::Gutter), &["It goes off. MOST of the time it goes off. {price}.", "I've had no complaints. Nobody's come back to complain."]);
            v.when(m.of(Maker::Tarnish), &["One owner. Well. One living.", "Hardly used. Used hard, but hardly ever."]);
            v.when(m.of(Maker::Visitor), &["I don't know what it is. That's why it's {price}."]);
            v.when(m.of(Maker::Husbandry), &["Don't ask how I came by it. Don't take it out at night."]);
            v.when(m.of(Maker::Elder), &["It's older than the town. I'd be glad to have it out of the house."]);
            v.when(m.of(Maker::Nobody), &["It's a stick. I won't lie to you. It's a very GOOD stick."]);
            v.when(is("honest"), &["It pulls a bit to the left. I'd sooner tell you now."]);
            v.when(is("sly"), &["There's another fellow coming back for it at four. I'm only saying."]);
            v.when(is("greedy"), &["{price}. And that's before I've started feeling greedy."]);
        }
        Say::Want => {
            v.any(&[
                "You wouldn't sell that {thing}, would you?", "I've had my eye on that {thing}. Since you walked up.", "What would you take for it? Don't say nothing.", "I'd give you {price} for that {thing}. Now. Today.", "If that {thing} ever needs a home...", "Name something. Go on. For the {thing}.",
                "I haven't slept since I saw it. Would you part with it?",
            ]);
            v.folk(m, [
                &["I've {price} in a jar and a very good ham.", "You'd not miss it, would you? You've such a lot of things."], &["One hates to be vulgar. {price}?", "I would give it a drawer of its own."], &["Cash. {price}. No? {price} and lunch.", "Okay, what's the number? Everybody's got a number."], &["{price}. Now. Before I think.", "You sell? You sell. Everybody sells."],
                &["I would carry it better. I say that with respect.", "{price}. It is what I had put by for the coffin."], &["If it should ever grow tired of you, I have a dry room.", "I do not ask. I only mention {price}."], &["{price} and my second-best hammer!", "Go on! What's it to you? You've got TWO hands and one of THOSE!"],
                &["I'd give you {price} and a share in a net.", "Sell me her before the weather turns."], &["{price}. I say it once with my mouth and a hundred times with my eyes.", "What belongs to you belongs to you. For how much?"], &["I have never owned one. I have {price}."],
            ]);
            v.when(is("romantic"), &["I know it's foolish. It's just, when it caught the light."]);
            v.when(is("greedy") || is("thrifty"), &["{price}. That's more than it's worth. You know it is."]);
        }
        Say::Kept => {
            v.any(&["Not for all the salt in the sea.", "No. Sorry. It's not that sort of {thing}.", "You'd have to take it out of my hand. I don't mean that as an invitation.", "Everything I've got is for sale, except that.", "Ask me when I'm dead.", "It wouldn't like you.", "I'd only have to buy it back."]);
            v.when(m.own_name(), &["{name}? No. We've been through too much."]);
            v.folk(m, [&["It was my gran's. She'd come up through the floor."], &["My dear, one doesn't sell one's friends."], &["Nope. Next question."], &["Not for sale. Don't look at it like that."], &["It goes into the ground with me. It is in the will."], &["I am sorry. It has got used to my hand."], &["Ha! No! Buy me a drink and ask again! It'll still be no!"], &["Never sell what's kept you afloat."], &["Ask the river to sell its bed."], &["It is the only thing I was let keep."]]);
        }
        Say::Dear => {
            v.any(&["How much? For THAT?", "I wanted the one. Not the shop.", "I could buy a cow for that. The cow would like me.", "You're joking. You're not joking.", "I'll give you half, and we'll both be ashamed of ourselves.", "Does that come with somebody to carry it?"]);
            v.folk(m, [&["I've sold land for less."], &["I see we have stopped pretending to be friends."], &["There's a fellow two streets over."], &["Try again. Slower."], &["For that I could be buried with music."], &["It is a very round number. It could be a little less round."], &["{price}? Did you dig it up yourself?"], &["I'd want the ship as well, at that."], &["Your price has climbed a palm tree. Call it down."], &["That is too many."]]);
            v.any(&["That's not a price. That's a ransom.", "For that I'd want it to do the washing as well.", "My house didn't cost that. It's not a good house, but still.", "Say it again, and look at me while you say it.", "I'll come back when I'm rich. Don't wait up.", "I've got buttons and a good heart. What will that get me?", "And what does the other half of it cost?", "I think you've read that upside down."]);
            v.folk(m, [
                &["That's three winters of wood, that is."], &["How brave of you to say it out loud."],
                &["Is that with the rent included?"], &["You practised that in a mirror. It shows."],
                &["One could be ransomed from the dead for less."], &["I will go for a walk, and the number will also go for a walk."],
                &["I've dug for a year and not seen that in one heap!"], &["Is it made out of whales?"],
                &["Even the sun does not ask so much, and it comes every day."], &["I do not have that many. Nobody was given that many."],
            ]);
        }
        Say::Low => {
            v.any(&["You insult me. Say something else.", "That wouldn't cover the oil.", "I've children. Well. I've a cat.", "At that price I'd sooner shoot myself with it.", "Come back when you've stopped laughing.", "Up a bit. Up a bit more."]);
            v.folk(m, [&["I'll put it back in the straw, then."], &["I shall assume that was a cough."], &["Cute. No."], &["Door's there."], &["I have heard better jokes at funerals."], &["I will pretend the wind took that."], &["Ha! You're all right. No!"], &["I'd throw it back in the sea first."], &["The donkey also laughed."], &["That is not the number on the tag."]]);
            v.any(&["That's an offer for the string it's tied with.", "I've had better offers from the cat.", "Is that before or after you rob me?", "I'd be paying you to take it.", "My mother is alive, and she'd hear about it.", "Try that on somebody who's had a drink.", "No. And I'm hurt. And no.", "You dropped something. The other half of the money.", "I'll wait while you find your real purse.", "At that price I'm keeping it out of spite."]);
            v.folk(m, [
                &["The hens would be ashamed of you."], &["I am too well brought up to have heard that."],
                &["Is that the deposit?"], &["Funny. Try a number."],
                &["The gravedigger charges more, and he only does it once."], &["Let us both look out of the window for a moment, and begin again."],
                &["I've picked bigger out of my boots!"], &["That'd not buy the barnacles."],
                &["You have measured with the wrong hand."], &["That is less. I know less. I have had less."],
            ]);
        }
        Say::Done => {
            v.any(&["Done. Before I change my mind.", "Go on, then. It's yours. Look after it.", "There. Mind how you go with that.", "Shake on it. Careful, that's the end that...", "Sold. I'll miss it. No, I won't.", "You've robbed me. Come again."]);
            v.folk(m, [&["Done. And you'll stay for a cup of something."], &["Then we are both gentlemen, or both fools."], &["Deal. No refunds."], &["Done. We never met."], &["So be it. Clean it on Restdays."], &["Then it goes with you. It will rain on both of you now."], &["DONE! Who's buying?"], &["Spit and shake. Good."], &["It is done, and the sun saw it."], &["It has been moved to your column."]]);
            v.any(&["There you are. Treat it better than I did.", "Done. Don't tell anybody what you paid.", "It's yours. The noise is yours, too.", "Good. Now neither of us has slept on it.", "Take it before they hear about it at home.", "That's that, then. I'll look for it when it rains.", "Done. It likes to be kept dry.", "Right. Count it out. No, slower.", "A pleasure. Nearly.", "It's an odd feeling, that. Like giving away a dog."]);
            v.folk(m, [
                &["Done, and mind the kick. It's got a kick like our Bess."], &["Consider it a gift, for which you have paid."],
                &["Done. You want a bag? I've got a bag."], &["Yours. You never saw me, and I never liked it."],
                &["May it outlast you. It has outlasted others."], &["Done. I shall find something else to dust."],
                &["Sold! And I'll carve your name in it for a pint!"], &["She's yours. Talk to her in fog."],
                &["Done. Eat something, now. One does not sell standing up."], &["It is yours. I have not owned enough things to be good at this."],
            ]);
        }

        // ------------------------------------------------------------- one's own
        Say::Boast => {
            v.any(&[
                "This? This is {name}.", "Go on, hold it. Not like that.", "I paid too much for it, and I'd pay it again.", "I clean it every Restday. I talk to it. Don't tell anyone.", "It's never let me down. It's let other people down. Some of them quite a long way.", "I've turned down good money for that.",
                "There's a trick to the catch. I'll not tell you what it is.",
            ]);
            v.when(m.own_name(), &["{name}, she's called. I didn't name her. She came like that.", "Say hello to {name}."]);
            v.when(m.peculiar(), &["Know what it does? {does}.", "{does}. I'm not making that up."]);
            v.folk(m, [
                &["It was over the mantel when I was born.", "It's done for four foxes and a weathercock."], &["It was made for my great-uncle. He was a smaller man, and braver.", "One had it reblued in Sickle. The colour is called Regret."], &["I got it on instalments. I own the grip.", "It's a lot nicer than my flat."],
                &["Custom. Don't touch the custom part.", "Won it. Don't ask what the game was."], &["It has buried two owners. I am the third. We get on.", "It is heavy. That is how one knows it is there."], &["It was given to me by somebody I was not kind to.", "I have never drawn it in anger. I have drawn it in rain, to see."],
                &["Did the grip myself! Sat in the dark and carved it with a spoon!", "Look at that! LOOK at it! Isn't it ugly? Isn't it LOVELY?"], &["I had it off a dead man who wasn't quite dead. Long story.", "It's been over the side twice and swum back."],
                &["My father carried it, and his father, and before them a man we do not discuss.", "It was blessed. Then it was used. Then it was blessed again."], &["They let me keep it. I do not know why. I do not ask."],
            ]);
            v.when(is("vain"), &["I know. I KNOW. It brings out my eyes."]);
            v.when(is("honest"), &["It's not as good as it looks. Nothing is. But look at it."]);
            v.when(m.shock(), &["Listen. Hear that? That's it saying hello."]);
        }
        Say::Huff => {
            v.any(&["It was my father's.", "It works. What does yours do?", "I didn't ask you to look at it.", "It's got you talking, hasn't it?", "At least I've got one.", "Say that again when it's dark.", "It's not for looking at. It's for the other thing."]);
            v.folk(m, [&["It keeps the wolf off. The wolf's never remarked on it."], &["How kind of you to notice. How sad for you that you did."], &["Yeah, well. Rent was due."], &["Ugly's fine. Ugly gets left alone."], &["It is not meant to be liked."], &["It has been a hard winter. For everything."], &["Ugly? You've seen my brother!"], &["She floats, doesn't she?"], &["The camel is ugly also. Try crossing without one."], &["It was what there was."]]);
            v.when(is("hot-tempered"), &["Would you like a closer look? Would you?"]);
            v.when(is("shy") || is("anxious"), &["I know. I know, I'm sorry, I know."]);
            v.any(&["It's paid for. Is yours?", "I've grown fond of it. You could learn from that.", "Nobody's laughed at it twice.", "It doesn't like you either.", "Handsome is as handsome does. And it does.", "I'll pass that on. It'll be hurt.", "There's a lot of it about. Opinions."]);
            v.folk(m, [
                &["It's kept the rain off three of us. Sideways, but it did."], &["I was told it was a statement. I see it has been heard."],
                &["It was on offer. So were you, I heard."], &["You look at it like that when it's dark, see how you feel."],
                &["It was made for somebody in mourning. So was I."], &["I did not choose it for its looks. Nor my friends."],
                &["She's got character! Like my aunt! Who bit people!"], &["You've not seen it in the right weather. There isn't one."],
                &["A thorn is not there to be admired."], &["It is mine. That is the whole of it."],
            ]);
        }
        // what it is, told to somebody who asked. (What it does comes after: `lesson`)
        Say::Explain => {
            v.any(&["That? That's {kind}.", "It's {kind}.", "{kind}, that is.", "This? It's {kind}. Don't touch the front."]);
            v.only(m.know < 0.45, &["I think it's {kind}. Don't hold me to it.", "They told me it was {kind}.", "It's {kind}. Or that's what it says on the lid."]);
            v.when(is("clever") || m.reads(), &["Properly speaking, {kind}."]);
            v.when(is("joker"), &["That's my grandmother. No, it's {kind}."]);
        }
        Say::Dunno => {
            v.any(&["No idea. It was in a ditch.", "I was hoping you'd tell me.", "I don't know. It's warm, and people leave me alone.", "Nobody's been able to say. One of them ran.", "Do you know, I've never liked to ask.", "It came to me with a note. The note said sorry."]);
            v.when(m.hums(), &["It hums. That's all I've got."]);
            v.folk(m, [&["It keeps the butter soft. Beyond that, I couldn't say."], &["A conversation piece. This is the conversation."], &["It came with the coat."], &["Need-to-know. I don't."], &["It has not told me."], &["I have asked it. It is thinking."], &["Paperweight! Best paperweight I've had!"], &["It came up in the net. I threw it back. It came up again."], &["A question, in the shape of a thing."], &["It had no label."]]);
            v.any(&["It's never done anything. That's what worries me.", "I pressed something once. I don't press things now.", "It came with the house. So did the stain.", "Ask me something easier.", "I was told not to hold it by that end. I don't know which end that is.", "It's a... it's one of those. You know. I don't know.", "The dog won't stay in a room with it.", "I've had it three weeks. It's had me three weeks."]);
            v.folk(m, [
                &["It's good for cracking nuts. After that, you're on your own."], &["The man said it was all the rage. He didn't say whose."],
                &["There was a leaflet. The leaflet was mostly warnings."], &["It opens doors. Mostly because people run."],
                &["It is older than the question."], &["It is something that somebody once needed very much."],
                &["Found it behind a wall! Should've left the wall!"], &["It points north. I've decided it points north."],
                &["My grandfather would not say. He would only cover it with a cloth."], &["I was told to carry it. Nobody told me what."],
            ]);
        }
        Say::Oh => {
            v.any(&["So that's what it is.", "And people carry that about?", "I thought it was a lamp.", "I'll stand further off, then.", "Well, I never. And you just hold it?", "I'm sorry I asked.", "Does it hurt? It looks as if it hurts.", "Huh. And I nearly touched it."]);
            v.folk(m, [&["I'll tell them at home. They'll not believe me."], &["How perfectly horrid. May I see it again?"], &["Good to know. Really good to know."], &["Noted. Backing away."], &["There is always another way to do it. People are so inventive."], &["Then I am glad it is asleep."], &["You wouldn't want to drop that down a shaft!"], &["Sea take it. Whatever next."], &["The old ones would have made it a god, and been careful of it."], &["So that is what it was for."]]);
            v.when(is("curious"), &["What happens if you do it twice?"]);
            v.when(is("squeamish"), &["Stop. Stop there. I've got the idea."]);
            v.any(&["You're having me on.", "And there's a hole in the end of it, so that's... oh. Oh, I see.", "That explains the last tenant.", "Right. Right. And you sleep in the same room?", "Somebody thought of that. Somebody sat down and thought of that.", "Good. Fine. Point it over there, then.", "I shan't sleep now. Thank you.", "I was going to lean on it."]);
            v.folk(m, [
                &["And I took it for a churn."], &["How very thorough of them."],
                &["Okay. Okay! Wow. Okay."], &["So it's one of THOSE."],
                &["One admires the patience that went into it."], &["It looked so quiet, standing there."],
                &["And I had my dinner next to it!"], &["I'd have used it for an anchor."],
                &["The fathers of our fathers had a stick. It was enough."], &["There was a room for those. We did not go into the room."],
            ]);
        }

        // ------------------------------------------------------------- what they would give a good deal for
        Say::Covet => {
            v.any(&["There's {a} I can't stop thinking about.", "When I've put a bit by, I'm getting {a}.", "I walked past it three times. I'm not proud of it.", "I don't NEED {a}. That's not what need's for.", "I've worked it out. If I don't eat on Ashdays, I could have {a} by Smoke."]);
            v.when(m.have_known(), &["{have} has {a}. I'm not jealous. I'm a bit jealous.", "Have you seen what {have} carries about? I'd give my teeth for that.", "Do you think {have} would sell? If I asked nicely?"]);
            v.folk(m, [
                &["It'd look so right over the mantel."], &["One doesn't covet. One merely looks, daily."], &["I've been looking at it on the way to work. I've started leaving early."], &["Haven't got the coins. Haven't got the coins YET."], &["I have measured the wall. There is a place for it."],
                &["I dreamt I had it, and it was only a branch. I was happy with the branch."], &["I showed it to the shift! The shift said NO! We're still talking about it!"], &["If the catch is good. If it's a very good catch."], &["Wanting is a well with no bottom. I have looked. It is {a}."], &["I should like to have something that is mine. That one."],
            ]);
            v.when(is("anxious"), &["I'd sleep, if I had {a}. I'd just sleep."]);
        }
        Say::Tease => {
            v.any(&["What would YOU do with {a}?", "You'd shoot your own foot. I'd pay to see it.", "Then ask. They can only say no.", "Save up, then. Start with the pudding.", "You said that about the ladder.", "I'd hide it from you, if I had one."]);
            v.folk(m, [&["You can't even keep a hen in."], &["And where would you wear it?"], &["You can't afford the tram and you want {a}?"], &["Everybody wants one. Then everybody's got one. Then look."], &["Want less. It is cheaper."], &["The moon is also nice to look at."], &["You? HA! You'd be under it!"], &["You get seasick on the quay."], &["The jackal also wanted the lion's coat."], &["They would only take it off you again."]]);
            v.any(&["You'd give it a name and cry when it rusted.", "You're scared of the kettle.", "And who's going to carry it up the stairs for you?", "Have you told your knees?", "That's not a wish. That's a cry for help.", "Buy a hat. People look at a hat as well.", "You'd have it a week, and then it would have you."]);
        }

        // ------------------------------------------------------------- those who know about such things
        Say::Advise => {
            v.any(&[
                "Nobody ever died of having it too clean.", "If you've had to draw it, you've already done three things wrong.", "Don't wave it at what you don't want to bury.", "Two hands. I don't care what they do in the plays.", "Practise in the rain. You'll need it in the rain.",
                "Never lend it. You'll get it back with a story on it.",
            ]);
            v.when(m.flies(), &["Carry more {feed} than you think. Then carry some more.", "Count your shots. The other one's counting them too."]);
            v.when(m.smith(), &["Oil it. OIL it. I'm begging you.", "Bring it in before the noise, not after.", "A {thing}'s only as good as its smallest spring. Same as people."]);
            v.when(m.law() || m.me.role == Soldier, &["Most of it's standing still and looking as if you mean it.", "The ones who shout aren't the ones to watch."]);
            v.when(m.me.role == Hunter, &["Breathe out. Then do it. Then say sorry to it."]);
        }
        Say::Unrest => {
            v.any(&["Everybody's got something under their coat now.", "I've put the bed against the door.", "I used to know what a bang was. It used to be a barrel.", "Did you hear it, last night? Nobody else did either.", "I've stopped sitting by the window.", "They found two of the shells by the well. Nobody's saying whose."]);
            v.folk(m, [
                &["We never used to lock up. We'd no locks."], &["One hears it from the balcony, and one goes on with the soup."], &["I timed it. Forty minutes for the watch. Forty."], &["Lights off, head down. It's not news."], &["The carpenter has bought a second carpenter."], &["The crows have stopped leaving when it happens."],
                &["Used to be fists! You knew where you WERE with fists!"], &["There's weather coming. The two-legged sort."], &["When the lions quarrel, the grass does not sleep."], &["There were more of us at the last count."],
            ]);
            v.when(m.law(), &["We're doing what we can. That's what we say. We're doing what we can."]);
            v.when(is("anxious"), &["I count the children twice. I haven't GOT any children."]);
            v.any(&["It's gone quiet. I don't like the quiet either.", "The baker opens late now. He says it's the flour.", "You can tell who's frightened. They've started saying good evening.", "I bought a second bolt. For the first bolt.", "My sister writes that it's the same where she is.", "People cross the road now. I cross it, too. We meet in the middle.", "There's a hole in the signpost. It's quite a neat one."]);
            v.folk(m, [
                &["The dogs are in at night now. All of them. In the bed."], &["One has begun to seat people away from the windows."],
                &["My delivery came with a hole in it."], &["Pick a doorway before you need one."],
                &["The bell-ringer has asked for a raise."], &["Nobody has swept the glass. As if it might be needed again."],
                &["I sleep in my helmet! Do you? I do!"], &["The gulls have gone inland. When did gulls ever go inland?"],
                &["The well is guarded. When I was small it was only full."], &["They are counting again. I know what comes after counting."],
            ]);
        }

        // ------------------------------------------------------------- to somebody it was done to
        Say::Console => {
            v.any(&["Give me your hand. The good one.", "You don't have to tell it. You can just sit there and I'll sit here.", "It's over. I know it isn't. But it's over.", "They're not here. I am. That's all there is in this room.", "You did nothing wrong. Say it back to me.", "Tell me again, if it helps. I've got all night.", "Come round to ours. We'll leave the lamp on."]);
            v.folk(m, [
                &["Sit down. I'm putting the kettle on, and I'm not asking.", "You'll come to us till you're right. That's settled."], &["Lean on me. Nobody will see. And if they do, let them.", "You were very brave. It ought not to have been asked of you."], &["I'll walk you to the tram. Every night. It's on my way. It isn't, but it is.", "You want company, or you want quiet? I can do both."],
                &["I'll be outside your door. You won't hear me. That's the point.", "Give me the name. No? All right. All right."], &["You are still here. It is not. Remember that.", "I had such a year once. It passed. Everything passes. That is the good news as well."], &["The ice looks the same all winter, and underneath it is going.", "I will sit here. We need not speak."],
                &["Come here, you daft lump. Come HERE.", "Next round's mine. So's the one after. So's the shoulder."], &["Any port, love. This one's got a stove in it.", "You came up again. That's the only bit that counts."], &["Pain is a guest. It eats too much, and then one morning it has gone.", "My house has a thick wall and a small door. Come in."], &["I had it too. I am still here. One and one is two."],
            ]);
        }
        Say::Same => {
            v.any(&["Mine was the {part}. You never get used to it.", "I know. I had it {ago}. I know.", "Does yours jump, too? At night?", "Nobody tells you about the noise, do they. After.", "It was {with}, with me. I still can't say it without looking behind me."]);
            v.any(&["I still sleep on the other side because of it.", "You'll find you count things. Doors, mostly.", "They say it goes. It goes out, and it comes home for supper.", "I've a mark to show for it. I don't show it.", "Sit down. I'll not ask. I know.", "The weather gets into it. It'll get into yours.", "I laughed, at the time. I don't know why I tell people that.", "Does it come back when a door slams? Mine does.", "It gets smaller. It does. It never gets small.", "I was two years before I could stand with my back to a room."]);
            v.folk(m, [
                &["I told it to the cow. It helped, a bit."], &["One was told not to mention it. One mentions it to you."],
                &["There's a group. We meet above the noodle place."], &["Nobody says it out loud here. So. Same."],
                &["We carry it. It is what shoulders are for."], &["I put it in a drawer. I know which drawer."],
                &["I went down and shouted it into the deep bit. Do that. It's good!"], &["It's like the swell. You get your legs. Then there's a big one."],
                &["The sun was there, and did nothing. I have not forgiven it."], &["There were forty of us who could say that."],
            ]);
        }

        // ------------------------------------------------------------- answers to a straight question
        Say::Never => {
            v.any(&["I've never had one in my hand, and I'd like to keep it that way.", "I leave that to them that's paid for it.", "I've got a broom. It's never had to be loaded.", "Nothing. I've got a loud voice and I know where the watch house is."]);
            v.folk(m, [&["There's a poker by the fire. That's as far as I go."], &["Sharp words, mostly."], &["I've got a handset and a good pair of shoes."], &["If I told you I had nothing, would you believe me? Good. Don't."], &["My reputation."], &["Only an umbrella. It is a good umbrella."], &["Two fists and a brother!"], &["A knife for the nets, and I'm sentimental about it."], &["The law of the guest. It has worked so far."], &["We are not given any."]]);
            v.any(&["I wouldn't know which end to apologise to.", "I've been meaning to learn. I've been meaning to learn the flute, as well.", "I shout, and then I run. I've got good at both.", "I minded one once, for a friend. I gave it back before the end of the sentence.", "I'd only hurt somebody. That's what they're for, I know. That's why.", "I can throw a plate.", "Not so much as a catapult.", "The dog does all that.", "I'm the one who holds the coats."]);
            v.folk(m, [
                &["A bucket. You'd be surprised what a bucket will do."], &["I have people for that. They have people for that."],
                &["I've got a whistle on my keys. It's a very loud whistle."], &["Me? I just know people."],
                &["I have outlived everybody who asked me that. By being elsewhere."], &["I close the door quietly. It is a kind of weapon."],
                &["My head! Feel that! Solid!"], &["I can swear in four harbours. It clears a deck."],
                &["A long shadow and a clean conscience."], &["I had one thing that was mine, and it was a spoon."],
            ]);
        }
    }
    p
}

/// What each kind of weapon does, to somebody who has never seen one.
pub fn lesson(c: Class) -> Lines {
    match c {
        Class::Pistol => &["You point it and pull that, and somebody over there falls down.", "It throws a bit of lead. Very fast, and only the one way."],
        Class::Revolver => &["The drum goes round. When it only clicks, run.", "It's a pistol for people who like to count."],
        Class::Smg => &["It does what a pistol does, all at once and mostly in the wrong direction."],
        Class::Carbine => &["It's what the army has instead of manners."],
        Class::Rifle => &["It's for things a field away. It doesn't mind what things."],
        Class::Long => &["You'd be dead before you heard it. That's what it's for."],
        Class::Shotgun => &["You don't aim it. You introduce it."],
        Class::Scatter => &["Nails, stones, buttons. Whatever you put in comes out again, angrier."],
        Class::Rotary => &["It's a lot of guns that have agreed about something."],
        Class::Thumper => &["It lobs a thing over a wall, and then there's no wall."],
        Class::Ray => &["There's no lead in it. It's light, or something that's cross about being light. It burns.", "It spits a bright ball at you, and where the ball went there's a hole."],
        Class::Rail => &["It throws a nail so hard that the nail isn't there any more. Nor's what it hit."],
        Class::Arc => &["Lightning, in a box. Don't stand near it in the wet."],
        Class::Flamer => &["It spits fire. That's all it does. It does it very well."],
        Class::Emitter => &["It's a sort of lamp. You don't want to be what it's shining on.", "It hums at you, and then you're on the floor and your teeth hurt."],
        Class::Bow => &["Stick, string, arrow. My great-grandmother could work it."],
        Class::Crossbow => &["It's a bow for people who'd like a hand free to worry with."],
        Class::Knife | Class::Cleaver | Class::Scalpel => &["It cuts. I'd have thought that was plain.", "It's for the kitchen. Mostly for the kitchen."],
        Class::Sword => &["It's a long knife. Same idea, more walking."],
        Class::Curved => &["It's sharp on the one side. That's all the sides you need."],
        Class::Great => &["You swing it, and then you wait for it to come back."],
        Class::Hatchet => &["Small axe. Good for kindling. Good for arguments."],
        Class::Mace => &["It's a weight on a stick. People have never needed much more."],
        Class::Cudgel | Class::Board => &["It's a piece of wood. You hit people with it, or you don't."],
        Class::Sledge => &["It's for posts. It'll do for most things that stand up straight."],
        Class::Spear => &["The sharp end goes in the other fellow."],
        Class::Bill => &["It's for hedges. Mostly for hedges."],
        Class::Whip => &["It's for mules. It makes a noise they remember."],
        Class::Baton => &["There's current in the end of it. One touch and your legs go home without you."],
        Class::Prod => &["It's for stock. The ones who made it call us that."],
        Class::Stick => &["For cattle, it says on it. One touch on the arm and that arm's no use till supper."],
    }
}

/// What people in the trade say of each maker.
pub fn of_maker(m: Maker) -> Lines {
    match m {
        Maker::Hob => &["Buy a Hob. It'll forgive you for not cleaning it.", "If a Hob breaks, take it back. She'll tell you what YOU did."],
        Maker::Verrier => &["A Verrier's got one good shot in it. Make it the first.", "With a Verrier you're paying for the velvet. It's very good velvet."],
        Maker::Union => &["Union Arms. Ugly as a tram, and it always comes.", "Drop a Union down a well and it'll shoot you when you go to fetch it."],
        Maker::Quietline => &["A Quietline's for people who'd rather not be asked.", "Quietline's all pocket and no punch. But nobody sees the pocket."],
        Maker::Raijin => &["Never fire a Raijin in the rain. Never stand by somebody who does.", "With a Raijin you hold it down and let it sing. THEN you let go."],
        Maker::Eisenbart => &["An Eisenbart knocks them flat. It'll knock you flat as well, the first week.", "Eisenbart builds for people with shoulders."],
        Maker::Shirakawa => &["Clean a Shirakawa before you put it up. Always. Even if you're dying.", "What a Shirakawa opens doesn't close by itself. Mind your thumbs."],
        Maker::Cinderlock => &["Let a Cinderlock cool. I mean it. Count to ten.", "A Cinderlock hits harder the hotter it gets. So do miners."],
        Maker::Wrackham => &["A Wrackham's got more barrels than sense. Stand close.", "Keep your powder dry, and your Wrackham drier."],
        Maker::Sethar => &["Sethar's work wants the sun. By night it's a very pretty stick.", "Never look down a Sethar at noon."],
        Maker::Gutter => &["Gutterwork? Hold it well away from your face.", "If it's gutterwork, let somebody else fire the first one."],
        Maker::Tarnish => &["Look under the grip on a Tarnish. That's where they forget to wipe.", "A Tarnish is quick, and cheap, and somebody else's."],
        Maker::Visitor => &["Don't open it. The ones who open them don't write home.", "Whatever fell with the star fills itself up. Nobody's asked from where."],
        Maker::Husbandry => &["If it's one of theirs, bury it. They count them.", "Theirs don't kill. Think about why they don't."],
        Maker::Elder => &["Leave the black ones where they are. Somebody put them down there on purpose.", "The old black things get heavier when you're scared. So don't be scared. Ha."],
        Maker::Works => &["It's one of theirs. You can tell by the number. Hold it as you'd hold somebody.", "Out of the great works. It isn't loaded wrong. It just doesn't want to."],
        Maker::Nobody => &["A table leg never jams.", "Never laugh at somebody with a plank. They've nothing else to lose."],
    }
}
/// And of what goes into them.
pub fn of_load(l: Load) -> Lines {
    match l {
        Load::Plain => &["Plain lead'll do. It always has."],
        Load::Spark => &["It'll jump. Wet floor, iron railings, your own belt buckle. It'll jump."],
        Load::Ember => &["Mind the thatch with that. It's not out when you think it's out."],
        Load::Rime => &["The cold ones make them slow. Slow's as good as dead, and quieter."],
        Load::Vitriol => &["Don't get it on your boots. Don't get it on anything you like."],
        Load::Star => &["If it starts to glow by itself, throw it. Far."],
        Load::Hum => &["Stuff some wool in your ears first."],
        Load::Shove => &["Stand with your back to something. No, not a window."],
        Load::Sting => &["Give it a minute. They'll think you missed."],
        Load::Burst => &["Not indoors. I can't say it plainer than that. Not INDOORS."],
        Load::Marrow => &["I don't know what's in it, and I've stopped asking."],
    }
}

/// Nobody under eighteen has anything to say about weapons but this: what is it, help, and I'm off.
pub fn small(k: Say) -> Lines {
    match k {
        Say::Covered | Say::Again | Say::Warn | Say::Away | Say::Flinch | Say::After | Say::PutAway => &["Help! Somebody, help!", "I'm going! I'm going home!", "Don't! Mum! MUM!", "I didn't do anything! I'm telling!", "Leave me alone! HELP!", "I'm running. I'm running now!"],
        Say::Numb | Say::Burning | Say::Struck | Say::Asleep => &["Ow! It hurts! Help me!", "Mum! It hurts! MUM!", "Help! HELP!", "I want to go home!", "Somebody help me!"],
        Say::What | Say::Nice | Say::Ugly | Say::Puzzle | Say::Elsewhere | Say::Explain | Say::Oh => &["What's that?", "What IS that?", "Is that a real one?", "What's it for?", "Why have you got that?", "Is it dangerous? I'm not going near it.", "Mum says I'm not to stand near those."],
        _ => &["I don't want to talk about that.", "Can we go home?", "I'm not supposed to stay here."],
    }
}
