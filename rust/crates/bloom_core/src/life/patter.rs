//! What people talk about when there is nothing in particular to say: their trade, the
//! ways of their people, and what is really going on in the town around them.

use super::item;
use super::person::{Id, Role, PLAYER};
use super::society::Society;
use crate::civ::style::*;
use crate::civ::telling::{Fame, Knot};
use crate::rng::Rng;

type Lines = &'static [&'static str];

/// Shop talk.
pub fn trade(r: Role) -> Lines {
    use Role::*;
    match r {
        Smith => &["Iron tells you when it's ready. You only have to stop talking.", "I burnt an eyebrow off. Again. Which one? Look closer.", "Everyone wants a sword. Nobody wants the hinge that keeps them safe at night."],
        Baker => &["Up at three, asleep by nine. I've not seen a sunset since I was twelve.", "The oven's sulking. It does that before rain.", "You can tell a town's mood by how much crust it leaves."],
        Cook => &["If they send it back I'll go out there myself.", "It isn't the salt. It's when you put the salt in.", "I dreamt I was a soup last night. Nobody finished me."],
        Butcher => &["People ask where it comes from, then change their minds about asking.", "A sharp knife is a kind one.", "I name them. You're not supposed to. I do."],
        Keeper => &["Three people today picked up the same lamp and put it down again.", "I count the till twice. Not for thieves. For company.", "They always ask if I have it in blue."],
        Barkeep => &["I've heard four confessions tonight and it's early.", "They tip better when it's raining.", "You learn a lot about people from what they do with an empty glass."],
        Barista => &["Somebody asked me for it 'the usual way'. I had never seen them before.", "I draw a leaf on every cup. Nobody's noticed it's the same leaf.", "The machine hisses at me. I've started hissing back."],
        Weaver => &["My hands go on doing it in my sleep. My pillow's in knots.", "One wrong thread and you don't find it till the end. Like most things.", "I can tell you who mended that coat. Badly."],
        Tailor => &["Everybody has one shoulder lower than the other. I never say which.", "You can hide anything under a good lapel.", "People stand up straighter when you measure them. Then they go home."],
        Tanner => &["You stop noticing the smell. Other people don't.", "Good leather remembers the shape of whoever wore it.", "I've got brown to the elbow and it isn't coming off."],
        Potter => &["Half of it cracks. You make your peace with half.", "There's a thumbprint in every one, if you know where to look.", "The wheel's faster than me today."],
        Carpenter => &["Measure twice and it's still short.", "Wood moves. Nobody believes you till the door sticks.", "I built the bed I was born in. Rebuilt it, I mean."],
        Miller => &["You learn to sleep through the wheel. Then you can't sleep without it.", "I've been white since I was fourteen. It's flour. Mostly.", "The stone's wearing. I can taste it."],
        Brewer => &["You can't hurry it. I've tried. It exploded.", "This year's is the best yet. I say it every year and I'm right every year.", "It talks to you, the barrel. Glug, mostly."],
        Dairy => &["The cheese knows. Don't ask me what.", "Cold hands are a gift in this trade.", "I turn them over every night. Two hundred of them. I say good night to about twelve."],
        Chandler => &["Nobody thinks about candles until they need one.", "I sell more in the weeks after a raid. I don't like that I know that.", "Wax gets into everything. I found some in my tea."],
        Glazier => &["Blow too hard and it's a lamp. Blow too soft and it's a bead.", "I can see a flaw from across the street. It ruins windows for you.", "It's only sand that's been told a very hot secret."],
        Printer => &["There's an E missing. If you find it, don't tread on it.", "I read everything backwards now. You'd be surprised what it says.", "Ink under the nails means it was a good day."],
        Jeweller => &["They bring me rings to sell and stand there watching me weigh them.", "A stone's worth what somebody cried over it.", "I had a diamond on the floor for an hour yesterday. An hour."],
        Barber => &["They tell me everything. I've a pair of scissors at their ear, that's why.", "Everyone wants to look like somebody else. I just take a bit off.", "I swept up enough today to knit another customer."],
        Apothecary => &["Half of what I sell is the label.", "If it tastes nice it isn't working.", "I ran out of the thing for sleeping. Now they all come and tell me why they can't."],
        Medic => &["You'd be amazed what people will walk on.", "I wash my hands till they bleed, and then I have to do something about that.", "The trick is to look as if you've seen it before."],
        Nurse => &["They hold on to your sleeve. You learn to work with one arm.", "Nobody ever thanks you while it's happening.", "I sing to the bad ones. It's for me, really."],
        Scientist => &["It worked. I don't know why it worked. That's the bad kind.", "I took one of their screws apart. There was another screw inside.", "Everything here grows a little too well. Has nobody else measured it?"],
        Teacher => &["They asked me why the sky stops. I said it doesn't. They said it does.", "Nineteen of them, and one of me, and a frog.", "I learn more than they do. Don't tell them."],
        Scholar => &["There's a page missing from every copy. The same page.", "I've been at one sentence all week. It's winning.", "All the old maps agree with each other. That's what bothers me."],
        Librarian => &["Somebody's been reading in here at night. They put things back in the right place.", "People whisper to me in the street now. Out of habit.", "There's a book nobody has taken out in ninety years. It's always warm."],
        Scribe => &["I write everyone's letters. I know who loves who and I say nothing.", "My wrist can tell you what the weather will be.", "You start to hear people in handwriting."],
        Clerk => &["Somebody has to put the number in the box.", "I stamped four hundred things today. I couldn't tell you what.", "There's a form for that. There's a form for asking for the form."],
        Banker => &["Money's only a promise with a hat on.", "They all think I keep it here.", "People lower their voices when they borrow and raise them when they pay it back."],
        Mayor => &["Everyone in this town has a better idea than me and none of them wants the job.", "I shook ninety hands today. One of them was sticky.", "If the drains work nobody knows your name. That's how you know you did it right."],
        Ruler => &["They bow and then they look at my shoes.", "You'd think somebody would tell me the truth by accident.", "It's a very large chair."],
        Guard => &["Quiet night. I don't trust it.", "You stand long enough in one place and you start to hear the wall.", "I've arrested the same goose three times."],
        Captain => &["I tell them it's nothing. That's most of the work.", "I've got eleven people for a wall that wants thirty.", "Somebody left the west gate open. Nobody left the west gate open."],
        Soldier => &["You sleep when you can and you eat when you can't sleep.", "My boots are older than the recruits.", "They gave me a medal. I'd have rather had the leg back the way it was."],
        Judge => &["Both of them were lying. I fined the one who was better at it.", "People stand up when I come in. My own family. At breakfast.", "The law's a fence. It's only as good as the last person who mended it."],
        Priest => &["I bury more than I marry these days.", "They come in to get out of the rain and stay for the quiet. I'll take it.", "I lost my place in the prayer and nobody noticed, and I've been wondering about that."],
        Monk => &["We're not supposed to talk. I've been saving this up.", "The bees keep better hours than we do.", "Silence is very loud, once you've got the hang of it."],
        Minstrel => &["They only ever want the one song.", "I broke a string on the high note. They thought it was part of it.", "There's a tune the machines hum. I found myself playing it. I stopped."],
        Actor => &["I died beautifully last night. Somebody coughed.", "I've been a king four times and I still can't pay the rent.", "If I'm crying, ask me which kind."],
        Dancer => &["My feet are the ugliest thing you'll ever see and I'm proud of both of them.", "It's all counting, really. Don't let it show.", "You don't get tired till the music stops."],
        Waiter => &["Table six has been about to order since noon.", "I can carry seven plates. I can't carry on like this.", "Smile, walk, smile, walk. My face hurts."],
        Porter => &["Everyone's got too much and none of it's light.", "Lift with your knees. My knees say lift with something else.", "I know what's in every box by how it shifts."],
        Servant => &["You hear a great deal when they think you're furniture.", "I polished one spoon for a whole hour today. It was a good hour.", "They have a room just for hats."],
        Farmer => &["The soil's never tired here. My grandfather said that ought to frighten us.", "Too wet, too dry, too wet. I've stopped looking up.", "That field gives twice what it should. I don't ask it why."],
        Herder => &["One of them looked at me today as if it had something to say.", "Sheep aren't stupid. They're just waiting.", "They won't go near the old fence. I don't make them."],
        Beekeeper => &["They know when you're lying. They do.", "I told them about the wedding. You have to tell them things.", "Forty stings this year. We've an understanding."],
        Gardener => &["I crossed the red with the white and got something that opens at night.", "Everything wants to grow. It's the stopping it.", "I found a root with a thread in it. A screw thread."],
        Miner => &["There's a seam down there that's warm. We go round it.", "You stop minding the dark. It's the coming up that hurts.", "We broke through into a room last month. Nobody dug that room."],
        Mason => &["Every wall leans. You just decide which way.", "I put a coin under the corner stone. Always do.", "Old stone's better. Somebody already made its mistakes."],
        Woodcutter => &["I say sorry to the big ones.", "You hear it go before you see it go.", "Counted the rings on one yesterday. It stopped at six hundred and twelve."],
        Fisher => &["They weren't biting. They were just looking at me.", "Pulled up a chain this morning. Long one. I let it go again.", "The sea gives you what it's finished with."],
        Sailor => &["I walk crooked on land. It's you lot who are moving.", "There's an edge to the chart and we don't go there.", "Red sky, fine. Green sky, we go home."],
        Shipwright => &["She'll float. I'm nearly sure she'll float.", "You bend it wet and you pray it dry.", "I found a rivet in the hull that none of us put there."],
        Labourer => &["Dig it up, fill it in. Tuesday.", "My back's fifty. The rest of me's catching up.", "I moved a hill once. A small one. Still."],
        Engineer => &["It's always the gasket.", "If it's stopped making the noise, that's when you worry.", "I drew it right. It was built left."],
        Mechanic => &["Percussive maintenance. That's kicking it.", "There were three bolts over at the end. There are always three bolts over.", "Somebody's been oiling it. It wasn't me."],
        Courier => &["Read the address, not the letter. That's the whole job.", "I know every dog in this town by its teeth.", "Fastest way across is over the roofs. You didn't hear it from me."],
        Trader => &["Buy it where they're sick of it and sell it where they've never seen one.", "I've been cheated in six towns and I'd go back to five.", "The road's safe as long as you don't ask who made it."],
        Hunter => &["It stopped and waited for me. Deer don't do that.", "Downwind, slow, and no singing.", "I followed a trail for a mile and it was mine."],
        Explorer => &["I went as far as I could and there was a wall. No, not that sort of wall.", "Sleep in a tree once and you'll never trust a bed.", "I draw the map as I go. The land keeps changing its mind."],
        Builder => &["Give me a week and a straight line.", "They wanted a tower. They always want a tower.", "I walk past my own houses and check they're still there."],
        Caretaker => &["Small shoes. So many small shoes.", "They all want a story, and they all want a different one.", "Somebody has to be last up and first down."],
        Gravedigger => &["Nobody ever says hello first.", "I went to dig a new one and it had been dug already.", "It's steady work. I wish it weren't."],
        Painter => &["I can't get the red right. It keeps coming out honest.", "They want it to look like them, only not.", "I painted the hill from memory. There were lights on it. I don't remember lights."],
        Gladiator => &["They cheer louder when you nearly don't.", "I can't hear out of this side. Say it again.", "The trick's to make it look like an accident that you're alive."],
        Trainer => &["Never raise your voice. They can smell it.", "She bit me. It was a fair bite.", "They're better company than most, and they know when to go."],
        Dealer => &["The house doesn't cheat. It doesn't have to.", "People smile when they lose. It's the winning that makes them strange.", "I shuffle in my sleep. Ask anyone."],
        Reporter => &["I had it all written, and then it turned out to be true.", "Nobody reads past the picture.", "I asked how many were taken. They gave me a number. A neat one."],
        Firefighter => &["We run in. Don't ask me why. We just do.", "I can't enjoy a candle any more.", "It's never the big fires. It's the smell after."],
        Wanderer => &["I'm not lost. I just haven't stopped yet.", "Every town thinks it's the middle.", "I was somewhere like this once. It might have been here."],
        Raider => &["What are you looking at?", "Everyone's a robber if you wait for winter.", "I had a farm, once."],
        Beggar => &["You learn people by their shoes.", "This is a good corner. Two bakeries and a church.", "They look at the wall behind me. There's nothing on it."],
        _ => &["I'm between things.", "If you hear of work, you'll tell me?", "You find out how long an afternoon is."],
    }
}

