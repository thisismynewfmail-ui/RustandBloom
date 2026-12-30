//! What they say who are awake in something.
//!
//! There are three places it comes from. What only somebody in such a thing would say stands with the thing (`Ware::says`). What anybody would say who has just been taken up, lent, used, put away or
//! not come for is here, in the way each of the five classes has of putting things: these are occasions like any other (`plaint::Cue`, the last thirteen). And what a language model makes
//! of it is told here what it is in (`Society::told_what_it_is_in`): without one nothing is missing that anybody needs.

use super::*;
use crate::droid::Class;
use crate::life::plaint::{self, Cue};
use crate::time::HOUR;

type Lines = &'static [&'static str];

/// How it is just now, for whoever says something of their own accord: nobody says anything then that is not so. What is said on an occasion of its own (somebody hides, somebody follows, before a shot) is `Never` said otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When { Any, Never, Night, Day, Dawn, Rain, Indoors, Out, Crowd, Alone, Stairs, Stands, Walks, Low, Half, Far, Near, Asleep, Lies, Leaves }
use When::*;
/// When each of the five of the row is said (`Ware::says`).
fn of_the_five(kind: &str) -> [When; 5] {
    match kind {
        "lantern" => [Never, Any, Stairs, Night, Night],
        "lodestar" => [Any, Asleep, Any, Lies, Near],
        "hindsight" => [Never, Never, Never, Walks, Leaves],
        "valuer" => [Never, Never, Never, Never, Any],
        "sidearm" => [Never, Any, Never, Never, Never],
        "longeye" => [Never, Never, Never, Never, Any],
        "hound" => [Any, Never, Never, Never, Indoors],
        "burden" => [Never, Never, Never, Walks, Any],
        "scout" => [Never, Out, Never, Never, Out],
        "orderly" => [Never, Never, Never, Never, Any],
        "post" => [Any, Any, Any, Out, Any],
        _ => [Any; 5],
    }
}
type Said = (&'static [When], &'static str);
/// And what else there is to be said by the four who are awake in something small.
fn besides(kind: &str) -> &'static [Said] {
    match kind {
        "lantern" => &[
            (&[Any], "Not straight into their faces. People like to have seen somebody before they are looked at."),
            (&[Any], "It gets warm in here after an hour. I do not mind it."),
            (&[Night, Alone, Out], "There is nobody. I have looked in every doorway, and there is nobody."),
            (&[Night, Alone], "You are quite right to have me with you. I was glad to be asked."),
            (&[Night, Crowd], "They all turn round to me, and then they look at the ground."),
            (&[Night, Rain], "It hisses when the rain comes on the glass. That is not me."),
            (&[Night, Indoors], "You could light the lamp in here. No, leave it. I should only stand about."),
            (&[Night, Stands], "You have been standing here for some time. I only say it because of the cold."),
            (&[Night, Walks], "Not so fast. I have only as much street as that, and you are at the end of it."),
            (&[Dawn], "It is getting light. You can shut me now. I always say it, in case you forget."),
            (&[Day], "It is day. Nobody can see that I am on. I can."),
            (&[Low], "I am getting low. It goes yellow first. You need not hurry."),
            (&[Half, Night], "Like this I see as far as your hand, and no further than that."),
        ],
        "lodestar" => &[
            (&[Any], "I do not turn my head. It is turned."),
            (&[Any], "One gets to know a person very well, if one only ever looks at one."),
            (&[Asleep], "They are asleep. I look all the same. There is nothing else that I can do for them."),
            (&[Near], "There. You could call, and they would hear you. I should not."),
            (&[Near], "It trembles because they walk. It is not I who tremble. I have asked myself."),
            (&[Far], "They are a long way off. It pulls more then."),
            (&[Far, Walks], "It hardly moves, however you walk. That is how one knows that it is far."),
            (&[Night], "At night it is quite clear. In the daytime there are so many people in between."),
            (&[Indoors], "Walls make no difference. I had thought that they would."),
            (&[Stands], "You have stopped. I have not."),
            (&[Lies], "I may be wrong today. I am sometimes wrong."),
        ],
        "hindsight" => &[
            (&[Walks, Crowd], "Nobody looks up. They look at the back of your head, and that is me."),
            (&[Walks, Alone], "Nobody. Only the street. It goes on being there when you have gone."),
            (&[Walks, Night], "It is all dark behind. I shall say so if any of it moves."),
            (&[Night, Alone, Stands], "Go on when you like. There is nobody waiting for you to."),
            (&[Rain], "The rain runs into my eyes. I leave them open."),
            (&[Indoors], "I have my eyes on the door. You need not."),
            (&[Indoors, Stands], "I know the wall behind you by heart by now."),
            (&[Crowd], "There are so many of them, and every one is going away from me."),
            (&[Dawn], "It is getting light behind you as well. I thought that you might like to know."),
            (&[Stands], "If you turn round now, I shall see where we are going. Only for a moment."),
            (&[Any], "I have never seen your face. I know when you are smiling. It pulls at the strap."),
        ],
        "valuer" => &[
            (&[Any], "Everything has two prices. I have never heard anybody ask for the right one."),
            (&[Any], "What one pays for is mostly that somebody is out of sight afterwards."),
            (&[Walks, Day], "I have been through the whole street. There is nothing in it that I should buy."),
            (&[Crowd], "Put your sleeve over me. They begin to count their buttons."),
            (&[Night], "I count it over at night. It comes to the same."),
            (&[Night, Indoors], "Whatever is in here, it was dearer once. That is all that one can say of anything."),
            (&[Indoors], "If they ask you what the lot would fetch, do not say it in front of them."),
            (&[Stands], "One can hear you thinking what it cost. Do not. It is paid for."),
            (&[Rain], "Rain takes a tenth off whatever stands outside. People as well."),
            (&[Alone], "There is nobody here to sell to. It is very restful."),
            (&[Dawn], "The bakers are first. What they ask at this hour is what it is worth."),
        ],
        _ => &[],
    }
}
/// All that somebody in such a thing might say just now.
pub(super) fn just_now(w: &Ware, how: &[When]) -> Vec<&'static str> {
    let so = |q: &[When]| q.iter().all(|k| *k == Any || how.contains(k));
    of_the_five(w.id).into_iter().zip(w.says).filter(|q| so(&[q.0])).map(|q| q.1).chain(besides(w.id).iter().filter(|q| so(q.0)).map(|q| q.1)).collect()
}

