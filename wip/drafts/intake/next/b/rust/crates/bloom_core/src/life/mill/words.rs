//! What is said in the works that is not said at one of its stations (each of those has its own, `bloom_mill::station::lines`): by whoever hangs on the Line and
//! goes past all of it; by those who work there, to them, to one another and to whoever comes down to look; over the counter upstairs, by whoever brings somebody and
//! by whoever is brought; and afterwards, by those who got out.
//!
//! Whose words they are is a matter of who they are ([`Temper`]), and what stands in braces has to be so, or the line is not said ([`super::talk`]).
//! Short, dry, and true. They are polite there. That is what one remembers.
//!
//! `{name}` whoever is in it, `{no}` their number, `{you}` whoever is spoken to, if the one who speaks knows it, `{other}` somebody who hangs near, `{bay}` what is next, by
//! the name it has there, `{n}` how often, `{dear}` whom they miss most, `{know}` something they saw and nobody else knows, `{part}` arm, `{hook}` which frame, `{day}` morning, `{today}` Moonday,
//! `{thing}` the locket, `{whose}` who gave it to them, `{long}` how long, `{they}`, `{them}`, `{their}` whoever it is about.

use bloom_mill::score::Voice;
use bloom_mill::station::{Line, Temper};

macro_rules! says {
    ($($name:ident: $v:ident { $($about:literal { $($t:ident $($l:literal)+;)+ })+ })+) => {
        $(pub static $name: &[Line] = &[$($($(Line { who: Voice::$v, about: $about, temper: Temper::$t, text: $l },)+)+)+];)+
    };
}

// ================================================================ in the row behind the Intake, on a round plate, one behind the other
ROW: Victim {
    // whoever has nothing with them
    "poor" {
        Any "I haven't anything. You're welcome to look." "There was a button. I sewed it on again." "Nothing. They always say 'nothing', don't they? But it's nothing.";
        Pleads "I would have brought something, if anybody had told me to bring something.";
        Bargains "There's nothing on me. There's something at home. I could go and fetch it.";
        Fights "Go on, look. Turn out every pocket there is. There's a hole in the left one.";
        Talks "They look twice. I would look twice myself, if somebody told me that they had nothing.";
        Warns "If you've nothing, say it once. If you say it twice they look harder.";
        Proud "I own nothing. I never did. It has been a great convenience.";
        Numb "Nothing. There was something. No.";
    }
    // for the one thing
    "mine" {
        Any "Not {thing}. Everything else, and not {thing}." "Could I keep {thing}? It's no use to anybody. It's no use to anybody but me.";
        Pleads "I'll go wherever you like. Only let me keep hold of {thing}." "I shan't be any trouble. Not {thing}. I shan't be any trouble at all.";
        Bargains "Have the lot, and leave me {thing}. That's more than fair." "There's a man in the market who'd give you ten for all of that. I only want {thing}.";
        Fights "You can have {thing} when you've had the arm that's holding it." "Put one finger on {thing}. One. Go on.";
        Talks "I've carried {thing} about for years. One gets used to the weight. It isn't heavy. It isn't that.";
        Warns "It's {thing} that they'll want. They'll want yours as well. Have you got anything of yours?";
        Proud "I should like {thing} to be written down by its proper name. It is not 'sundries'.";
        Numb "That's {thing}. It was.";
    }
    // a hand is shut, and there is something in it
    "fist" {
        Any "There's nothing in this hand. It's only shut." "I always hold it like that.";
        Pleads "Don't look at my hand. I'm not hiding anything. I've never hidden anything.";
        Bargains "I'll open the other one for you. Look. That one's open.";
        Fights "You'll need a bar.";
        Talks "It's the damp. It gets into the fingers, and then they won't open. It's quite common.";
        Warns "Shut your hand on it now, and don't open it until you've been asked twice.";
        Proud "My hand is shut because I choose to have it shut.";
        Numb "It's in here. I can feel the edge of it.";
    }
    // to whoever stands next to them
    "passed" {
        Any "Here. Take {thing}. They've not been to you yet." "You have {thing}. You've a minute longer than I have.";
        Pleads "Will you hold {thing}? Only until I'm through. Only until then.";
        Bargains "Hold {thing} for me, and I'll tell you what they do next.";
        Fights "Take {thing}. If they want it they can ask both of us.";
        Talks "Would you mind {thing} for me? One says that to people on trains.";
        Warns "Take {thing}, and keep it on the side where they've looked. They don't look there again.";
        Proud "I'd be obliged if you would look after {thing}. I don't ask that of everybody.";
        Numb "You have it.";
    }
    // over the edge
    "thrown" {
        Any "There goes {thing}. Now nobody has it." "I'd sooner that the fire had it than you.";
        Pleads "I didn't want to. I didn't want you to have it either.";
        Bargains "You ought to have asked what I wanted for {thing}. It's too late now.";
        Fights "Go down there and get it!";
        Talks "Count. I make it three. It's a very long way, that.";
        Warns "Throw it. Throw it now, while there's nobody at the rail.";
        Proud "It was not for sale.";
        Numb "It's gone down. I didn't hear it stop.";
    }
    // whose it was
    "hers" {
        Any "That's from {whose}. {whose} gave me that." "{whose} gave me {thing}. It was raining.";
        Pleads "It isn't mine to give. It's from {whose}. {whose} will ask me where it is.";
        Bargains "{whose} would pay to have {thing} back. You could ask. You could ask today.";
        Fights "{whose} put that into my hand. You take yours away from it.";
        Talks "I said that I couldn't possibly. And {whose} said, don't be silly, and that was {thing}.";
        Warns "If you've anything of anybody's, say their name. They write it down. It may get back.";
        Proud "It was a present. From {whose}. I was given presents.";
        Numb "From {whose}. Once.";
    }
    // they have seen it done to the one before them
    "watches" {
        Any "That coat has eleven pockets. I'd have said four." "They say thank you. Did you hear? They say thank you for every single thing.";
        Pleads "Is it all of it? Do they take all of it?";
        Bargains "There's a number on it. If there's a number there's somebody one can talk to.";
        Fights "I'd like to see them try that with me. I expect that I shall.";
        Talks "It's very thorough. I've worked for people who weren't half so thorough with the silver.";
        Warns "They found that in no time. Don't put it up your sleeve.";
        Proud "They folded it. They needn't have folded it.";
        Numb "That was everything there was of that one. It's on a belt.";
    }
    // held out before anybody has asked
    "handed" {
        Any "Here's {thing}. You needn't look for it." "I'll give it to you. Then it was I who gave it.";
        Pleads "There. That's all of it. You needn't go looking.";
        Bargains "I'm giving you {thing}. Put down that I gave it.";
        Fights "Here. I hope that it's heavy.";
        Talks "I thought that I'd save you the bother. You've a good many to get through.";
        Warns "Hold it out. It's quicker, and they're quieter about it.";
        Proud "I prefer to hand it over myself.";
        Numb "Here.";
    }
    // and behind the last of them
    "bare" {
        Any "I had pockets this morning." "It's odd how light one is." "That's {thing}, on the belt. That's my number on it.";
        Pleads "I keep feeling for {thing}. It was in here. It was always in here.";
        Bargains "There must be a window where one goes to ask for it back. There's always a window.";
        Fights "I want {thing} back. I'm not going down there without {thing}.";
        Talks "All that, and it went by in a minute and a half. One thinks that one has so much.";
        Warns "They didn't ask me what I know. That's still in here. Remember that.";
        Proud "They have my things. That is all that they have.";
        Numb "Two hands. Nothing in them.";
    }
    // somebody has brought it to them
    "again" {
        Any "It's {thing}. Somebody has had it in their hand. It's warm." "You went and got it. You went all the way and got it.";
        Pleads "Don't let them see that I have it. Stand there. Stand so that they don't see.";
        Bargains "That makes me one thing up on them. I've never been one up on anybody.";
        Fights "Now let them come.";
        Talks "I'd just been thinking what I should say about {thing}, if anybody asked. And nobody was going to ask.";
        Warns "They'll have it again at the next door. Never mind. I've had it twice now.";
        Proud "Thank you. I should like that to be written down as well.";
        Numb "Oh. It's mine. I know that it's mine.";
    }
}
// ================================================================ he who sits at the end of the belt behind the Intake, and has had all of it before him
SORTED: Head {
    // asked what has become of somebody's things
    "things" {
        Any "Lot {no}. {things}" "{name}. I have it in front of me. {things}" "One forgets a face. One does not forget a hammer. {things}";
    }
    // of somebody who had nothing
    "no things" {
        Any "Lot {no} came with two hands, and there was nothing in them. It was very restful." "Nothing. I looked twice, because one does.";
    }
}