/// How each people puts things.
pub fn folkways(c: u8) -> Lines {
    match c {
        HEARTH => &["There's a pie cooling on my sill and I don't trust any of you.", "We'll have the tables out in the lane if it holds.", "My gran buried a spoon under that oak. For luck, she said. It's gone.", "The hedge has been cut dead straight. Nobody in the valley cut it."],
        CROWN => &["There is a proper fork for it, and I shan't be the one to tell them.", "They've a new coat of arms. It's mostly debts.", "One doesn't ask how the duchess stays so young.", "I was presented at court. They asked me my height and my weight."],
        METRO => &["My rent went up again. The lift still doesn't work.", "I've lived here nine years and I've never met the people upstairs. They walk about at four.", "The train was exactly on time. Nobody was driving it.", "I'm on three lists for a flat with a window."],
        KURO => &["My lamp's been hacked. It only does pink now.", "Don't use the lower stairs after two. They're longer.", "Somebody's selling faces in the arcade. Cheap. Too cheap.", "The adverts know my middle name."],
        GRAU => &["The bell's cracked. We ring it anyway.", "Four crows on the gibbet and none of them hungry.", "The abbot says the statue has turned its head. He says it's the light.", "We burn the oldest candles first. Nobody remembers why."],
        YUKI => &["The snow fell upward for a moment this morning. Only a moment.", "I left an orange at the shrine. It was peeled when I came back.", "The kettle sang before I lit the stove.", "We sweep the path at dawn so we can see what walked on it."],
        DEEP => &["Knock three times on the rock. If it knocks back, go home.", "I've not been up top since spring. Is it still blue?", "The lifts hum a note lower than they did.", "There's a door at level nine. It's on the wrong side of the wall."],
        SALT => &["Never whistle on the pier. It's rude to them.", "The tide brought in a boot. It was laced.", "My father's boat came home without my father. Clean as a plate.", "You salt the step, you salt the bread, you salt the grave."],
        OSSU => &["We build with what we are left with. It's only manners.", "The wind has been in the chimes all week. It says 'ah'.", "My grandmother's in that arch. Third from the left. Say hello.", "The well is deeper than it was. We didn't dig."],
        _ => &[],
    }
}