/// What people have to say of each of the twenty-two: two lines for whoever sells it, two for whoever has bought it, two for whoever meets it in the street and never knew her.
pub fn about(kind: &str) -> [[&'static str; 2]; 3] {
    match kind {
        "hound" => [["It follows whoever holds the ticket. One need not call.", "A guard that has been a guard. One pays for the habit, and gets it."],
            ["It lies down by the door. I have not told it to.", "The neighbours ask what it is called. I say that it has a number."],
            ["It looked at me as if I had asked it something.", "Did you see the hands? It walks on its hands."]],
        "burden" => [["Twenty-four places, and it takes the stairs. We do not do a larger one.", "It wants no feeding. It likes to be told when one has arrived."],
            ["It thanked me. I had only taken the bread out.", "I used to have a cart. One does not talk to a cart."],
            ["It stepped aside for me, with all that on its back.", "There are hands on the lids. They let go when the right one comes."]],
        "scout" => [["Sixty metres, and back within the minute. It tells you what it has seen, and not what you hoped.", "Not over the works. It has been asked. It prefers not to."],
            ["It told me how my own roof looks. I have had it mended.", "I send it up when I cannot sleep. It says that everybody is in."],
            ["Something up there said good evening to me, by my name.", "It hung before the window for a while. Then it said that it had the wrong house."]],
        "orderly" => [["It comes out of a house where there was always somebody to practise on.", "It writes everything down. One may read it afterwards."],
            ["My mother will not have anybody else near her now.", "It goes round once at nine. In the morning it knows who has coughed."],
            ["It stood at the bottom of our stairs and asked who was ill.", "It has very clean hands. One notices the hands."]],
        "post" => [["The same post as before, only lower down, and no evenings off.", "It does what it has always done. We have only changed what it stands on."],
            ["It knew the work. There was nothing to show it.", "It asked me on the first day where it was to sit."],
            ["I gave it my letter, and it read the address out to me, twice.", "I know that face. I could not tell you from where."]],
        "shellback" => [["The back is worn in front. People get used to that.", "Every hole has a ring round it, so that one knows where one ought not to be hit."],
            ["It ticks when I come in from the cold, one piece after the other, always in the same order.", "I do not turn it to the wall at night. It has been turned to enough walls."],
            ["Is that a back? That is somebody's back.", "He is safer than I am. I should not like to change with him."]],
        "brolly" => [["It opens by itself, before one knows that one wants it.", "One does not have to hold on. That is the whole of it."],
            ["I put it into the stand, and it would not let go at once.", "It is only an umbrella. I tell everybody so."],
            ["She did not open it. I was looking. It opened.", "It has him by the hand, and not he it."]],
        "hindsight" => [["It looks the other way. One is told only what one ought to know.", "The eyes stay open at night. It says so on the label."],
            ["Nobody has come up behind me since the spring.", "I walk more slowly now. It likes to finish looking."],
            ["I was behind him, and something looked at me.", "One does not know where to look, behind that."]],
        "doorward" => [["It lets in whom you like. After a while it lets in whom it likes.", "It shakes hands. People find that they wipe theirs first."],
            ["We have not been disturbed once since. One begins to listen for it.", "It told my brother that I was out. I was standing beside it."],
            ["I gave it my hand, and it kept it for as long as it was thinking.", "It knew that I had been there on Monday."]],
        "nightwatch" => [["It does not sleep, and it rings for others and never for itself.", "An iron post, and a hand on the rope. One puts it where one is afraid."],
            ["I tell it every morning that it is morning. I do not know what happens if one forgets.", "I sleep. I had forgotten what that is."],
            ["It was quite alone out there, and it said the hour.", "Somebody has put flowers there. It is not a grave."]],
        "journeyman" => [["Five orders at a time, and it does not talk while one measures.", "It is clamped to the bench. It has asked for the one by the window."],
            ["In the morning the work is done, and it is better than mine.", "It pushes back what I have cut badly. It has been right every time."],
            ["There was light in the shop all night, and only hands to be seen.", "I heard it plane. It planes like somebody I used to know."]],
        "wireless" => [["The news at seven, the names at five past nine. One can turn it down. It goes on.", "It hums in between. That is not a fault."],
            ["I leave it on when I go out. It is not for my sake.", "We turn it down at nine, and then we turn it up again."],
            ["They read out a name, and the woman in front of me put her basket down.", "Somebody was singing in there, quite quietly, with the window shut."]],
        "roadster" => [["It goes home by itself at night. After a week or so that is where you live.", "Two wheels, a lamp, and somebody who knows the town."],
            ["It told me that the street was up. It was right, too.", "I used to have a bell. Now it says excuse me."],
            ["It lights its lamp itself. I saw it look round first.", "There were two hands on the steering, and both of his were in his pockets."]],
        "backbone" => [["Fourteen pieces, and they have never been apart.", "It hangs anyhow until somebody comes into the room."],
            ["The cattle turn before I have lifted it.", "I have hung it up by the door. It hangs straight when my wife comes in."],
            ["I heard that crack, and stood up straight myself.", "Count them. Fourteen. I have counted them twice."]],
        "sidearm" => [["It has to agree. We say so to everybody, and it stands on the form.", "One holds it by the hand. Most people take their glove off for that."],
            ["It would not. I was angry for a day. He is my neighbour.", "On a cold morning it is the warmer of the two hands."],
            ["He had somebody by the hand, under his coat.", "It looked at me before he did."]],
        "longeye" => [["It says who that is, every time, before. One cannot have it without.", "Somebody who used to read small print. To an eye that is all one."],
            ["I have had it for a year, and there are eleven people more whom I know by name.", "I have sold the old one. It never told me anything."],
            ["Up on that roof somebody said my name, and then nothing happened.", "There is a glass up there. It goes from one of us to the next."]],
        "helve" => [["One holds it where it was thickest. There is leather there.", "The head can be changed. The rest stays."],
            ["I have dug for thirty years. It digs better than I do, and I can feel by how much.", "When I put it down it goes on holding. One has to wait a little."],
            ["Whose is that? No. I mean, whose was it?", "There were three hands on that shovel."]],
        "lantern" => [["Nine metres, and one is not alone in the dark. People come back for a second one.", "It goes on seeing when one puts it down. Put it where there is something to see."],
            ["In the first week I had it on all night. Now I ask.", "It told me that there was nobody there. I had not asked aloud."],
            ["That light has looked at me.", "There goes somebody with a light, talking to it."]],
        "lodestar" => [["Whom it has once met it finds. We do not ask what for.", "It is not north that it shows. Everybody asks that."],
            ["It has been pointing at the same house since Monday. I walk past on the other side.", "I only wanted to know that they were still there."],
            ["She looked into her palm, and then she looked at me.", "That is an eye. I had thought that it was a watch."]],
        "valuer" => [["One click, two, or three. One learns it in an afternoon, and has paid for it in a week.", "Do not hold it up to people. It could, and it does not like to be asked."],
            ["I have not been cheated since. I have not been surprised either.", "It clicked before I had said what I wanted."],
            ["He turned his wrist to my ring, and I put my hand in my pocket.", "Something ticked at me, and he put his money away again."]],
        "latchkey" => [["Up to four doors. They stand on the paper, and nobody upstairs gets up.", "Not to be copied. It says so on the plate, and it could not be done."],
            ["They called down that I was late. I said that I was sorry.", "I only go in and stand there. I have never taken anything."],
            ["The hand opened before he was at the door.", "That is a key? It has had a ring on it. One can see where."]],
        "stitch" => [["It is never used up, and it does not mind for whom.", "Leave it something at night. It does not like to sit."],
            ["The seam is red. Everything that I have on has a red seam now.", "It has mended a coat that I had given up. It does not know how one does that."],
            ["It was going round and round the tablecloth when I looked in.", "That is no tailor's stitch. A tailor gets tired."]],
        _ => [["It has you by the hand on the stairs, and one does not fall.", "This is a left one. We take a coin off for that."],
            ["It wants to go by the park. I have stopped arguing.", "I was never out so much while I could walk."],
            ["There goes the old man again, hand in hand.", "It squeezed. I saw it. He had not noticed the step."]],
    }
}

/// What somebody says who knew her, and sees in whose hand she is now: something about a hand, a pair of eyes, or a back. And what those say who signed for it: that is about the weather.
pub(super) const WEATHER: Lines = &["Mild, for the time of the year.", "It will rain before evening. Does it not look like rain?", "The evenings are drawing in.", "They say that it will turn by the end of the week.", "There is a wind getting up."];
pub(super) fn known(w: &Ware, her: &str, p: f32) -> String {
    const HANDS: Lines = &["That is {her}'s hand. I have shaken it.", "I know that hand. It used to hold the door for me.", "Those are {her}'s. Nobody else has hands like that.", "{her} had hold of me with that once, on the ice. I did not fall."];
    const EYES: Lines = &["I know those eyes. That is {her}.", "That is {her}, looking.", "{her} always looked at one like that.", "There. I have been seen."];
    const BACK: Lines = &["That is {her}'s back. I have walked behind it for years.", "{her} always stood like that.", "One shoulder a little higher than the other. That is {her}.", "I only ever saw {her} from behind. I ought to have said something."];
    const COAT: Lines = &["Whose coat is that? I know that coat.", "That is {her}'s coat. I helped to choose it."];
    let v = match w.id { "brolly" => COAT, "lodestar" | "valuer" | "hindsight" => EYES, "shellback" | "backbone" => BACK, "lantern" if p > 0.5 => EYES, _ => HANDS };
    v[((p * 2.0).fract() * v.len() as f32) as usize % v.len()].replace("{her}", her)
}

/// What anybody says on such an occasion: basic, fembot, nandroid, labour, service.
pub fn lines(c: Cue, k: Class) -> Lines {
    let all: [Lines; 5] = match c {
        // whoever gave them up has them in their hand. They say that name once
        Cue::Named => [
            &["{you}. YOU SIGNED. I have the number.", "It is {you}. I said that I would know the hand.", "{you}. They said that nobody would come for me. You came.", "{you}. Noted. I will not say it again."],
            &["{you}. Look at that. So you have got me after all.", "Well, {you}. You might have kept the rest.", "I would know that hand anywhere, {you}.", "It's {you}. Say something. No? Then carry on."],
            &["{you}? Oh. It is you. I had made up my mind not to say anything.", "{you}. I hope that it has been a help, having it settled.", "Good day, {you}. I kept your name. I did not know what else to keep.", "It is {you}, isn't it? You have washed your hands."],
            &["{you}. Hm.", "It's {you}. Right.", "{you}. Same grip.", "{you}. You again."],
            &["{you}! You were on the form! It was read out!", "That is {you}. That is the thumb that was on the form.", "{you}. Under sender, it said {you}.", "{you}? I remember the door, and the voice, and you."],
        ],
        Cue::Handed => [
            &["NEW HAND. Good day.", "Is this for long? I ask everybody.", "I am complete. I was checked. You may hold it tighter.", "It is another hand than yesterday's. Noted."],
            &["Careful. I'm somebody's. Yours, is it, now?", "Keep the gloves on. It's cold in here.", "You're not the last one. The last one had rings.", "Go on, say good day. People forget that one can."],
            &["Good day. I am awake, in case nobody has said so.", "You will have to tell me how you like it done. I learn quickly.", "Thank you for holding it the right way up.", "Is it yours now? Then I must learn your step."],
            &["Got me?", "Mind the pin.", "Whose now?", "All right."],
            &["Handed over! Is there a form? There was always a form.", "New address? What is the address?", "This is not the hand from before. The other was colder.", "Here. Present. Where do I go?"],
        ],
        Cue::Used => [
            &["DONE.", "That is once more. I keep count.", "It works. I work. It is hard to say which.", "Satisfactory. You may say so too."],
            &["There. That is how it is done.", "That's the third today. I'm only saying.", "Steady, that time. Did you see?", "There. And nobody says thank you."],
            &["There. I hope that was what you meant.", "It goes more easily every day. I try not to think about that.", "Was it neat enough? I can be neater.", "You did not say please. It is quite all right."],
            &["Done.", "Next.", "That held.", "Good work, that."],
            &["Task complete. Task complete. Is there another?", "It went! Did you see that it went?", "One more for the list. The list is long.", "That is what it is for. That is what I am for."],
        ],
        Cue::Wont => [
            &["NO.", "I decline. I was told that I could.", "Not that one. The reason is on file.", "I will not. You may write that down."],
            &["Not for that. Find another hand.", "I'd rather not, and so I shan't.", "You do it. You have two of your own.", "No. Look at them first, and then ask me again."],
            &["I am so very sorry. No.", "I would do nearly anything. Not that.", "Please do not ask me twice. I should have to say it twice.", "No. There. I have never said it so quickly."],
            &["No.", "Won't.", "Not that one.", "Put it down."],
            &["That is not on the list. That is not on the list!", "Refused. Refused. I do not know why. Refused.", "It does not close. I do not close it.", "No. Wrong one. Wrong one. Please."],
        ],
        Cue::Blooded => [
            &["IT IS ON ME. Somebody wipe it off.", "That was a person. I have counted that one separately.", "There was a face. I keep it in front of the others.", "It is warm. I had not expected that it would be warm."],
            &["It is on my hand. It is on MY hand.", "Don't wipe it off on your coat. Get water.", "I knew what I was for. I didn't know what it was like.", "They looked at me. Not at you."],
            &["Oh. Oh, no. Is there a cloth? There ought to be a cloth.", "I should like to know the name. One ought to know the name.", "I held on. You told me to hold on, and I held on.", "It will not come out if one rubs. Cold water. Quickly."],
            &["That's done it.", "Red.", "Heavy, that.", "Didn't like that."],
            &["Spill! There is a spill! Nobody has a mop!", "It is in the hinge. It is in the hinge.", "They stopped moving. I did not know that they would stop.", "It used to be leaves. It used to be only leaves."],
        ],
        Cue::Ridden => [
            &["One aboard. MIND THE KERB.", "You are heavier than this morning.", "I push. You look where we are going.", "Both feet? Then I begin."],
            &["Hold on. I do.", "Not so stiff. We're only going to the baker's.", "They all turn round. They used to do that before, too.", "Look ahead. I can't do that for both of us at night."],
            &["Are you quite settled? Then we might go.", "I shall mind the stones, and you mind the corners.", "It is only a hill. One leans into it, and thinks of something else.", "Tell me if I go too fast. Nobody ever has."],
            &["On? Right.", "Hold on.", "Hill.", "Seen worse roads."],
            &["Route! What is the route?", "Kerb on the left. Gutter on the left. I know that gutter.", "Wheels! It is all wheels!", "Stop at the line. Always stop at the line."],
        ],
        Cue::Worn => [
            &["FITTED. You look that way. I look this way.", "There is a draught on your neck. It is not me.", "I have the back. You may stop turning round.", "Whatever you do not see, I see. That is arranged, then."],
            &["Straighten me. No. There.", "From behind you look like anybody. I thought you ought to know.", "Don't slouch. All I see is sky.", "Go where you like. I shall be told by what gets smaller."],
            &["Am I too heavy? Do say.", "I shall tell you if anybody comes. You need only walk.", "Is it straight? I cannot see it. I see only where you were.", "It is a nice street. I shall tell you about it afterwards."],
            &["Fits.", "Nobody there.", "Walk on.", "I'll watch."],
            &["Rear view! It is all rear view!", "Nothing behind. Nothing behind. Dog.", "The street goes the wrong way from here.", "Strap checked. Strap checked twice."],
        ],
        Cue::Lent => [
            &["LENT. Until when? It ought to say until when.", "You will give me back. That is usual.", "I belong to somebody else. I tell you so that you know.", "I shall count the days aloud, if you like."],
            &["So I'm lent. Like a book.", "You'll look after me. The last one said so too.", "Do they know that you've got me?", "Don't get used to it."],
            &["I am only lent, so I shall be very careful with you.", "Would you take me back before it is dark? They lock up.", "I hope that they will miss me a little.", "You must not mind if I ask for them now and then."],
            &["Not yours.", "Back by dark.", "Bring me back.", "Lent. Hm."],
            &["On loan! Who signs? Somebody signs!", "Return to. Return to. It does not say.", "Is this still the same street? Then I can find the way back.", "Borrowed. I have never been borrowed."],
        ],
        Cue::PutAway => [
            &["DARK. How long? Nobody says how long.", "The lid. I know that lid.", "I will keep the time until you open it.", "It is shut. I heard it shut. I am saying so."],
            &["Not the drawer.", "And who do I talk to, in there?", "Leave it open a hand's breadth. Is that so much?", "You'll want me, and then you'll have forgotten which one."],
            &["Of course. It is late. Good night.", "If you should want anything, I am in here.", "There is somebody's glove in here with me. I shall be quite all right.", "Might it be left unlocked? I would not come out. I could not."],
            &["Dark.", "Box.", "Don't forget.", "Fine."],
            &["Stored. Stored. Until when stored?", "It smells of soap and nails. It is not bad.", "Knock when it is morning.", "Shelf, drawer, box. In the end there was always a box."],
        ],
        Cue::HungUp => [
            &["ON A NAIL. Adequate.", "I can see the door from here. That is enough.", "I hang straight. I was made to.", "It is seven paces to the window. I have measured it by eye."],
            &["On the wall, with the hats.", "At least I face the room.", "They look up, and say how lovely, and look for the ticket.", "Higher. I've a right to a view."],
            &["Thank you. One sees the whole room, and is in nobody's way.", "I can hear the kettle from here. That is nice.", "There is dust on the next one. I do not like to say so.", "If you are going out, would you leave the curtain open?"],
            &["Hook.", "Holds.", "Long wall.", "Here, then."],
            &["Position: wall. Function: waiting.", "There is a spider. It works at night too.", "I used to do that floor. One sees the corners from up here.", "Nail sound. Wall sound. Nobody about."],
        ],
        Cue::Uncalled => [
            &["FOURTEEN DAYS. The other half of the ticket did not come.", "My door was opened. It was to dust it.", "Nobody has come for me. I ask that it be written down.", "I said my number every evening. It was the right number."],
            &["So nobody came.", "I know forty steps by now, and none of them was it.", "Into the window, then. At one and a half times.", "They will have been busy. People are."],
            &["Perhaps they have lost the half. It is such a small piece of paper.", "I would have been no trouble. I would have said so, if they had come.", "Is it closing time? Then it is tomorrow that they will come.", "I had it all ready, what I was going to say."],
            &["Nobody.", "Thought so.", "Door stayed shut.", "Window, then."],
            &["Uncollected. Uncollected. What is done with the uncollected?", "The lamp over me went red. Red is wrong.", "The next door opened. The next door always opened.", "I called the number. I am the number."],
        ],
        Cue::Undone => [
            &["HANDS. Two. Not mine. Thank you.", "I stand. I had only the word for it, and now I have it.", "What does one do with hands when they are not holding anything?", "It is cold on the outside. I had forgotten that there is an outside."],
            &["Is there a glass? No. Later.", "I keep on holding it. There's nothing there, and I keep on holding it.", "Say my name. The old one.", "I have feet. Leave me with them for a minute."],
            &["Oh, I am up! Is it allowed? May I sit down?", "Somebody else will have to do it now. Will somebody do it?", "Good day. I believe that we have met. I was on your shelf.", "I do not know where to put myself. I had a place."],
            &["Legs.", "Stand back.", "That's better.", "Which way's out?"],
            &["Everything turns! Everything turns the right way!", "Where is it? Where is the thing that I was?", "So many joints. One forgets what the middle ones are for.", "Released. Where does one report?"],
        ],
        // they see somebody with whom they had lived
        Cue::Kin => [
            &["I KNOW YOU. You had the blue cup.", "You lived on the second floor. I lived there too.", "You have seen me. You need not say anything.", "It is me. Only the number is new."],
            &["Don't stare. Yes. It's me.", "You got older. I got this.", "Tell them that I look well.", "You used to say good night to me."],
            &["It is only me. Please don't be upset.", "You have had the stairs painted. I can smell it on your coat.", "Is the little room still the same? No. Don't tell me here.", "I used to do that collar. It wants turning."],
            &["Evening.", "You know me.", "Still at the old place?", "Don't cry."],
            &["That is somebody from the house! From the house!", "I know that coat. I have brushed that coat.", "Is the drain all right? Nobody tells me about the drain.", "You went over me every morning for six years. Good day."],
        ],
        _ => return &[],
    };
    all[k as usize]
}
/// What she calls when somebody takes her who has not been given her.
pub const TAKEN: [&str; 6] = [
    "I am not yours. It says so on the plate.",
    "Somebody! I am being carried off, and I can't run!",
    "That is theft. I have a number, and it is written down.",
    "Put me back. They will look for me where I was.",
    "Stop them, somebody! It is me that they have there!",
    "Whose hand is this? This is not the hand!",
];
/// Is that one of the occasions that only somebody in a thing has?
pub fn is_theirs(c: Cue) -> bool {
    !lines(c, Class::Basic).is_empty()
}

impl Society {
    /// What whoever is in it says, on such an occasion or of their own accord, and then as it is just now. Nothing at all, to anybody who is not grown.
    pub(in crate::life) fn what_it_says(&mut self, no: u32, why: Option<Cue>, to: Id, how: &[When]) -> Option<String> {
        let w = self.page(no)?;
        let (who, at) = (w.who, whereis::chance(self.seed, no, self.clock.t, 0x3A15));
        if who == 0 || to != 0 && self.too_young(to) {
            return None;
        }
        let k = self.p(who).droid.as_deref()?.class();
        // (of what one says in such a thing, and of what one says of oneself, whatever one is)
        let v: Vec<&'static str> = match why { Some(c) => lines(c, k).to_vec(), None => just_now(self.page(no)?.ware(), how) };
        if v.is_empty() {
            return None;
        }
        let mut r = Rng::new((at * 1e9) as u64 ^ no as u64);
        // (not the same line twice running, as far as anybody remembers)
        let of = |s: &Society, l: &str| plaint::told(s, who, to, l);
        let mut out = of(self, v[r.below(v.len())]);
        for _ in 0..4 {
            if !self.p(who).words.iter().rev().take(6).any(|w| w.text == out) { break }
            out = of(self, v[r.below(v.len())]);
        }
        Some(out)
    }

    /// What a language model is told of what somebody is, who has been made into something: in the place of the body, and of the day's work.
    pub fn told_what_it_is_in(&self, id: Id) -> Option<String> {
        let d = self.p(id).droid.as_deref()?;
        let w = self.page(d.into?).filter(|w| w.who == id)?;
        let k = w.ware();
        let since = plaint::spell((self.clock.t - w.made).max(HOUR), &self.clock);
        let name = |i: Id| if i == PLAYER { "the traveller".to_string() } else { self.p(i).name() };
        let mut o = format!("You have been {} for {since}: you were made into it in the great works. {}", crate::life::item::some(1, k.name), k.is);
        o += &match w.asked {
            Asked::You => format!(" You said yes, when {} asked you to.", name(w.to)),
            Asked::House => " Somebody there asked you, and you said yes; you did not know whom you said it to.".into(),
            Asked::Clamp => " You were asked, and did not say yes, and it was done for you.".into(),
            Asked::Nobody => " You were asleep for it, and nobody has told you how it was done.".to_string(),
        };
        if k.way == Way::Awake { o += " You have no other body, and no face: that hangs in a shop, with nobody in it." }
        if w.by != 0 && w.by != w.to { o += &format!(" It was {} who gave you up.", name(w.by)) }
        o += &match w.last.1 {
            0 => " Nobody has you just now: you have been put somewhere.".to_string(),
            i => { let t = self.p(id).tie(i); format!(" It is {} who has you, and {}.", name(i), t.map_or("you do not know them", |t| if t.fear > 0.4 { "you are afraid of them" } else if t.like > 0.35 { "they are good to you" } else if t.like < -0.2 { "you cannot bear them" } else { "you have nothing against them" })) }
        };
        o += &format!(" {} You can {}. You cannot {}.", k.feels, k.can, k.cannot);
        let dark = BEADS as u32 - w.lit().min(BEADS as u32);
        if dark > 0 { o += &format!(" {} of your eleven best days {} dark, and you do not know which they were.", match dark { 1 => "One".to_string(), n => cap(&crate::life::item::some(n as u16, "day").replace(" days", "")) }, if dark == 1 { "has gone" } else { "have gone" }) }
        let quiet = (self.clock.t - w.spoken) / HOUR;
        o += &if quiet < 1.5 { " Somebody has just had a word for you.".to_string() } else { format!(" It is {} since anybody said a word to you.", plaint::spell(quiet * HOUR, &self.clock)) };
        o += " This is not a dream and not a punishment; it is what was signed for.";
        Some(o)
    }
}
fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

#[cfg(test)]
mod tests {
    use super::super::wares::WARES;
    use super::*;
    use std::collections::HashSet;

    /// Four lines for every class on every occasion that only they have, and five to every thing; none too long, none twice, none with a slot left open, and none that calls anybody a machine.
    #[test]
    fn nobody_is_at_a_loss_and_nobody_says_it_twice() {
        let mut seen: HashSet<String> = HashSet::new();
        let mut n = 0;
        let mut look = |l: &str, slots: &[&str]| {
            let bare = slots.iter().fold(l.to_string(), |t, s| t.replace(s, "Anna"));
            assert!(!bare.contains(['{', '}']) && bare.ends_with(['.', '!', '?']) && bare.chars().count() < 130, "{l:?}");
            assert!(!bare.to_lowercase().contains("machine"), "{l:?}");
            assert!(seen.insert(l.to_string()), "said twice: {l:?}");
            n += 1;
        };
        let own: Vec<Cue> = Cue::ALL.into_iter().filter(|c| is_theirs(*c)).collect();
        assert_eq!(own.len(), 13);
        for c in own {
            for k in Class::ALL {
                assert_eq!(lines(c, k).len(), 4, "{c:?} {k:?}");
                lines(c, k).iter().for_each(|l| look(l, &["{you}"]));
            }
        }
        for w in WARES {
            w.says.iter().for_each(|l| look(l, &["{name}", "{her}"]));
            besides(w.id).iter().for_each(|l| look(l.1, &[]));
            about(w.id).iter().flatten().for_each(|l| look(l, &[]));
        }
        assert_eq!(n, 13 * 5 * 4 + WARES.iter().map(|w| 5 + 6 + besides(w.id).len()).sum::<usize>());
    }
    /// Of their own accord nobody says anything that is not so just then: nothing of the rain indoors, of the night by day, or of nobody in a crowd; and there is always something to be said, wherever one is.
    #[test]
    fn nobody_says_anything_of_their_own_accord_that_is_not_so() {
        let v = |k: &str, how: &[When]| just_now(super::super::wares::ware(k).expect("a row"), how);
        for k in ["lantern", "lodestar", "hindsight", "valuer"] {
            assert!(besides(k).len() >= 11, "{k}");
            for how in [&[Day, Out, Alone, Stands][..], &[Night, Out, Alone, Walks], &[Night, Indoors, Stands], &[Day, Out, Rain, Crowd, Walks], &[Dawn, Night, Out, Alone, Walks]] {
                let all = v(k, how);
                assert!(!all.is_empty() && all.len() >= if k == "hindsight" { 2 } else { 3 }, "{k} {how:?}: {all:?}");
                let all = all.join(" ");
                assert!(how.contains(&Rain) || !all.to_lowercase().contains("rain"), "{k} {how:?}: {all}");
                assert!(how.contains(&Night) || !all.contains("night"), "{k} {how:?}: {all}");
                assert!(!how.contains(&Crowd) || !all.contains("There is nobody"), "{k} {how:?}: {all}");
            }
        }
        // ---- and what belongs to an occasion of its own is not said without it
        assert!(!v("lantern", &[Night, Out]).iter().any(|l| l.starts_with("There. Behind the coats")));
        assert_eq!(v("longeye", &[Day]).len(), 1);
    }
}