says! {
// ================================================================ on the Line
HANGING: Victim {
    // let go of for the first time, and there is no floor
    "hung" {
        Any "My feet. Where are my feet? Oh. There." "They said that it wouldn't take long." "It's a long way down. It's only a yard, from the street.";
        Pleads "It was only the knee. Somebody said that it was only the knee." "I can do stairs. Would you tell them? I can still do stairs." "There'll have been a mistake. There's somebody of nearly the same name.";
        Bargains "I know eleven houses from the inside. I know where everybody keeps it." "I'm worth more standing up. Ask anybody. I'm worth a good deal more standing up.";
        Fights "Not the wrists. Take your hands off my wrists." "I've opened tins with less than this. It'll give. It'll give.";
        Talks "It goes down, doesn't it? One wouldn't think so. From the street it's only a yard." "There's quite a view. I'd always wondered what was under it.";
        Warns "You at the back. Don't look down. Look at my collar. That's it, look at my collar." "Whoever's next: they start with the left. Give them the right.";
        Proud "I walked in here. Write that down. I was not carried." "I know perfectly well what this is. You needn't lower your voice.";
        Numb "Oh." "So it's today." "Is it this one that I stand on? There isn't one. No.";
    }
    // the next thing on this floor, as it comes nearer
    "ahead" {
        Any "Is that where we stop? We're slowing down." "That's {bay}. Somebody said so, further up.";
        Pleads "Not {bay}. Anything, but not that one. I've seen that one." "Let me go round once more. Only once more, and then I'll be good.";
        Bargains "If it's all the same to you I'd go round again. I'd tell you something for it." "I'll go in first, if you'll leave me the hands. That's fair. Isn't that fair?";
        Fights "If that comes near me I'll break it at the elbow." "Come on, then. Come on. I've still got both arms.";
        Talks "That's {bay}, I think. They've names for all of them. I suppose that one has to call them something." "It has a nice lamp, that one. You'd not think that they'd trouble with a lamp.";
        Warns "It's {bay} next. Make yourself heavy. They don't like it when you're heavy." "Two clicks, and then it's you. Remember: two.";
        Proud "{bay}. I shall keep my eyes open. I should like to see them do it with my eyes open." "Don't hold me. I can hang perfectly well by myself.";
        Numb "That one, then." "Yes. I saw it the last time.";
    }
    // somebody nearby has stopped talking
    "behind" {
        Any "They were counting, behind me, and now they aren't." "It's gone quiet. I liked it better when it wasn't quiet.";
        Pleads "What are they doing to that one? Is that what they'll do? Is it?" "Make it stop. Somebody make it stop. No. No, don't make it stop like that.";
        Bargains "That one had nothing to tell you. I have. I've got things to tell you.";
        Fights "I heard that. You, up there. I heard that!";
        Talks "You hear the clip, and then there's one less talking. I've noticed that. I do notice things.";
        Warns "That was quick. Did you hear? If it's quick that's good. Remember that it was quick.";
        Proud "They did not scream. I was listening. I want it known that they did not scream.";
        Numb "That's another." "Two clicks.";
    }
    // over the pit, where it is light
    "fires" {
        Any "It's warm. That's the first time today that I've been warm." "One can see the others by it. Look how many. Look how many of us there are.";
        Pleads "It's only on the way. Tell me that it's only on the way." "I'm slipping. I'm not. I thought that I was slipping.";
        Bargains "There's thirty in the mattress. It isn't mine, it's his. I'll tell you which house.";
        Fights "Swing. If we all swing. Come on, the whole row of you, swing!";
        Talks "They do say that it never goes out. Somebody must sit up with it." "It does something for one's colour. I expect that we all look very well.";
        Warns "Don't shut your eyes for it. It comes through the lids. Look at the ones who are further on.";
        Proud "I have seen a bigger one. I was made in front of it. I was not afraid then either.";
        Numb "Orange. Everybody's orange.";
    }
    // and there is the first floor again
    "round" {
        Any "{n} times. They've forgotten me, or they're keeping me." "I've been past here {n} times. I know the order by heart. I could do it for them.";
        Pleads "{n} times now. Couldn't somebody just say? One way or the other?";
        Bargains "I've been round {n} times. That costs you something, hanging me here. Let me earn it.";
        Fights "Still here! {n} times, and I'm still here!";
        Talks "Round again. One begins to have a favourite floor. Isn't that dreadful? I have a favourite floor.";
        Warns "It's slow on the way down, and quick on the way up. If you mean to do anything, do it on the way up.";
        Proud "{n} times, and they haven't had a word out of me that I did not mean to give them.";
        Numb "Round." "Again.";
    }
    // the points have gone over, and they are for them
    "called" {
        Any "That was mine. That was my number." "It's turning. Why is it turning?";
        Pleads "No, wait. There were others before me. There was a tall one, take the tall one. No. No, I didn't mean that.";
        Bargains "Now? I hadn't finished telling you. It's good, what I know. It's worth waiting for.";
        Fights "Come and get me down, then. One of you. Come up here and do it.";
        Talks "Well. That's me. It was nice, talking. Was it? It was.";
        Warns "Both clicks. That's me. Move up, you others, they'll take from the front.";
        Proud "Thank you. I can manage." "I heard you the first time.";
        Numb "Yes.";
    }
    // to whoever hangs next to them
    "next" {
        Any "What are you called? I'm {name}. I'd like somebody to have heard it." "You're shaking the rail. Breathe. I know. Do it all the same.";
        Pleads "Would you talk to me? It needn't be about anything." "Don't let them put anybody between us. Say that we belong together.";
        Bargains "If they ask you about me, you never saw me with anything. I'll say the same for you.";
        Fights "If yours is loose, say 'cabbage'. Don't say 'loose'. Say 'cabbage'.";
        Talks "You're new. I was new this {day}. What did they tell you that it was? They told me that it was the knee.";
        Warns "When they let one hand go, keep it. Sit on it. Put it in a pocket. Keep it." "They'll ask what you're called. Say it slowly. It's the last time that anybody writes it down." "The big one asks what hurts. It isn't being kind. Say that it's your ear." "The one who talks low is sorry. Don't be cross with that one.";
        Proud "Chin up. They look at your face first. I wouldn't give them one.";
        Numb "It doesn't matter which way you face.";
    }
    // two who have hung beside one another for some time
    "friend" {
        Any "Are you still there, {other}? Say something. Anything. Good." "{other}, tell me the one about the dog again.";
        Talks "I said to {other}: if I'd met you anywhere else I'd never have spoken to you. Think of that.";
        Warns "{other}. They've stopped looking. Now. Try the left one now.";
        Proud "This is {other}. We came down together. I'd be obliged if you'd take us together.";
        Pleads "Not {other}. Take me. No, take, oh, don't take {other}.";
        Fights "You leave {other} alone!";
        Bargains "Two for one. {other} and me. We're used to each other. That's worth something in a house.";
        Numb "{other} is here. That's something.";
    }
    "names" {
        Any "{other}. And the one with no legs, who wouldn't say. That's all of us since the stairs. I'm learning them." "I say them over. {other}, and the rest. If I'm ever read they're all in there.";
        Warns "Learn the ones on either side of you. Then somebody learns you. That's how it holds.";
        Proud "Somebody ought to have all of them together, and written down. I have a good memory. It is one of the things that I was sold for.";
    }
    "sing" {
        Any "One for the kettle, and two for the stair, and nobody home when the kettle is there." "Put out the lamp, love, the morning will keep. Put out the lamp, love, and go off to sleep." "Down by the water the willows are tall, and nobody's waiting there, nobody at all.";
        Fights "Oh, the big wheel turns and the little wheel turns, and the devil take the hand that turns it!";
        Numb "Hm hm. Hm hm. Hm.";
    }
    "count" {
        Any "A hundred and six. A hundred and seven. That's a lamp. Lamps don't count. A hundred and seven." "Nine hooks, and one of them empty. Nine hooks, and two of them empty.";
        Talks "It's forty heartbeats from the big doors to the smell. It isn't my heart. It's the one downstairs.";
        Warns "Eleven seconds between the clips. When it's quicker they're behind, and then they don't look so closely.";
        Proud "I am counting so as to know. It isn't so as not to scream.";
        Numb "One. One. One.";
    }
    // to somebody who came down the stairs in a coat, and will go up them again
    "begs" {
        Any "You can go. You can just go up those stairs. Do you know that?" "Have you come for somebody?";
        Pleads "You're not one of them. You've a coat on. Please. It's only two catches." "Don't go. You needn't do anything. Only don't go yet." "Buy me out. They'll tell you that it doesn't cost much any more. It doesn't cost much any more.";
        Bargains "I'd work it off. Every coin of it, and I don't sleep. Think what that comes to in a year." "I can keep books. I can cook. I can sit very still. One of those must be wanted.";
        Fights "What are you looking at? Get me down, or go away. Get me down!" "Lend me that. Whatever you've got there. Lend me it for one minute.";
        Talks "I expect you've come for somebody. One can tell, by how they look along the row." "Is it still raining? It was raining when I came in. I'd left the washing.";
        Warns "You oughtn't to stand there. That's where it comes out." "Go up again. They count whoever comes down as well.";
        Proud "If you've come to look, look. If you've come to help, the lever's behind you.";
        Numb "Visitors.";
    }
    // and there is somebody whom they would like to have told
    "word" {
        Any "Are you going back up? There's {dear}. Say that I said good night. I always say it, and today I didn't." "Would you tell {dear} that it was quick? You needn't know whether it was. Only say it." "{dear} will look in the cupboard under the stairs. Tell {dear} that I'm not in the cupboard.";
        Talks "If you should run into {dear}: the blue bowl isn't to go in hot water. That's all. That's really all.";
        Proud "If you see {dear}: I kept my gloves on. They'll know what that means.";
        Pleads "Tell {dear} where I am. Only that. Somebody would come, if somebody knew where I am.";
        Bargains "Find {dear}, and there's something in it for you. {dear} would pay. I'm nearly sure that {dear} would pay.";
        Fights "Tell {dear} who signed for me. Tell {dear} the name. I want that known.";
        Warns "Tell {dear} not to come here. Whatever they say about papers. Not to come here.";
        Numb "There was somebody. {dear}. It doesn't matter.";
    }
    // something they saw once, for something they would like now
    "offer" {
        Bargains "I'll give you one for nothing, so that you know that they're good. {know}. There's more." "{know}. I was in the room. Let me down, and I'll say it to whomever you like.";
        Any "{know}. Nobody knows that but me. That ought to be worth a pair of hands.";
        Proud "{know}. I tell you that for nothing. I don't trade.";
        Pleads "I know something. Would that help? {know}. Is that the sort of thing?";
    }
    // asked what they know, and it is nothing
    "nothing" {
        Any "Nothing that anybody would pay for. I was always told that I was discreet." "I know where the spoons are. I don't suppose that's any use to you.";
        Bargains "Not that one. I'd need to think. Give me until the next floor.";
        Proud "I know a good deal. I don't know anything that I would say.";
        Numb "I used to.";
        Talks "I know how eleven people like their eggs. It isn't that sort of thing, is it?";
    }
    // somebody has said that they will get them out
    "promise" {
        Any "Do you mean now? Now would be good." "Say which hook. Say it back to me, so that I know that you know." "You needn't. It's very kind. When?";
        Pleads "Don't say it if you don't mean it. No. Say it. Say it anyway.";
        Fights "Then stop talking, and start with the left.";
        Talks "People do say that. I say it to the ones behind me. It helps, I think.";
        Proud "I shan't hold you to it. I should like you to know that I heard it.";
        Numb "If you like.";
        Warns "Not from there. They can see you from there. From behind the lamp.";
        Bargains "I'd not forget it. I don't forget anything. That's what's wrong with me.";
    }
    // and who the others are
    "others" {
        Any "There's {others}. There were more, this {day}." "{others}. I've got them all in order. I can do it backwards.";
        Proud "{others}. I should like it to be known that they were here.";
        Numb "{others}.";
    }
    "no others" {
        Any "I don't know any of them. I didn't like to ask." "They don't put us together for long enough.";
    }
    "nobody" {
        Any "There isn't anybody. That's all right. It makes it simpler." "I've been thinking who. Isn't that funny? I can't think who.";
        Proud "Nobody who would wish to hear it from a stranger.";
        Numb "There was. I think that there was.";
    }
    // one of the cuffs has not shut
    "cuff" {
        Any "Don't look at my hand. Look at my face. The left one isn't shut." "It gave. Did you see? It gave.";
        Fights "It's open. It's open. When it gets dark, further down. Don't anybody say anything.";
        Warns "Mine's open. If I go, don't shout. If you shout they look.";
        Proud "They have not shut it properly. One would think that they'd be more careful.";
        Numb "It's open. I don't know what one does with that.";
    }
    "freed" {
        Any "Which way? Which way is up? Is that up?" "I can't feel my arms. It doesn't matter. Which way?" "There's one behind me. We can't just go. There's one behind me.";
        Proud "Thank you. I should like to use the front door.";
        Fights "Give me that. No. I'll go last. Give me that, and I'll go last.";
        Numb "Do I walk? I could try to walk.";
    }
    // as far as the stairs, and somebody has them by the wrists
    "caught" {
        Any "I was nearly there. I could see the door. I was nearly there." "Not the same one. Please. Any of them, but not the same hook.";
        Pleads "I won't do it again. I won't. I only wanted to see the street.";
        Fights "Get off. Get off! I'll have that arm of yours. It isn't even yours!";
        Proud "You need not hold me. I know where it hangs.";
        Numb "Yes. All right.";
        Warns "It's the second stair that creaks. Somebody remember that. The second stair.";
    }
    // somebody they know, up there where the glass is
    "seen" {
        Any "That's {dear}. Up there, behind the glass. {dear}! No. They're looking at the other one." "{dear}! It's me! I look different. It's me!";
        Proud "{dear} is up there. Turn me round, please. I don't want to be seen from the front.";
        Numb "{dear}. Yes. They came to look.";
    }
    "known" {
        Any "{other}? Is that you? It is. Oh, it is you." "I know that one. That's {other}. We used to do the same street.";
        Pleads "{other}! They've got you as well. Oh, no. I thought that you were all right.";
        Proud "Good {day}, {other}. I had hoped to see you anywhere else.";
    }
    // called back, against a slip
    // (it rings all the way down, and the Line goes three times as fast: somebody is had back)
    "bell" {
        Any "That's the bell. Somebody's being fetched. Is it me? Look at the number. Is it me?" "It goes faster. It only goes as fast as this when somebody's been paid for.";
        Pleads "Somebody's come! Who is it? Whom have they come for?";
        Bargains "If they take the wrong one, say nothing. Say that it's you.";
        Talks "It's rung twice since I've been here. Both times it was for somebody else.";
        Warns "Keep your elbows in. It takes the corners badly when it's rung.";
        Fights "Up there! Here! There's two of us! There's nineteen of us!";
        Proud "One doesn't look up. It'll be for somebody else.";
        Numb "It rang. Now it's stopped.";
    }
    "fetched" {
        Any "Down? Down to go home, or down?" "They've called me back. Nobody gets called back." "Is it you? I'd stopped saying that you would. I said it, and said it, and then I stopped.";
        Proud "I was sure of it. I was not at all sure of it.";
        Pleads "Don't change your mind on the stairs. Please. People change their minds on the stairs.";
        Numb "I don't, which way do I, I'd got used to it.";
        Fights "You've got a nerve. Get me down first. Then I'll tell you.";
    }
}
// ================================================================ only a head, in an iron cup on a chain that goes round
RIDING: Victim {
    "hung" {
        Any "It goes round. That's all it does. One gets to know the wall." "I keep trying to sit up." "There's a draught where I stop.";
        Pleads "Is mine still up there? They said that they'd keep it with me. Is anybody keeping it with me?" "Tell them that I'm not finished. I'm only what's on top.";
        Bargains "I don't eat, I don't take up a chair, and I know four languages. Somebody must have a shelf.";
        Fights "Bring me that arm. Any arm. I'll show you what I can do with one arm.";
        Talks "You get a lovely view of everybody's chins." "I used to mind the stairs. Fancy minding stairs.";
        Warns "Keep your tongue in when we go round the corner. There was one that didn't.";
        Proud "I shall go on facing the front. It is the only thing that they have left to me, and I intend to do it well.";
        Numb "And round." "That lamp again.";
    }
    "ahead" {
        Any "Is it {bay}? It's got the light of {bay}." "We're slowing down. We don't slow down for nothing.";
        Pleads "Not {bay}. I've been good. I've hardly said a word since the corner.";
        Fights "I've still got teeth. Come and count them.";
        Talks "That's {bay}. They say that one doesn't feel it. I don't know who says that. It can't be one of us.";
        Warns "Shut your eyes at {bay}. It's the light that does it.";
        Proud "If that is {bay} I should like it to begin with me.";
        Numb "Another one with a light.";
    }
    "begs" {
        Any "You, with the hands. Yes. You've got two." "Take me out. I'm no weight. I'd go in your coat." "Would you scratch my nose? It's been since yesterday.";
        Pleads "Under your arm. Only as far as the door. I'd be ever so quiet under your arm.";
        Bargains "I'd light a hall. I'd mind a till. I'd tell you what your neighbours say. Take me with you.";
        Proud "I'm not asking to be carried far. I'm asking to be carried properly.";
        Fights "Pick me up. Go on. Or are you only here to look?";
        Talks "It's very good of you to stop. They mostly walk along with one, and then there's a pillar.";
        Numb "Oh. A coat.";
    }
    "offer" {
        Any "I know one. {know}. That's for you, if I'm on a shelf by tonight." "I hear things. They talk over a head as if it was a hat. {know}.";
        Bargains "{know}. There's more of that. It's all still in here, and it goes where I go.";
    }
    "friend" {
        Any "{other}'s two cups behind. If I say something loud it comes round to her, and she says something back." "I've never seen the rest of {other}. I think that she was tall.";
        Proud "{other} and I have an understanding. We nod.";
        Numb "{other}. Yes. Still there.";
    }
    "next" {
        Any "You're new. There's still oil on you. It stops." "Look at the back of my head, if you like. It's the best part of the ride.";
        Pleads "Talk to me. Please talk to me. It doesn't matter what about.";
        Warns "When the arm comes down it's for the ones who look up. Look down." "They've a drawer for the ones who cry. I've seen it opened.";
        Talks "I was a waiter. What were you? No, let me guess. It's all in the forehead.";
        Fights "If you bite it lets go. Only the once. But it does let go.";
        Proud "Good {day}. I would get up.";
        Bargains "You tell me what you know and I'll tell you what I know, and whoever gets off first can sell it.";
        Numb "Mm.";
    }
    "names" {
        Any "Cup one is Bess, and then nobody, and then {other}, and then me. That's a street, that is." "I say them backwards as well. One has the time.";
        Warns "Tell me who you were. If I get off I'll have it with me. I've nothing else to carry.";
        Numb "There was somebody in that one.";
    }
    "sing" {
        Any "They can't do the low notes, without a chest. We do the top line." "When it goes round the corner it sounds like more of us.";
        Talks "I can't tap my foot to it. You've no idea how much of a song is the foot.";
        Proud "It was a contralto. It is a sort of whistle now. The tune is correct.";
    }
    "count" {
        Any "Fifty-one cups, and it begins again. There's a dent in the ninth." "Twelve seconds to the corner. Nine to the lamp. Twelve to the corner.";
        Numb "Nine. That is the dent. Nine.";
        Proud "It is a quarter past. One can tell by who is crying.";
    }
    "word" {
        Any "There's {dear}. Would you tell {dear} which cup? It's got a dent in it." "Tell {dear} that I'm not in pain. It isn't so, but tell {dear}.";
        Proud "You might mention to {dear} that I am still myself. From here up.";
        Bargains "{dear} would give something for me. Not much. But I'm not much.";
    }
    "round" {
        Any "That's {n}. I've been past that hook {n} times, and I still think that somebody's standing there.";
        Talks "{n} times round. If it was a road I'd be home.";
        Numb "{n}. Or it's the first.";
    }
    "behind" {
        Any "There's an empty cup behind me. It wasn't empty at the lamp.";
        Fights "Put that one back! You, with the arm! Put that one back!";
        Numb "One less round the corner.";
    }
    "called" {
        Any "It's stopped. It's stopped for me. Say something. Somebody say something.";
        Pleads "Oh, no. No. Next time round. I'll come next time round.";
        Proud "Mine, I think. Excuse me, everybody.";
        Numb "Up I go.";
    }
    "known" {
        Any "{other}? I'd know that ear anywhere. Where's the rest of you? No. Of course." "That's {other}! Turn round, {other}! No. Nor can I.";
    }
    "seen" {
        Any "{dear}? Down here. No, down here. It's all of me that there is, but it's me." "That's {dear} by the rail. Don't let {dear} see the back.";
        Proud "{dear}. How kind of you to come. You find me rather reduced.";
    }
    "fetched" {
        Any "They've given me a number that goes up. Nobody's number goes up." "Is somebody at the door for me? I'd comb my hair, only.";
    }
}
// ================================================================ what is left of them
PRESSED: Victim {
    "cube" {
        Any "Is somebody there? You'll have to speak up. My ears are on the inside." "I'm quite all right. It's only that I can't find any of me." "Something's pressing on my face. I think it's my knee. I'm nearly sure that it's my knee." "Would you turn me? I've been looking at the same rivet.";
        Talks "One gets used to it. As one does to a bad chair. It's all chair.";
        Pleads "Don't put anybody on top. There's somebody on top already, and they cry.";
        Proud "Half a metre each way. I was a metre and sixty-four. I should like that remembered.";
        Warns "They take from the bottom, at night. Ask to be put at the top. Say that you're a present.";
        Fights "It gives. It gives a little. Wait.";
        Bargains "I'm a good weight. I'd hold a door. I'd hold a door open for years.";
        Numb "Dark. Not dark. Dark.";
    }
    "plate" {
        Any "I used to have a back." "Be careful of the edge. I don't know which one it is. I think that it's me." "I can see the ceiling. It's a good ceiling.";
        Talks "When it rains I'm told that it sounds lovely.";
        Proud "Straight on the wall, if you please. A little to the left.";
        Numb "Flat.";
        Pleads "Don't bend me. It makes a noise, and the noise is me.";
    }
    "wall" {
        Any "There's one below me who hums. I've never seen them. I'd know them anywhere." "They take one out and we all come down a hand's breadth. Then nobody says anything for a day.";
        Warns "Nobody lean. If we all lean it goes. We tried it.";
        Talks "It's quite sociable. It's sociable the way a cupboard is.";
        Numb "Is it still the same year?";
    }
}
SHELVED: Victim {
    "vault" {
        Any "Are you new? It's about ten, by the lamp. It's always about ten." "If you want somebody, ask on the left, and wait. It comes back round from the right." "They had me out on Wellday. A man looked at my teeth, and said 'hm'. I've been thinking about 'hm'.";
        Pleads "Take the one from the end. That one hasn't said anything for a week, and they come for the quiet ones.";
        Bargains "I'm marked down on Restday. You could wait until Restday. I shouldn't tell anybody.";
        Talks "It's a good place, if one likes people. I've never known so many people so well from one side.";
        Warns "When the lamp stops at you, look stupid. They put the clever ones into things.";
        Proud "I am on the third row from the top. That is by price. I did not ask what it was.";
        Numb "Present.";
        Fights "I'll bite. You put your hand in here and I'll bite.";
    }
}
// ================================================================ and afterwards
AFTER: Victim {
    // a hand has come near the back of the neck
    "neck" {
        Any "Not the neck. I'm sorry. Anywhere you like, but not the neck." "It's nothing. It's only where the collar went.";
        Fights "Don't. Don't do that from behind.";
        Proud "I'd rather that you didn't. I shall say it once.";
        Numb "Go on, then.";
    }
    "chain" {
        Any "What was that? Was that a chain? It was a bicycle. Of course it was." "Two clicks. Did you hear two clicks?";
        Talks "There's a noise that a gate makes. You wouldn't notice it. I notice it.";
        Numb "There. No. That was in here.";
    }
    "amber" {
        Any "Could we stand on the other side? It's the lamp. It's that colour." "They have a lamp like that. It's a kind lamp. That's what's wrong with it.";
    }
    "high" {
        Any "I'd rather not look over. It goes down." "I'll take the wall side, if you don't mind.";
    }
    "heat" {
        Any "I'll stand over here. One side of me gets warm, and then I can't think of anything else." "It's a nice fire. I'll go outside for a bit.";
    }
    "nights" {
        Any "When it's quiet I hear the one behind me. There isn't one behind me." "I've counted the hooks in here. There are four. There's nobody on them. I looked.";
        Proud "I sleep very well, thank you. We don't sleep. That was a manner of speaking.";
    }
    // a hand has gone to a pocket
    "pocket" {
        Any "I still go to that pocket." "There was {thing} in there. I know that there isn't. I look all the same.";
        Pleads "Do you think that somebody has {thing} now? Do you think that they're looking after it?";
        Bargains "If you ever see {thing} anywhere, I'd give something for it.";
        Fights "They had no right to {thing}. They hadn't any right to it at all.";
        Talks "One does it without thinking. Like feeling for the banister.";
        Warns "Don't carry anything about with you that you can't say goodbye to.";
        Proud "It's only a habit. I had {thing} for a long time.";
        Numb "Empty.";
    }
    // and then there is something in it again
    "again" {
        Any "That's mine. That's the very one. Where did you find it?" "It's {thing}. I'd stopped looking. I want you to know that I'd stopped looking.";
        Pleads "Can I keep it this time?";
        Bargains "What do I owe you? No. Whatever it is, I owe you that.";
        Fights "They said that it was gone. They looked me in the face and said that it was gone.";
        Talks "I had a whole speech for this. I've had it ready for weeks, and now I don't seem to have it on me.";
        Warns "Don't ever tell anybody how much I minded.";
        Proud "I knew that it would turn up. I didn't. I didn't know that at all.";
        Numb "It's {thing}. It's here. It's in my hand.";
    }
    // asked about it, or not asked
    "tell" {
        Any "They were very polite. I tell people that, and they think that I'm making a joke." "There's a yard, and there's a stair, and then there's a long way down. People don't know about the long way down." "They ask whether it hurt. That isn't the thing that I'd ask.";
        Talks "I can tell you what everything weighs. I never used to know that. I don't seem to be able to stop.";
        Warns "If anybody ever says that it's only the knee: run.";
        Proud "I have been down there and I have come up. I don't know many people who can say that.";
        Numb "I was away for a while.";
    }
    "names_kept" {
        Any "I know forty names. I say them in the morning. Thirty-eight. There were two who wouldn't tell me." "There was somebody called {other}. If you ever come across anybody who's looking for {other}, send them to me.";
    }
    // to whoever signed for them
    "owner" {
        Any "You held the door for me. I've thought about that. You held the door." "You came back. I know that you did. I do know.";
        Fights "You signed. I saw you. You asked him for a pen.";
        Proud "We need not speak of it. I'd ask you not to stand behind me.";
        Numb "Was there anything else?";
        Pleads "I'll be better. I'll do the stairs twice. You needn't ever take me for a walk.";
    }
}
// ================================================================ those who work there
CREW: Staff {
    "bell" {
        Exact "The bell. One to go up. Everybody else remains where they are.";
        Fond "Somebody's been missed. Isn't that lovely? Hold tight, all of you.";
        Sour "Now everything'll be late. It's always towards evening that they think better of it.";
        Soft "Go on. Go on up. Quickly, before somebody finds a mistake in it.";
        Keen "Now it goes! Look at them swing!";
    }
    // to somebody who has just come
    "welcome" {
        Exact "Arms up. Thank you. It goes more easily if you look straight ahead." "Wrists together, please. We begin with the left.";
        Fond "There we are. Somebody has oiled these elbows every Restday. One can always tell." "Don't fold your arms. You'll spoil the hang of it.";
        Sour "Up." "Mind the step. Or don't.";
        Soft "It's cold, I know. It's the iron. It takes a minute to, it takes a minute." "I'm sorry. Other arm. I'm sorry.";
        Keen "Good {day}! You're the heaviest yet!" "Is it your first time? It's everybody's first time!";
    }
    // what is next, for whoever would rather not know
    "tells" {
        Exact "{bay}. You will hear two clips. The second one is yours." "After {bay} it is not long.";
        Fond "That's {bay} that you can see. Do look. The ones who shut their eyes are always sorry." "You'd like to know what's next. I would. It's {bay}. Shall I tell you what they do first?";
        Sour "{bay}. Ask them yourself.";
        Soft "That one's not the worst. It goes quickly, that one. Look at me. Look at me, and not at it.";
        Keen "Hear that? That's {bay}! It's much louder when you're in it!";
    }
    // somebody has asked, again
    "begged" {
        Exact "That has been said. It was put better on Forgeday." "Noted. It makes no difference, and it is noted.";
        Fond "Go on. You've a lovely way of putting it." "They all ask that. It's what they ask second that I listen for.";
        Sour "They've all got a cat." "You've said." "Save it for the scales.";
        Soft "Please don't ask me. I can't. If you ask me I drop things.";
        Keen "Again! Do the bit about the stairs again!" "Nobody's ever said it like that!";
    }
    // and somebody has not
    "limp" {
        Exact "This one does not answer. That is not a defect.";
        Fond "Come along. Don't sulk. One likes to know that somebody's listening.";
        Sour "Best sort.";
        Soft "That's right. You be somewhere else. You stay there.";
        Keen "Is it broken? Hello? There! It blinked!";
    }
    "bet" {
        Exact "I do not bet. The right leg.";
        Fond "The left. It's always the left with the tidy ones.";
        Sour "The left. And I want paying this time.";
        Keen "Two buttons on the left arm! Three!";
        Soft "I don't, I'd rather not. The, oh, don't make me say one.";
    }
    "won" {
        Any "That's three I'm up." "Pay me in screws." "Best of five.";
    }
    // something of somebody's that nobody has written down yet
    "coat" {
        Exact "One overcoat, brown. I have signed for it.";
        Fond "It fits me. It fits me better than it did them, if you ask me.";
        Sour "Pockets. That's all that I ask of a coat.";
        Soft "It was still warm. I've hung it by the stairs. In case.";
        Keen "There's a name in it! I'm going to be Harold!";
    }
    // among themselves, over whoever it is
    "mates" {
        Any "My left sticks. It's been sticking since the big one." "That's a good arm that you've got. Is that the baker's?" "This hand wants to do up people's buttons. I let it. It keeps it quiet." "Eleven out, and fourteen in. Somebody's in there twice." "I had a dream. No, I didn't. It came with the arm." "Who's had the oil can? It's had its nose bent.";
        Exact "Your docket has the date of tomorrow on it. I have corrected it. Now it is late.";
        Fond "Did you see the one with the lovely ears? I've asked if I might have the ears.";
        Sour "Is that the hooter? That isn't the hooter.";
        Soft "Do you ever, no. Never mind. Pass me the cloth.";
        Keen "I can do four in the time that you do three! Watch me!";
    }
    // they have read the list, and have found themselves
    "worn" {
        Exact "I have seen the list. I am fourteenth. The order is correct.";
        Fond "When it's me I'd like the careful bay. I've put in a word.";
        Sour "It's me on Restday. They might have asked.";
        Soft "They'll come for me when I've dropped the next one. It's all right. I'd rather. It's all right.";
        Keen "I'm going up the Line on Grainday! The proper way round, this time. I mean, the other way round.";
    }
    "tired" {
        Any "I'm down to nine bulbs." "If I lie down now it's only until the hooter.";
        Exact "Four minutes, lying down. I shall be cross if I am not woken.";
        Soft "Let me just stand in the water for a minute.";
    }
    // to somebody with a coat on
    "you" {
        Exact "Visitors keep behind the yellow line. There used to be one.";
        Fond "Would you like to hold the lamp? You've a steady hand.";
        Sour "Shop's up the stairs.";
        Soft "You shouldn't see this. Go up. Please go up.";
        Keen "Are you the new one? They said that there'd be a new one! Can you do knots?";
    }
    // who comes every day
    "regular" {
        Exact "Day {n}. We have put a mark on the rail, where your hands go.";
        Fond "I've kept one back for you to look at.";
        Sour "You again. Haven't you a window of your own?";
        Soft "Who is it that you're looking for? If you tell me the number I can, I could look.";
        Keen "That one next! Watch that one! It's going to be good!";
    }
    "thief" {
        Exact "Lot {no} is short. You have something under your coat that belongs to lot {no}.";
        Fond "Put it back, dear. They'll only make it up out of somebody else.";
        Sour "I didn't see that. Put it back before I do.";
        Soft "Take it. Quick. Not by the scales.";
        Keen "Stop! Stop! Oh, go on, run! It's better when they run!";
    }
    // who lets people down
    "freer" {
        Exact "That will be charged by the kilo.";
        Fond "Which of them was it? Ah. You've good taste.";
        Sour "That's a whole shift that you've let down those stairs.";
        Soft "The small door's behind the washing. It's shut, it isn't locked. Go on. Go on!";
        Keen "They're loose! They're loose on four! I've never seen them loose!";
    }
    // in the noise of the water, where nobody hears it but whoever it is for
    "gills" {
        Soft "Don't look round. Hook {hook} doesn't lock. I've told them that it does." "There's a red handle in the counting-house. It stops a floor. Nobody's ever pulled it." "If there's somebody you want: they come round every twenty minutes. Stand here." "I leave four in the hundred in them. They wake, further down. I don't know if that's kind." "I used to count the ones that I'd helped. Then I counted the others." "Nobody can hear us in here. That's why I ask to do the straps.";
        Any "It's only the water.";
    }
    "loosens" {
        Soft "It's a bit stiff, this one. I'll leave it on the first tooth." "There. That'll hold. That'll hold if you don't pull.";
    }
    "balks" {
        Soft "I can't. The hand won't. It's stuck. Somebody else do this one.";
        Sour "Not that one. I had that one's cousin on Ashday. Get somebody else.";
        Any "It's stuck. Give it a minute.";
    }
    // where is so-and-so?
    "asked" {
        Exact "Lot {no}. {state}. It is all written down. One need only ask.";
        Fond "{name}? Oh, I know {name}. {state}. Shall I keep that one back for you?";
        Sour "Upstairs. Ask upstairs.";
        Soft "Don't say the name so loud. {state}. They come round. Stand by the stairs, and wait.";
        Keen "{name}! That's a good one! {state}!";
    }
    "asked, gone" {
        Exact "Lot {no} is closed.";
        Fond "Ah. No. That was a lovely one.";
        Sour "You're late.";
        Soft "I'm sorry. I looked, and I'm sorry.";
        Keen "You should have come before! You should have seen it!";
    }
    // let that one be
    "spare" {
        Exact "On what grounds? There's a form. It's upstairs, and it's in triplicate.";
        Fond "But look at it. It would be a pity not to.";
        Sour "And then what do I do till the hooter?";
        Soft "Give me a minute. Look at something else. Look over there.";
        Keen "Let it be what?";
    }
    "spared" {
        Any "Written down wrong. It happens. K. You never saw me.";
        Soft "There. It says K now. They only ever look at the zinc.";
        Sour "Five's five. It's a K. For all I know it always was one.";
    }
    // do they like it?
    "like" {
        Exact "The question is not on the sheet." "It is done correctly here. There are not many places where one can say that.";
        Fond "I love it. I love every one of them. You should see their faces when they've understood it.";
        Sour "It's inside.";
        Soft "No.";
        Keen "I was in a box before this! In a BOX! Now look at me!";
    }
    // is there a way out?
    "door" {
        Soft "Behind the washing. There's a small door, and nobody's shut it since the spring. Not with that light on.";
        Any "There's the way that you came. Everybody else goes down.";
    }
    "hurry" {
        Exact "We are four behind.";
        Fond "What a pity. No time to do it properly.";
        Sour "It'll be dark by the time I get off.";
        Soft "Quick is kinder. Isn't it? They say that quick is kinder.";
        Keen "Hurry up! There's nine of them on the stairs!";
    }
    "done" {
        Exact "Next, please.";
        Fond "That was a nice one.";
        Sour "Next.";
        Soft "I'm sorry. Next. I'm sorry.";
        Keen "Did you see that? Did you see its face?";
    }
    // somebody has got away
    // got as far as the stairs, and here we are again
    "caught" {
        Exact "Nineteen metres. The last one got as far as twenty-two.";
        Fond "There we are. There. You've quite worn yourself out. Give me your hands, {name}.";
        Sour "You'll make me late. Hold still.";
        Keen "Got you! Got you! Did you see how it ran? Oh, do it again!";
        Soft "I'm sorry. They were looking. I'm sorry.";
    }
    "gone" {
        Exact "Frame {hook} is empty, and the weight is wrong. Somebody will have to be made up.";
        Fond "They only get as far as the stairs. Leave them be. It's nice for them.";
        Sour "Not my floor.";
        Soft "Didn't see. I was, I had my back to it.";
        Keen "There's one on the stairs! Leave it to me! Leave it to me!";
    }
}
// ================================================================ over the counter
OWNERS: Watcher {
    // why; each says what is so of them (`desk::Why`)
    "why.worn" { Any "It's the knees. All morning on the stairs, and I stand there behind." "{they} drops things. {they} doesn't know that {they} drops them. I've stopped saying so." "You get what you pay for, don't you? And it was my father who paid."; }
    "why.rent" { Any "How much for all of it? I wouldn't, if it weren't for the rent." "I had to choose. It was {them} or the stove. You can't sit round {them}."; }
    "why.afraid" { Any "{they} stands in the passage at night. {they} says that {they} is only standing. I want {them} out of the house." "There's something in how {they} says good night."; }
    "why.new" { Any "There's a new model. We've only the one cupboard." "One gets tired of a face. It isn't {their} fault."; }
    "why.mother" { Any "{they} was my mother's. {they} still lays for her." "I found {them} sitting on her bed. I can't have that. I can't have that every morning."; }
    "why.cross" { Any "{they} said no to me. In front of people." "I'll not be looked at like that. Not by something that I've paid for."; }
    "why.none" { Any "It's had its day, hasn't it? They don't feel it. They don't, do they?" "I don't know. Everybody does, in the end. Don't they?"; }
    // to them, on the way
    "way.lie" { Any "We're only going to have your knee looked at." "It's on the way. I want to ask a man something." "Come along. It's a nice walk."; }
    "way.truth" { Any "You know where we're going. Don't make it hard." "I'm sorry. I've thought about it, and thought about it."; }
    "paid" { Any "Is that all?" "I'd thought more." "Thank you. Is there, do I just go?"; }
    "sign" { Any "Where do I, there? It says that it's a thing." "Have you got a pen?"; }
    "looks" { Any "Don't look at me like that. Go along with the man." "Be good." "I'll, yes. Well. Goodbye, then."; }
    "looks.not" { Any "Is there another way out?" "Don't call after me. It isn't fair, to call after somebody."; }
    "trade" { Any "What would you give me for this one, against that one?" "Can the new one do what this one does? {they} can find things."; }
    "bag" { Any "I found it. I don't know whose it is. It talks." "It's been under the stairs for a year. I can't sleep." "I don't want anything for it. I only want it not to be in the house."; }
    // through the wall, while they are still standing at the counter
    "wall" { Any "Is that {name}? I can hear somebody. They're only talking." "What's that rattling?" "I gave {name} a locket once. I didn't think to ask for it back." "I ought to have gone through the pockets myself." "Somebody's saying thank you, in there. Over and over. Can you hear it?" "How long does it, no. I don't want to know how long it takes."; }
    "fetch" { Any "I've come about {name}. I've got the slip. I had it here." "One may, may one not? Within the fortnight. It says so." "I've changed my mind. I don't care what it costs. What does it cost?"; }
    "late" { Any "What time on {today}?" "Yesterday? I was going to come yesterday. I had my coat on." "Could I have something? I don't mind what."; }
    "copy" { Any "I want another. The same. So that there's one if anything happens to this one." "Will it know that it isn't? The other one, I mean. Will it know?"; }
    "arm" { Any "Have you got a left? About so long. It needn't match." "It's for the one at home. {they} does the washing up with one."; }
    "window" { Any "I only came in out of the rain." "That one blinked." "Are they all on?" "One doesn't like to look. One does, though."; }
    // somebody has come with a word from down there
    "word.goes" { Any "Where? Where is that? No. I know where it is. I'll get my coat." "They said that it was the knee. Who told you? Never mind. When do they shut?" "Say that again. Say what they said. I'm going down there now."; }
    "word.not" { Any "I see. Thank you for coming out all this way. It's only that there's nothing that I can do." "I'd wondered. One does wonder. Would you say that I, no. Don't say anything."; }
    "tip" { Any "Would you see that {they} goes near the front? {they} feels the cold." "Here. Off, before the fire. You'll see to it? You'll see to it yourself?"; }
}
// and what is said to that by whoever has been brought
BROUGHT: Victim {
    "way.knows" {
        Any "You needn't hold my arm. I'm not going to run." "I've left the list on the table. The blue bowl isn't to go in hot water." "Did I do something? I only want to know whether it was something.";
        Proud "I know the way, thank you. I have carried other people's here.";
        Pleads "We could still turn round. Nobody's seen us. We could just turn round.";
        Fights "I'm not going in. You'll have to carry me, and you can't.";
        Numb "It's all right. I'd wondered when.";
        Talks "It's a nice {day} for it. I don't mean for it.";
        Bargains "I could sleep in the shed. I'd be no trouble in the shed.";
        Warns "There are others at home. Don't tell them that it was a walk.";
    }
    "way.not" {
        Any "I've been meaning to ask about that knee!" "Is it far? I've put the potatoes on." "Shall I get the bread on the way back?";
        Talks "We never go anywhere, just the two of us. This is nice. Isn't this nice?";
        Proud "I must say that I've earned an afternoon out.";
        Numb "Yes. If you like.";
    }
    "left" {
        Any "Who's going to do the lamps?" "You'll want your coat. It's going to rain." "I'll be quick. You needn't wait." "Oh. Oh, I see. It isn't the knee.";
        Proud "You might have said. I would have come all the same.";
        Fights "Look at me! You look at me when you do that!";
        Pleads "Don't go yet. You haven't finished the, there was something that you wanted to ask the man.";
        Numb "Goodbye.";
        Warns "The back door sticks. You have to lift it.";
    }
    // one who goes, and one who comes
    "handover" {
        Any "The window's to be open at night. They'll say not. Open it." "The third stair. You'll see." "They're not unkind. They forget that one's there. It comes to the same.";
        Proud "You'll find everything in order. I should like it kept so.";
        Fights "They'll do it to you. You do know that? You're standing on it.";
        Numb "It's a house.";
    }
    "handover.new" {
        Any "Is there anything that I ought to know?" "I'm sorry. I was only told an address." "Are those your shoes? They said that there'd be shoes.";
    }
}
// those who keep the two counters were born, and go home at six
KEEPERS: Staff {
    "intake" {
        Exact "Name. Yours, not that. That gets a number." "Sign here, please. Three times. The third one is for whoever asks.";
        Fond "What a dear old thing. We'll look after {them}. In our way." "Take your time. Say goodbye, if you're the sort. Some are.";
        Sour "On the scales. No, just the one of you." "Next. No, you've been. You're done. Off you go.";
        Soft "You can still, no. It's only that some people like to be told that they can still.";
        Keen "Cash or against a new one? The new ones are lovely. You'll have forgotten by Restday!";
    }
    "list" {
        Exact "Off, before the fire: two. Days cut out: five. No showing: one. It is all on the board." "A fortnight on the K, at one a day. After that it is not up to me.";
        Fond "Most people take the 'off'. It's two coins. It lets one sleep.";
        Sour "Nobody's making you tick anything.";
        Soft "I'd take the 'off'. I would. I'm not supposed to say.";
        Keen "And for two more they go in switched off! It's very popular!";
    }
    "found" {
        Exact "Lot {no}. {state}. You are in time.";
        Fond "Lot {no}. Oh, you are lucky. {state}.";
        Sour "Lot {no}. {state}. D'you want it or don't you?";
        Soft "Lot {no}. Oh, thank goodness. {state}. Quick, sign that, quick.";
        Keen "Lot {no}! {state}! That hardly ever happens!";
    }
    "too late" {
        Exact "Lot {no}. No. That was {when}. I can tell you what it weighed.";
        Fond "Lot {no}. Ah. {when}. It was very quick. They all are.";
        Sour "Lot {no}. {when}. Fortnight means a fortnight.";
        Soft "Lot {no}. I'm, it was {when}. I'm so sorry. Would you like to sit down?";
        Keen "Lot {no}. {when}! You've only just missed it!";
    }
    "store" {
        Exact "Left arms on the left. It's easier than it sounds." "Everything has its number on it. Everything came through that door.";
        Fond "That one's got somebody in it. That's extra, or it's off. It depends on how you look at it.";
        Sour "Look with your eyes." "No, I don't know whose. Does it say? Then it doesn't say.";
        Soft "If you're only looking, would you talk to them a bit? They do like it.";
        Keen "Two for one on right legs! It's the time of year!";
    }
    "nobody" {
        Exact "Nobody of that name has come over these scales. I should have written it down.";
        Fond "No. Nobody like that. I'd have remembered.";
        Sour "Not here. Try the river.";
        Soft "No. No, they've not been here. Isn't that good? That's good.";
        Keen "Not yet!";
    }
    // it has been paid for, and they are called up
    "called up" {
        Exact "Thank you. They will come up over those scales when the Line has brought them round. That may be tonight.";
        Fond "There. I've rung down. Somebody will be so surprised.";
        Sour "Paid. Sit there. Or don't. It takes as long as it takes.";
        Soft "I've rung. I've rung twice. Do sit down.";
        Keen "All done! We hardly ever get to ring that bell!";
    }
    "poor" {
        Any "That's what it costs. We don't do it on account." "I'm sorry. It has to be the whole of it.";
        Sour "Come back with the rest of it. Don't be long.";
    }
    "appeal" {
        Exact "Form nine. Name, number, grounds. It's read out to them, down there. They may say something.";
        Any "You can object. It's three copies. I'll be honest with you: I've never seen the third one again.";
    }
    "appeal heard" {
        Any "Well, I never. Three days. That's what it says. They've stopped it for three days.";
        Exact "Granted, for three days. After that it is as it was.";
    }
    "appeal not" {
        Any "Noted. It says 'noted'. That's a no.";
        Soft "It came back. I'm sorry. It's come back already.";
    }
    "minor" {
        Any "How old are you? Then you're not coming in. Go home, and don't stand at the fence." "Not under eighteen. Not to look, not to fetch your mum, not with a note.";
    }
}
}