/// Nobody under twelve cares about the price of anything.
pub fn young() -> Lines {
    &["I can hold my breath for a hundred. I did it yesterday.", "Do you want to see a dead beetle?", "I'm not tired.", "When I grow up I'm going to be a wall. Nobody gets past a wall.", "My tooth's coming out. Look. Look!", "There's a hole behind the school and it goes ALL the way.", "I know a secret but I'm not allowed to say it's about the well.", "I drew you. You've got too many arms but it's good.", "If you walk on the cracks they can count you.", "Can I have your hat?"]
}

/// What one of them comes out with. (Where nobody has ever been counted, nobody can be by treading on a crack.)
pub fn come_out_with(elder: bool, r: &mut Rng) -> &'static str {
    let l: Vec<&'static str> = young().iter().copied().filter(|l| !elder || !l.contains("count")).collect();
    *r.pick(&l)
}

/// Under four, one makes do with the words one has.
pub fn babble() -> Lines {
    &["Ba!", "Dog?", "Up. Up!", "No.", "Mine.", "More!", "All gone.", "Shoe.", "What that?", "Moon!", "Uh-oh.", "Hat!", "Again!"]
}
/// To somebody very tall whom one has never seen before.
pub fn small_hello() -> Lines {
    &["Hello. You're big.", "I'm not supposed to talk to you.", "Have you got a horse?", "I like your coat.", "What's in your bag?", "Are you from the other side of the hill?", "My arm's nearly as long as yours."]
}
/// What a child says to a grown-up's question, where a grown-up's answer will not do.
pub fn small_answer(s: &Society, id: Id, ask: super::talk::Ask, r: &mut Rng) -> Option<String> {
    use super::talk::Ask;
    let p = s.p(id);
    let age = p.age(&s.clock);
    if age >= 13.0 {
        return None;
    }
    if age < 4.0 {
        return Some(if ask == Ask::Bye { "Bye-bye." } else { r.pick(babble()) }.to_string());
    }
    let home = [p.mother, p.father].into_iter().filter(|i| *i > 1).map(|i| s.p(i)).find(|q| q.alive() && q.home.map(|h| (h.town, h.lot)) == p.home.map(|h| (h.town, h.lot))).map_or("my big bed".to_string(), |q| q.given.clone());
    // (whoever has one of those who were made at home has something to say about that as well, and before the mouse)
    let nan = super::dealings::with(s, id, None).into_iter().find(|d| matches!(d.what, super::dealings::What::Roof | super::dealings::What::Raised)).map(|d| (super::clockwork::pet_name(id, s.p(d.it)), s.p(d.it).spoken_of()));
    if let Some((n, [they, them, ..])) = nan.filter(|_| matches!(ask, Ask::Town | Ask::News | Ask::Rumour | Ask::Feelings)) {
        let up = super::talk::cap(they);
        let v = match ask {
            Ask::Town => vec![format!("I live over there. With {home}. And {n}. {n} doesn't go to bed. I've checked."), format!("That's our house. {n} does the step. You can walk on it, but {they} does it again after.")],
            Ask::News => vec![format!("{n} can do all the voices. Even the wolf. {up} asks if I'm sure, first."), format!("I asked {n} how old {they} is and {they} said, 'which part?'")],
            Ask::Rumour => vec![format!("{n} talks to the clock when there's nobody there. I was there. I was under the table."), format!("I gave {n} my tooth. {up} hasn't got any. Don't tell.")],
            _ => vec![format!("I'm all right. {n} says that I'm all right, and {they} counted."), format!("Good. {n} is cold, though. I put my scarf on {them}.")],
        };
        return Some(r.pick(&v).clone());
    }
    let v: Vec<String> = match ask {
        Ask::Name => vec![format!("I'm {}. I'm {}. How old are you?", p.given, age as i32), format!("{}. It's spelt how it sounds.", p.given)],
        Ask::Town => vec![format!("I live over there. With {home}. And a mouse, but that's a secret."), "That's my street. You can walk on it if you want.".into(), "There's a well, and you're not to lean in it.".into()],
        Ask::News => vec!["A dog was sick in the square.".into(), "I lost a tooth. I'm going to lose another one.".into(), "Somebody left a glove on the wall and nobody knows whose.".into()],
        Ask::Rumour => vec![come_out_with(p.elder, r).to_string()],
        // (where nobody has ever come in there has been nothing to frighten them with)
        Ask::Machines if p.elder => vec!["One of the what?".into(), "Is it bigger than a broom?".into(), "No. I saw a beetle once. It was outside, and then it was inside.".into()],
        Ask::Machines => vec!["We're not allowed to say that word.".into(), "They come when you don't eat your crusts. That's what I heard.".into(), "I saw one. It counted me. I counted it back.".into()],
        Ask::Feelings if p.mood.sadness > 0.4 || p.mood.fear > 0.4 => vec!["I want to go home.".into(), format!("Where's {home}?")],
        Ask::Feelings => vec!["I'm hungry.".into(), "I'm bored.".into(), "I fell over but I didn't cry.".into(), "Good. Watch this. Are you watching?".into()],
        Ask::Compliment => vec!["I know.".into(), "I can do it backwards as well.".into()],
        Ask::Bye => vec!["Bye!".into(), "You forgot to say when you're coming back.".into()],
        _ => return None,
    };
    Some(r.pick(&v).clone())
}

/// Odds and ends anybody might say.
pub fn idle() -> Lines {
    &[
        "Is it me, or was the bell late this morning?", "I found a coin in the street. I've been waiting for someone to ask for it.", "Did you ever finish that thing you were making?", "The bread's better at the other place. Don't tell them I said so.",
        "Somebody's cat has adopted me.", "I had a word for this on the way here, and it's gone.", "There's a chair outside number nine. It's been there a week. Nobody sits on it.", "I keep dreaming about a very long corridor.", "You've got something in your hair. No, other side.",
        "I counted the steps to the square. It's one more than it was.", "Do your ears ring when it's quiet? Mine ring in the same place every time.", "My neighbour's learning the fiddle. Pray for us.", "I'd like it to be Restday already.", "I said good morning to a statue. It seemed rude not to.",
        "Everybody's getting taller, or I'm not.", "I left the house with two gloves.", "It smells of rain and pennies.", "Did you hear them singing last night? Neither did anyone else.", "I found my own footprints in the garden. I don't walk in the garden.",
    ]
}

/// More than one of something, or as much as there is of it.
fn many(n: &str) -> String {
    if let Some((a, b)) = n.split_once(" of ") {
        return format!("{} of {b}", many(a));
    }
    let mass = ["ing", "cloth", "milk", "flour", "grain", "wool", "honey", "salt", "sugar", "leather", "oil", "coal", "thread", "dye", "ink", "paper", "plaster", "powder", "wax", "soap", "fish", "metal", "glass", "bread", "noodles", "herbs", "parchment", "sand", "clay", "stone", "plate armour", "wire", "nails", "planks", "painkillers", "antibiotics", "antiseptic", "morphine", "steel", "sulfur", "scissors", "seeds"];
    if mass.iter().any(|m| n.ends_with(m)) {
        return n.into();
    }
    if let Some(a) = n.strip_suffix("fe").or(n.strip_suffix("af").map(|_| &n[..n.len() - 1])) {
        return format!("{a}ves");
    }
    if n.ends_with('y') && !n.ends_with("ey") && !n.ends_with("ay") && !n.ends_with("oy") {
        return format!("{}ies", &n[..n.len() - 1]);
    }
    if ["s", "x", "ch", "sh", "tomato", "potato"].iter().any(|e| n.ends_with(e)) { format!("{n}es") } else { format!("{n}s") }
}
/// "the Reed Crown", but "Brandt's Bakery".
fn the(n: &str) -> String {
    let n = n.trim_start_matches("The ");
    if n.contains("'s ") || n.contains("s' ") { n.into() } else { format!("the {n}") }
}

fn dearest(s: &Society, town: usize, r: &mut Rng) -> Option<String> {
    let m = &s.towns[town].market;
    let mut v: Vec<(f32, u16, f32)> = m.goods.iter().filter(|(i, g)| g.want > 1.0 && item::def(**i).value > 0.4).map(|(i, g)| (g.price / item::def(*i).value, *i, g.price)).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let (first, last) = (v.first()?, v.last()?);
    if first.0 > 1.45 && r.chance(0.7) {
        let v = &v[..v.iter().take_while(|x| x.0 > 1.45).count().min(5)];
        let (_, id, p) = v[r.below(v.len())];
        let n = many(item::def(id).name);
        return Some([format!("Have you seen what they're asking for {n}? {:.0} coins apiece.", p.max(1.0)), format!("There's hardly any {n} to be had. I went to three places."), format!("If you've any {n} at home, sell it now.")][r.below(3)].clone());
    }
    if last.0 < 0.7 && r.chance(0.5) {
        let d = item::def(last.1);
        let n = many(d.name);
        let food = matches!(d.kind, item::What::Food { .. });
        return Some(if food && r.chance(0.5) { format!("I've had {n} every night since Marketday. It's what's cheap.") } else { format!("You can't give {n} away this week.") });
    }
    let ix = &m.index;
    if ix.len() > 6 {
        let (now, then) = (ix[ix.len() - 1], ix[ix.len() - 6]);
        if now > then * 1.07 {
            return Some("Everything costs more than it did last week. My purse hasn't been told.".into());
        }
        if now < then * 0.93 {
            return Some("Prices are coming down. I don't trust it.".into());
        }
    }
    None
}

/// What there is between two places, as it comes up over a fence.
fn between_us(k: Knot, other: &str, year: i64, r: &mut Rng) -> String {
    let v: &[&str] = match k {
        Knot::Grudge => &["Somebody from {o} was at the bar. Nobody served him. It's about the year {y}.", "I wouldn't buy a hen from anybody in {o}. Not after {y}.", "My mother spat when she said {o}. She'd never been. It's how it's said."],
        Knot::Debt => &["We still owe {o} for {y}. Don't bring it up.", "Nobody's paid {o} what they were promised. It's been long enough that it's a saying.", "They count it every winter in {o}, what's owed from {y}. We count it too. It comes out different."],
        Knot::Treaty => &["We don't fight with {o}. It's written down somewhere.", "There's a paper with {o}'s name on it in the hall. Nobody's allowed to touch it. That's how it keeps.", "Whatever else, we answer when {o} rings its bell. Since {y}."],
        Knot::Trade => &["The cart from {o} is late. It's been late since {y}.", "Half of what I'm wearing came from {o}. The good half.", "If the road to {o} washes out we'll be eating turnips by the month's end."],
        Knot::Kin => &["I've an aunt in {o}. Everybody has an aunt in {o}.", "They're cousins, in {o}. You can tell by the ears.", "Half of {o} came from here in {y}, and the other half says that it was the other way about."],
    };
    v[r.below(v.len())].replace("{o}", other).replace("{y}", &year.to_string())
}

/// Something that is told of the place, or of its people, by somebody who had it from somebody: short enough for the street.
pub fn past(s: &Society, a: Id, r: &mut Rng) -> Option<String> {
    let me = s.p(a);
    let h = &s.land.history;
    let l = &h.lore;
    let mut v: Vec<String> = vec![];
    if let Some(p) = l.people(me.culture) {
        v.extend(p.sayings.iter().map(|x| format!("{x} That's what we say.")));
        if !p.taboo.is_empty() {
            v.push(format!("You don't {}. My grandmother got up out of her chair to say so.", p.taboo.trim_end_matches('.')));
        }
        v.extend(p.custom(s.clock.month_index()).map(str::to_string));
    }
    for b in l.bonds_of(me.town).take(4) {
        v.push(between_us(b.knot, &h.places[b.other(me.town) as usize].name, b.year, r));
    }
    for q in l.souls_of(me.town).take(3) {
        v.push(match q.fame {
            Fame::Crime => format!("Shut the door at night. People did, in {}'s time, and look.", q.name),
            Fame::Hero | Fame::Saint => format!("They ought to have another {}. They'd not know what to do with one.", q.name),
            Fame::Maker => format!("{} made that. You can't get anybody to make one now.", q.name),
            Fame::Fool => format!("Don't be a {}. Everybody here knows what I mean.", q.name),
        });
    }
    v.extend(l.legends_of(me.town).map(|x| format!("My gran had it that {}", x.strip_prefix("They say ").unwrap_or(x))).filter(|x| x.starts_with("My gran had it that ") && x[20..].starts_with(|c: char| c.is_lowercase())));
    v.retain(|x| x.len() < 165);
    (!v.is_empty()).then(|| v.swap_remove(r.below(v.len())))
}

// ---- in the cities that nobody has found (`civ::fallen`)

/// What has been ready to be said, for longer than there have been years, to the first who should come in from outside.
pub fn at_last() -> Lines {
    &[
        "You are late. It does not matter. Sit down.", "Is it over? We were to wait inside until it was over.", "We kept it swept. You will want to see the stairs first.", "There is a chair for you. There has always been a chair for you.",
        "Which of them sent you? No. Eat something, and then tell us.", "You are smaller than we were told.",
    ]
}
/// To somebody from outside, when it is no longer the first time that there is one.
pub fn from_outside() -> Lines {
    &["You are the one who came in. We have been told.", "Do you sleep, where you come from?", "May I touch your sleeve? It has buttons on it.", "Say something about the outside. A small thing will do.", "Mind the step. It was swept this morning.", "The children have drawn you. They got the hat right."]
}
/// Good day, among people who have known each other's houses since before there were years.
pub fn house_hello() -> Lines {
    &["The stairs are clean, {you}.", "Swept, {you}?", "A quiet morning to your house, {you}.", "All here, {you}.", "Nobody at the gate, {you}. All is well."]
}
/// What they talk about.
pub fn house_talk() -> Lines {
    &[
        "I did the ninth stair twice. Nobody will know. I will know.", "My grandmother heard somebody knock once. It was a branch.", "They say there are nine peoples outside. Nine. Who would need nine?", "I dreamt that somebody stood in the gate, and it was only evening.",
        "The lamps burnt evenly last night. Every one of them.", "When whoever built it comes back they will look at the corners first.", "We are nearly finished, you know.", "There is one chair over at our table. I laid for it, as one does.",
        "The dust comes from outside. I sometimes look at it for a long time.", "My house has always had the bell. I count it, and it comes out.", "Somebody ought to grow tired of it. Nobody ever has.", "The black stone keeps the warmth. Put your hand on it.",
    ]
}
/// What they know of the way to anywhere else.
pub fn no_way_on() -> Lines {
    &["There is the wall, and then there is the wood. You came out of it, so there must be another side to it.", "Past the gate? We have not looked. One was asked not to.", "There is nowhere else. There are only people who are late."]
}
/// And of the machines, which have never counted them.
pub fn no_such_word() -> Lines {
    &["Say it again, slowly. No. It is not one of our words.", "Is that what we were to wait for the end of? Nobody ever said what it was called.", "Nothing comes here at night. We would have heard it on the stairs.", "There is the clock. It has never hurt anybody."]
}

/// Something true about the town, as somebody who lives there would mention it.
pub fn abroad(s: &Society, a: Id, b: Id, r: &mut Rng) -> Option<String> {
    let me = s.p(a);
    let ti = me.town as usize;
    let t = &s.towns[ti];
    let name = &s.land.history.places[ti].name;
    let mut v: Vec<String> = vec![];
    v.extend(dearest(s, ti, r));
    v.extend(past(s, a, r));
    if let Some(q) = (!t.sites.is_empty()).then(|| &t.sites[r.below(t.sites.len())]) {
        if let Some(l) = s.land.towns[ti].lots.get(q.lot as usize) {
            let k = l.arch().name;
            v.push([format!("They're putting up a {k}. About time."), format!("A {k}, of all things. As if we'd nothing better to build."), format!("Have you seen the new {k} going up? I stood and watched for an hour.")][r.below(3)].clone());
        }
    }
    if t.alarm > 0.3 {
        v.push(["Nobody's sleeping. Have you noticed? Not since the siren.", "I've put the bed against the door.", "They're doubling the watch. That means it's worse than they say."][r.below(3)].into());
    }
    if t.treasury < 25.0 {
        v.push(format!("The town's broke. They've stopped lighting the lamps past the {}.", ["mill", "bridge", "chapel", "square"][r.below(4)]));
    } else if t.treasury > 1500.0 {
        v.push("The town hall's sitting on a heap of money, and look at the state of that road.".into());
    }
    // whoever runs things, and whoever sells things
    if let Some(m) = t.folk.iter().find(|i| matches!(s.p(**i).role, Role::Mayor | Role::Ruler) && **i != a && **i != b) {
        let n = &s.p(*m).given;
        v.push([format!("{n} gave another speech. I clapped when the others did."), format!("Say what you like about {n}, the drains work."), format!("{n} walked straight past me. Didn't even nod.")][r.below(3)].clone());
    }
    let shops: Vec<_> = s.land.towns[ti].lots.iter().enumerate().filter_map(|(i, _)| s.lots.get(&(ti as u16, i as u16))).filter(|f| super::folk::sells(f.trade) && f.owner != 0 && f.owner != a && f.owner != b && !f.name.is_empty()).collect();
    if !shops.is_empty() {
        let f = shops[r.below(shops.len())];
        let (n, k) = (the(&f.name), &s.p(f.owner).given);
        v.push(if f.earn > 6.0 { format!("{k} must be doing well. There was a queue out of the door at {n}.") } else if f.earn < -4.0 { format!("I give {n} till winter. Don't tell {k}.") } else { [format!("I like {n}. {k} always remembers what I had."), format!("Meet me at {n} after the bell.")][r.below(2)].clone() });
    }
    // a new face
    if a != PLAYER && b != PLAYER && s.p(PLAYER).alive() && s.land.town_at(s.p(PLAYER).at[0] as i32, s.p(PLAYER).at[2] as i32).is_some_and(|t| t.place as usize == ti) && me.tie(PLAYER).is_none_or(|t| t.known < 0.15) {
        v.push(["There's a stranger in town. Looks at everything as if it's new.", "Have you seen that traveller? Doesn't say much. Buys bread."][r.below(2)].into());
    }
    let n = s.souls(ti);
    if n > 30 {
        v.push(format!("{n} of us in {name}, at the last count. I'd like to know who's counting."));
    }
    (!v.is_empty()).then(|| v.swap_remove(r.below(v.len())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plurals() {
        for (a, b) in [("apple", "apples"), ("loaf of bread", "loaves of bread"), ("knife", "knives"), ("tomato", "tomatoes"), ("cloth", "cloth"), ("sack of grain", "sacks of grain"), ("berry", "berries"), ("glass of water", "glass of water"), ("cartridge", "cartridges")] {
            assert_eq!(many(a), b);
        }
        assert_eq!((the("The Third Fox"), the("Brandt's Bakery")), ("the Third Fox".into(), "Brandt's Bakery".into()));
    }

    /// Every trade has something to say for itself, and nobody runs on.
    #[test]
    fn nobody_is_lost_for_words() {
        let all: Vec<&str> = super::super::garden::roles().into_iter().flat_map(|r| trade(r.1)).chain((0..9).flat_map(folkways)).chain(young()).chain(small_hello()).chain(babble()).chain(idle()).chain(at_last()).chain(from_outside()).chain(house_talk()).chain(no_way_on()).chain(no_such_word()).copied().collect();
        assert!(house_hello().iter().all(|l| l.contains("{you}")));
        assert!(all.iter().all(|l| l.len() < 110 && !l.contains('{') && l.ends_with(['.', '?', '!', '\''])), "{:?}", all.iter().find(|l| l.len() >= 110 || !l.ends_with(['.', '?', '!'])));
        assert!((0..9).all(|c| folkways(c).len() >= 4));
        let n = all.iter().collect::<std::collections::HashSet<_>>().len();
        assert!(n > 160, "only {n} lines in all");
    }
}
