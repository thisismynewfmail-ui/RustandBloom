//! The words for `pen.rs`: how each people begins a letter and ends one, what one writes to whom and why, what is cut in
//! stone, pasted on walls, scratched into them, and drawn by somebody of five. `[a|b]` is one or the other, and what is in
//! `{braces}` is filled in with what is so (`civ/phrase.rs`).

use crate::civ::style::*;
use crate::civ::telling::Lines;
use crate::civ::ward::Quarter;

// ------------------------------------------------------------- letters

/// How a letter begins. `{to}` `{season}`
pub fn dear(c: u8) -> Lines {
    match c {
        HEARTH => &["Dear {to},", "My dear {to},", "{to}, love,", "Dear {to}, and all at your table,"],
        CROWN => &["My dear {to},", "Most honoured {to},", "{to}, my friend, if I may,", "To {to}, by a hand I trust,"],
        METRO => &["{to},", "Hi {to},", "{to}, quick one.", "Dear {to} (you're not in trouble),"],
        KURO => &["{to}.", "To {to}, nobody else.", "{to}, you didn't get this from me.", "Read it once, {to}."],
        GRAU => &["{to}.", "Honoured {to},", "To {to}, to be opened sitting down.", "{to}, in good health as I trust,"],
        YUKI => &["To {to}, while the {season} is new,", "To {to}, with a bow,", "{to}, forgive the paper,", "To {to}, in this season of {season},"],
        DEEP => &["{to}, you old mole,", "Oi, {to},", "To {to}, up top or wherever this finds you,", "{to}, get somebody to read you this,"],
        SALT => &["Ahoy, {to},", "{to}, you gull,", "To {to}, ashore,", "My dear {to}, dry as you are,"],
        OSSU => &["To {to}, peace on the house,", "{to}, child of a good wall,", "To {to}, may this find you in the shade,", "Honoured {to}, and those in the wall behind you,"],
        _ => &["{to},"],
    }
}
/// And ends.
pub fn yours(c: u8) -> Lines {
    match c {
        HEARTH => &["Yours, and the dog sends his best,", "With love from all of us, and the hens,", "Keep warm,", "Your own,"],
        CROWN => &["I remain, until I am somebody else's,", "With every assurance,", "I kiss your hand,", "Yours, with the seal unbroken,"],
        METRO => &["Talk soon,", "Got to run,", "Best (I mean it),", "Love, and call your mother,"],
        KURO => &["Burn this.", "Don't answer on this line.", "Stay dry,", "You know who."],
        GRAU => &["In good order,", "God keep you, since I cannot,", "Upright,", "Until the wall falls,"],
        YUKI => &["The ink is freezing, and so I stop.", "With a bow, from here,", "Quietly,", "It is late, and the lamp has asked me to stop."],
        DEEP => &["Mind your head,", "Yours till the props go,", "Up soon,", "Drink one for me,"],
        SALT => &["Fair wind,", "Yours, high and dry,", "Till the tide,", "Tie it twice,"],
        OSSU => &["May the sun find you well,", "In the shade of the same wall,", "Your jar is kept,", "With both hands,"],
        _ => &["Counted and correct,"],
    }
}
/// Before one has got to the point. `{weekday}` `{season}` `{place}`
pub const OPENING: Lines = &[
    "I have begun this [three|four] times, and [this is the one with the fewest lies in it|the others are in the stove]",
    "You will say that I might have come myself, and [you would be right|it is only the length of a street]",
    "It is {weekday}, and I have [a pen, a table and nobody at it|an hour, and this is what I am doing with it]",
    "I said I would write when there was something to tell. [There is not. I am writing|There is]",
    "Do not read this one aloud. [You know who listens|You always do]",
    "The candle is good for about a page, so I shall [leave out the weather|come to the point, nearly]",
    "[How are you? No, don't tell me, I can guess|Are you eating?]. We are [well enough|as we were], and {place} is where you left it",
    "I dreamed about you, and you were [cross with me|very small, and in my pocket], and so I thought that I had better write",
];
/// What somebody has heard, handed on. `{news}`
pub const HEARSAY: Lines = &[
    "You will have heard, or you will: {news}. [I have it from somebody who was there|I say nothing. I only say it]",
    "What they are saying at the pump is that {news}. [They said the same of us once|I went and looked. It is so]",
    "{news}. There, now you know as much as I do, and [sleep as badly|can tell it better]",
    "I keep coming back to it: {news}. [Everybody else has stopped talking about it, and that is what frightens me|I laughed, at the time]",
];
/// Their own doing. `{news}` begins with a small letter, and "I" is in it
pub const OWN: Lines = &[
    "And {news}. [I would do it again|I have not slept properly since|I tell you so that you hear it from me]",
    "You may as well know that {news}. [It was not how they tell it|I thought I should feel more]",
    "The other thing is that {news}, and I find that I [think of it when I wash|have told nobody but you]",
];
/// How it is with them. By the feeling that is uppermost.
pub fn mood(f: &str) -> Lines {
    match f {
        "joy" => &["I am happy, I think. I [walked into a door|sang on the stairs, and somebody knocked], and did not mind", "Things are going [well|so well that I count them]. Do not tell anybody; it draws them"],
        "sadness" => &["It is a grey sort of week. I [set the table for two and ate standing up|sat on the edge of the bed until the bell went]", "I am all right. That is what I say now, and people [go away|nod]"],
        "grief" => &["I still [hear them on the stairs|cut the loaf in the old place]. People say it gets smaller. It doesn't; one [moves the furniture round it|builds a house round it]"],
        "anger" => &["I am so angry that I have [sharpened every knife in the house|cleaned the whole house, twice], and I will not say with whom. You can guess", "Somebody ought to [pay|answer] for it, and nobody will, and we shall all say good morning"],
        "fear" => &["I [sleep in my boots|count the children twice]. It is nothing. If I do not write next month, [it was not nothing|come and look in the cellar]", "I have moved the bed away from the window. Then I moved it [away from the wall|back, so as to hear better]"],
        "love" => &["There is somebody. I will not write who it is, for I [should write nothing else|have written it eleven times on the back of this and cut it off]"],
        "shame" => &["I did something that I would rather you did not hear of from anybody else, and I find that [I can't write it|the page is not long enough to hide behind]"],
        "boredom" => &["Nothing has happened here since [the pig|you left]. I watched a wall dry on {weekday}. It was [a good wall|the best of the week]"],
        _ => &["I am as you know me, only [older|thinner|with a new hat]", "I get up, I go to it, I come home, I [look at the ceiling|wind the clock]. It isn't a complaint", "One has one's [work|bread and one's bed], and [somebody to nod to in the street|a window with something in it]"],
    }
}
/// What they want of whoever reads it. `{thing}` `{price}` `{place}` `{weekday}`
pub const ASKING: Lines = &[
    "Come and see me when the road is dry. Bring [your own cup|a story]",
    "If there is any {thing} to be had where you are, send some. Here they want {price} for it, and [look at you as if you had stolen it|laugh]",
    "Write back, even if it is only one word. Not [that one|'fine']",
    "If anybody asks, I was at home on {weekday}. You need not say more than that. [Say it soon|Say it as if you were bored]",
    "I keep your [chair|bed|hook in the hall] as it was. There is dust on it, [nobody has sat there|and I leave it]",
    "Do you remember [the summer with the wasps|what we buried]? I think of it, and [it was the best of it|I hope it is still there]",
];
pub const POSTSCRIPT: Lines = &[
    "P.S. [The hens|The children|The neighbours] have started again.",
    "P.S. I counted the pages when I had done, and there is one more than I wrote.",
    "P.S. Whoever brings this has been paid. Do not let them tell you otherwise.",
    "P.S. Forget what I said about the well.",
    "P.S. You have my good scissors.",
    "P.S. There was somebody at the window while I wrote this. It was only me.",
    "P.S. It is true about the smell.",
];

/// Why somebody takes up a pen: what it says when they do. `{to}` `{me}` `{thing}` `{sum}` `{place}` `{inn}` `{hour}` `{weekday}` `{news}` `{what}` `{way}` `{who}` `{near}`
pub mod why {
    use super::Lines;
    /// between grown people only
    pub const LOVE: Lines = &[
        "I have [walked past your door nine times this week|bought three loaves a day since Moonday, and I live alone]. I expect you have noticed. If you have, and would rather not have, [put the lamp in the other window|burn this], and I shall know, and be ordinary again by the spring",
        "When you laughed on {weekday} I had [a tray in my hands|a nail in my mouth], and I have not been the same since. I am not good at saying it. I am [hardly any better at writing it|told that it shows]",
        "I should like to [mend something for you|sit in a room where you are doing something else]. It need not be more than that. It would be more than that",
        "They say one ought not to put such a thing on paper. So: [the weather has been fine|I hope that you are well]. Read it again, {to}, slowly, and [it is all in there|listen to how it is written]",
        "I know what [colour your gloves are in the rain|you hum when you think that nobody is there]. I did not mean to. If you came out on {weekday}, after the bell, I would be by the {inn}, [pretending to look for a coin|being nobody in particular]",
    ];
    pub const DEBT: Lines = &[
        "It is {sum} coins, {to}, and it has been {sum} coins since [before the frost|you had that hat]. I do not say anything. I only mention that [I walk past your house every morning, and so do my dogs|I have written it on the wall where I shave]",
        "You said {weekday}. There have been [three|nine] of them. I have the paper with your name on it, and it has begun to [curl|look at me]. {sum} coins, or [come and tell me why, to my face|the goat]",
        "I would not ask if I did not need it. I need it. {sum} coins. If you have not got it, then say so, and we will [think of something|both be less ashamed]",
        "A friend who owes is [half a friend|a friend with a stone in his shoe]. {sum} coins, {to}. Then we need never speak of it, and could [go back to not speaking of the other thing|have that drink]",
    ];
    pub const INVITE: Lines = &[
        "There will be [a pot on|a fire, and too much of everything], on {weekday}, at {hour}, at {inn}. Come. Bring [nobody you'd have to explain|a chair, if you want to sit]",
        "Come to {inn} on {weekday}, at {hour}. I shall be the one who is [trying to look as if I came every week|already there]. It has been too long, and [I have a thing to tell you|one of us is getting old]",
        "I have been left [a ham|half a barrel], and I cannot get through it by myself. {weekday}, {hour}, {inn}. [If you do not come I shall take it as an answer|Wear something that can be washed]",
    ];
    pub const WARN: Lines = &[
        "Do not go {way}. I have [seen what is there|been, and come back with less than I took]. {news}. I do not care whether you believe it, as long as you [go the long way round|stay in]",
        "To whoever [lives here|reads this]: bolt the shutters, and [do not answer to your name|put the lamp out by nine]. {news}. It was [counting|in no hurry]",
        "{news}. I was asked not to say so. I am [saying so|writing it, which is different]. Keep the children [in|quiet], and if they hum a tune that you did not teach them, come and tell me",
    ];
    pub const CONFESS: Lines = &[
        "It was me. {news}. I have [watched you look for whoever it was|let somebody else be thought of] for as long as I could bear it, and it turns out that that is not very long",
        "You will want to sit down. {news}. I am not asking for anything. I wanted there to be one person who [knew, and need not wonder|could look at me and be right]",
        "I went as far as your door with this, and then to the {temple}, and they said: write it. So: {news}. I will [put right what can be put right|be at home, if you want to shout]",
    ];
    pub const COMPLAIN: Lines = &[
        "To the mayor, or whoever opens these. {what}. This is my [third|ninth] letter. I [keep copies|have begun to number them]. I pay my tithe, and should like to know [what it is spent on|whose pocket it is in]",
        "Sir, or Madam. {what}. It was so in my mother's time, and she wrote to you as well. [Something will have to be done|I shall go on writing], and I am in good health",
        "With respect. {what}. We have talked about it at {inn}, all of us, and there was [one of us who did not agree, and he has been spoken to|a show of hands]. We ask for it to be put right [before the frost|before somebody puts it right himself]",
    ];
    pub const THANKS: Lines = &[
        "You will say that it was nothing. It was not nothing. {news}. I [am not good at owing|do not forget], and if ever you stand [at my door|in the rain], knock",
        "{news}. I have told [everybody|the children], and they want to know [how tall you are|what you eat]. There is a place at the table, and it is [yours|not the ninth chair]",
    ];
    pub const FAREWELL: Lines = &[
        "We have gone to {place}. The key is [where it always was|with the neighbours, who will say they do not have it]. Feed the cat, if it is a cat. {what}, that is why. [Do not come after us|Come and see us when you can]",
        "Gone. Not taken: gone, on our own feet, in daylight, to {place}, so that nobody need [ring anything|go looking]. {what}. The [bread in the oven|coal] is for whoever is first",
    ];
    pub const FOUND: Lines = &[
        "I am not selling this to you; I am giving it, for you were [kind|there when nobody was]. {what}. It is {way} of {place}: {far}. Go [quietly|with somebody who can dig], and if anybody asks, you were [picking mushrooms|lost]",
        "I have drawn it as well as I can with these hands. {what}. From {place} go {way}, {far}, and look for [the leaning tree|the stones that somebody has stood on end; that was me]. I [could not carry it|did not like to stay]",
    ];
    pub const THREAT: Lines = &[
        "We know what you did, and [where you sleep|which window does not shut]. {news}. There are [three|nine] of us. Say good morning tomorrow as if nothing had happened, and we shall see",
        "{to}. Leave the lamp on tonight. It makes it [easier|quicker]. {news}. A friend",
    ];
    pub const CONDOLE: Lines = &[
        "I heard. There is nothing one can say, and [people will say it to you all week|so I have brought soup; the pot is mine, there is no hurry with it]. {who} once [lent me an umbrella|made me laugh in the wrong place], and I have never forgotten it",
        "I am not going to tell you that it was for the best. {who} [ought to be here, and isn't|owed me a song]. When you cannot stand the quiet, come over, and we will [be quiet here|break something]",
    ];
    pub const MISSING: Lines = &[
        "MISSING. {who}, last seen near {place}. [Walks with a limp in wet weather|Will answer to a whistle|Was wearing somebody else's coat]. {news}. Whoever has seen {who}, dead or alive or [numbered|changed], is asked to come to {me}. I will not ask you anything",
        "HAVE YOU SEEN {who}? They say I should stop putting these up. {news}. I do not think so. If you find [a boot|one glove], brown, let me have it. [There is money|All I have]. {me}",
    ];
    /// on the door of a shop with nobody in it
    pub const SHUT: Lines = &[
        "BACK AT {hour}. Do not [lean on the glass|knock; the dog believes you]. {me}",
        "Shut today. {what}. What you owe can be [put through the letter box|thought about]. {me}",
        "Gone [to see about a horse|upstairs; ring twice, and mean it]. Back at {hour}. The [bread|good one] has been put by for whoever it was. {me}",
    ];
    pub const FEUD: Lines = &[
        "To the person at {place}: {what}. I have [measured it|a witness]. If it happens again I shall [sing|return it, over the wall, in the condition in which I found it]. You know who this is, and I know that you know",
    ];
}
/// What there is to complain of, when nobody can find something. By what they went looking for.
pub fn grievance(g: super::mind::Goal) -> &'static str {
    use super::mind::Goal::*;
    match g {
        Eat | Drink => "One can walk this place from end to end with money in one's hand and come home hungry",
        Drinkup | Fun => "There is nothing to do here of an evening but listen to one's own clock, and the young people have begun to listen to it too",
        Heal => "My neighbour set his own leg, with a chair, out of a book, and the book was about horses",
        Shop => "It is half a day's walk for a paper of pins",
        Wash => "It is not for me to say what we smell of, but the horses have moved upwind",
        Worship | Mourn => "There is nowhere to be sorry in this town that is not somebody's kitchen",
        Learn | Play => "The children are teaching one another, and have got as far as dice",
        _ => "What we need is not to be had here, and what is to be had here we do not need",
    }
}

// ------------------------------------------------------------- books

/// By way of a preface. `{author}` `{place}` `{year}`
pub const PREFACE: Lines = &[
    "I was asked to write this, and then I was asked not to. {author}, {place}, {year}",
    "Everything in this book was told to me by somebody who had it from somebody. I have left out only what I believed. {author}, {place}, {year}",
    "To my wife, who said that nobody would read it. It is now {year}, and she may be right. {author}, of {place}",
    "The reader will find [nine|eleven] mistakes in it. I put them there on purpose, to see who is reading. {author}, {place}, {year}",
    "Printed at {place} in the year {year}, in [ninety|two hundred] copies, of which [the damp|the author's sister] has had some. {author}",
    "I began this in good health. {author}, {place}, {year}",
];
pub const COLOPHON: Lines = &[
    "Here the ink changes",
    "The next leaf has been cut out, very neatly, with something sharp",
    "In the margin, in another hand: not so. I was there",
    "In pencil, underneath: who told him?",
    "The rest is an index. There is an entry for 'Reader, the', and it gives this page",
    "Somebody has pressed a flower here, and it has gone on growing",
    "On the last page there is a list of those who have borrowed it. The last name is yours, in somebody else's writing",
    "The end. Under it, a small count of days",
    "A ticket marks the place. It is a ticket to the dentist's, and forty years old",
];
/// A page out of a manual, whatever the trade. `{trade}` `{thing}` `{take}` `{hours}`
pub const LESSON: Lines = &[
    "To make {thing}: take {take}. [Do not hurry it|Have everything within reach before you begin; you will not have a hand free]. It is [done when it looks as if it had always been so|ready a little before you think so]",
    "{thing}. One wants {take}, and [patience, which cannot be bought|good light]. The beginner [makes it twice, once wrongly|cuts first and measures afterwards, and there is his mistake, hanging on the wall]",
    "Of {thing}: {take}, and nothing else, whatever they tell you at the market. [My master put in a hair for luck. I do not|I have ruined nineteen, and could tell you the date of each]",
];
/// Kitchens. `{thing}` `{take}` `{who}` `{kin}` `{place}`
pub const COOKING: Lines = &[
    "{thing}. Take {take}. [Stir it with your back to the door|Let it stand while you say the names of everybody who will eat it]. Then [as hot as it will go|slowly, all afternoon, and do not lift the lid to look; it knows]. Enough for four, or for {who}",
    "{thing}, the way {kin} made it. {take}. The secret is [to begin the day before|butter, and to deny it]. If it comes out [grey|too well], begin again",
    "For {thing} one wants {take}. {who} says that it wants salt. {who} is not to be let near it. [Eat it standing|It is better on the third day, and best left alone on the ninth]",
    "{thing}: {take}. In a bad year leave out [the first of them|everything but the water], and say that it is a [soup|custom]",
];
/// Marginal remarks in a book of accounts. `{who}` `{sum}` `{thing}`
pub const ACCOUNTS: Lines = &[
    "{who}, on the slate: {sum}. Says on Marketday. Said so last Marketday",
    "Short in the till: 1. Again. It is always one",
    "To the boy, for not asking: 0.5",
    "{who} brought back the {thing}. Says it hums. Listened to it. Gave the money back",
    "Sold to nobody I could see: one {thing}. The money was on the counter, and wet",
    "Rats: 2. Not rats: 1",
    "Lamp oil, twice what it was. We are all of us sitting up",
    "{who}, {sum}, struck out. He has enough to carry",
    "Counted the stock with the door locked. Counted it again. There is one more {thing} than I ever bought",
];

// ------------------------------------------------------------- stone

/// Under a name. `{given}` `{trade}` `{place}` `{year}`
pub fn epitaph(c: u8) -> Lines {
    match c {
        HEARTH => &["Put back where it was found.", "A good neighbour. The fence is on the right side.", "Sown, not buried.", "Left the gate open, for once.", "Mind the snowdrops."],
        CROWN => &["Will be announced.", "Never late, and not early either.", "The family regrets nothing in writing.", "Received.", "Kept a good table, and has gone to a better laid one."],
        METRO => &["Rent paid.", "Out of office.", "He would have hated the parking.", "Please keep off the grass. She did.", "Survived by a plant."],
        KURO => &["Signal lost.", "Account closed. No refund.", "The original is elsewhere.", "Knew too much, slept too little.", "Still logged in."],
        GRAU => &["Relieved.", "Stood.", "Of the enemy, nothing was ever found either.", "Lies at attention.", "The nails were his own."],
        YUKI => &["Gone out, without waking anybody.", "The snow has been asked to be gentle.", "Swept to the last.", "A cup, mended until it was all gold.", "Please do not wait up."],
        DEEP => &["Next level down.", "Clocked off.", "He always said it would hold.", "Knock, and somebody will tell you to shut up.", "Owed nine rounds. Collect them below."],
        SALT => &["Empty. The sea has the rest.", "Home from it, more or less.", "Boots buried here.", "He could swim. It was not that.", "Say it to the water."],
        OSSU => &["Third from the left. She likes to be greeted.", "The wall is one stone better.", "Weighed, and found heavier than the feather, and forgiven.", "Lent.", "Speak up; it is noon where he is."],
        _ => &["Condition: good."],
    }
}
/// Common to all of them. `{given}` `{cause}` `{who}`
pub const EPITAPH: Lines = &[
    "[Of {cause}|It was {cause}], and not what people say.",
    "The stone is {who}'s doing. {who} could not think what to put.",
    "The earth is not as flat as it should be.",
    "Somebody still comes. The flowers are from this week.",
    "There is room on it for one more name, and the first letter has been cut.",
    "The stone has been put back a hand's breadth from where it was.",
];

// ------------------------------------------------------------- walls

/// Pasted up. `{place}` `{inn}` `{weekday}` `{hour}` `{who}` `{thing}` `{price}` `{month}` `{custom}`
pub const POSTERS: &[(&str, &str)] = &[
    ("TONIGHT AND NEVER AGAIN", "At {inn}, {weekday}, at {hour}: [the Learned Pig|the Man Who Was Counted Twice|a Lady Who Will Be Sawn in Two, and Has Been], with [music|a raffle]. Children half price if [accompanied|whole]"),
    ("LOST", "[A black dog|A grey cat|One ring, inside it the letters D.U.S.], between {place} and the [mill|bridge]. It will come to nobody but me, and [not always to me|I should be careful of that end]. {who}. {price} coins and no questions"),
    ("WANTED, A STEADY HAND", "{who} wants [an apprentice|somebody to hold the other end]. Must [not mind blood|be able to count, and to stop counting]. {price} coins a week, and [soup|a bed under the stairs]. Ask at {inn}"),
    ("DO YOU SLEEP?", "{who}'s DROPS. [Nine out of ten wake refreshed|Not one has complained]. {price} coins the bottle. Shake before, and [do not shake after|lie down first]"),
    ("ROOM TO LET", "[Dry|Nearly dry], with a window on to [the yard|another window]. [The last tenant left everything|No whistling]. {price} coins a week. {who}, at the green door, after {hour}"),
    ("COME ALL OF YOU", "{custom} So it was, and so it will be, at {place}. [Bring a lamp|Bring your own cup]. Those who did it last year are [asked to stand at the back|excused]"),
    ("A PLAIN WORD ABOUT YOUR TEETH", "{who} draws them [without pain to the operator|on Marketdays, behind the {inn}]. {price} coins each, or [the jaw for less|four for three]. You may keep them. [Most do not ask to|It is safer]"),
    ("SELLING UP", "Everything must go: {thing}, [a bed, slept in once|a cradle, not used|nine left boots], and the good will. {weekday}, from {hour}. {who} is [going to live with his sister|tired]"),
    ("VOTE", "{who} FOR THE COUNCIL. [He has said nothing, and means it|She will find out where it went]. A [dry|lit] street for everybody. The other one [has a brother|was seen at the {inn}]"),
    ("SING WITH US", "The choir of {place} wants [three basses, for the usual reason|a tenor; the last one is in tune at present, but elsewhere]. {weekday}, at {hour}. One need not [believe in it|read music]. One must be able to hold a note while something walks past"),
];
/// Put up by whoever governs. `{place}` `{who}` `{what}` `{month}` `{near}`
pub const DECREES: &[(&str, &str)] = &[
    ("BY ORDER", "Lamps are to be out by ten [while the bell is being mended|until further notice]. Shutters on the {way} side are to be [kept shut|nailed]. Nobody has seen anything. {who}, {place}"),
    ("TO ALL HOUSEHOLDERS", "Every household is to hang by its door a slip with the [names|number] of those who sleep there. This is [for the fire brigade|a matter of routine]. Households with nothing to hang will be [visited|helped]. {who}, {place}"),
    ("IT IS NOT TRUE", "that the water [is warm|has been bought]; that {near} is empty; that anybody has been [paid|promised anything]. Whoever says so again will be asked where he had it from. {who}, {place}"),
    ("WHAT IS BEING BUILT, AND WHY", "{what}. It will be ready when it is ready. People are asked not to [take the stones home|stand there with their hands in their pockets]. Hands out of their pockets are wanted. {who}, {place}"),
];
/// Scratched, chalked, and painted after dark. `{a}` `{b}` two who are fond of each other; `{who}` whoever has the say; `{year}` `{near}` `{place}` `{given}`
pub const SCRAWLS: Lines = &[
    "{given} WAS HERE. {given} IS NOT", "41 42 43 45", "they only take the ones who look up", "{who} SLEEPS WITH THE LAMP ON", "do not eat the [second loaf|blue ones|last one]", "it is under the {inn}", "{near} KNEW", "WHO MOVED THE [MOON|WELL|HILL]",
    "[four|nine|two] more and then us", "don't lean on this wall it leans back", "MY NAME IS {given} MY NAME IS {given} MY NAME IS", "the bell is for them not for us", "{a} + {b}", "{a} I still have your [glove|ladder|other boot]. {b}", "GO HOME {near}", "KISS THE GOAT",
    "it can read this", "PLEASE CLOSE THE GATE. No, the other side of it", "I counted back", "rust sleeps", "bloom wakes", "[THE COUNT IS WRONG|THE COUNT IS RIGHT|COUNT AGAIN]", "ask {who} about the {year} fire", "nobody lives at number nine",
    "wet paint (it isn't)", "{given}, your mother is looking for you. do not go to her", "everything here was planted", "THEY HAVE A PLACE FOR YOU", "I was a good boy {year}", "smile", "is it still behind me", "same time next year",
    "[seven|eleven] steps down. there were [eight|twelve] this morning", "{given} LOVES [NOBODY|THE BAKER|HIS HORSE|MONEY]", "do not answer if it uses your name", "the well is listening. say something [nice|else]", "{near} IS WHERE THEY PUT THE REST OF IT", "whoever reads this [is late|owes me a drink|has something on their back]",
    "I was here in {year} and it was [the same|better|still warm]", "[BREAD|LAMP OIL|A HAT|ONE SHOE] FOR SALE. ask nobody", "{who} knows what the number is for", "left at the {inn} then don't stop", "my dog went in there", "[BEWARE|SORRY ABOUT] THE GOAT", "there is a tenth step", "{a} was right", "{b} + {b} + {b}", "look at your shadow. now look again",
    "{given} cheats at [cards|dice|funerals]", "THE {inn} WATERS IT", "it hums if you put your ear here", "[please|do not] feed the {given}", "my turn tomorrow. {a}", "I saw what was in the cart", "{near} [EATS CATS|HAS TWO CLOCKS AND NEITHER IS RIGHT|OWES US A BRIDGE]", "who feeds it when {who} is away",
    "THIS WALL WAS A DOOR", "gone to look for {a}. {b}", "{b} don't. {a}", "[three|six] knocks is them", "the moon is a [hole|lid|coin and it is not ours]", "a child drew this. no child lives here", "WE KNOW WHAT YOU WEIGH", "{given} sang here and nobody hit him", "one of us is made of [wax|wire|good intentions]",
    "I MARRIED THE WRONG [TWIN|TOWN|DAY]", "out of order: {given}", "never bury anything you can't [dig up|spell]", "if lost return to {near}", "still [here|hungry|not sorry]. {b}, {year}", "[red|green] lamp means come in. no lamp means they are in",
];
/// What is written where. For the quarter it is in.
pub fn scrawls(q: Option<Quarter>) -> Lines {
    use Quarter::*;
    match q {
        Some(Night) => &[
            "{given} owes everybody", "THE THIRD DOOR. NOT THE SECOND", "she waters it", "I sang here [and was paid|and was stopped|to a chair]", "last one out counts the glasses", "{a} DANCES LIKE A LADDER", "the band is [paid|not from here|still in there]", "leave by the kitchen {given}",
            "I LOST A [TOOTH|HAT|TUESDAY] IN HERE", "what {given} says at two is not what {given} says at ten", "ask for the blue bottle. don't drink it", "[one|two] of the dancers never leaves", "HOME IS THE OTHER WAY {given}",
        ],
        Some(Slum) => &[
            "RENT IS A PRAYER", "{who} HAS NEVER BEEN HERE", "we are more than you wrote down", "the rats have gone. ask why", "nine to a room and one of us doesn't breathe", "THE LANDLORD IS {who}'S COUSIN", "[boil|sing to] the water", "{given} OWES NINE COINS AND A CHAIR",
            "they widened the road up to here and then they saw us", "soup [Marketday|Ashday], back door, bring a bowl", "count the children twice", "{given} fixed this. {given} can unfix it", "THE ROOF IS UPSTAIRS'S PROBLEM",
        ],
        Some(Works) => &[
            "who oils the oiler", "fourth shift: thank you", "mind your fingers. mind them", "IT RUNS BY ITSELF ON RESTDAYS", "{given} went in at the end of the belt", "[eleven|nineteen] days without anybody asking", "the whistle goes at six. what was that at five", "{who} BOUGHT ANOTHER HAT WITH OUR LEGS",
            "do not hang your coat here it gets pulled in", "LAST ONE OUT TELL IT GOOD NIGHT", "a bolt over is a bolt missing", "{given} + the big press", "the smoke goes [up|down] when he is in",
        ],
        Some(Harbour) => &[
            "it was laced", "[Isla|Pearl|Marina] come back I sold the boat", "THE SEA CAN COUNT", "don't fish here they do", "tide in 6 min. so are they", "NO WHISTLING. this means you {given}", "the Patience is late. the Patience is [here|on time, look under it]", "everything that floats is [ours|somebody]",
            "salt the step", "{given} can swim now", "[seven|nine] crates went on. sign here", "do not wave back", "the lamp was out in {year}. ask who",
        ],
        Some(Faith) => &[
            "is he in", "I asked and got an answer, stop asking", "LEAVE A LIGHT ON FOR HIM", "sorry", "sorry (again)", "the third pew [creaks|breathes]", "I prayed for {given} and got {given}", "HE KNOWS (he told me)", "whoever took the spoon: it knows", "[forty|ninety] steps up and nothing there. well done",
            "please, not {given}", "THE BELL IS HOLLOW AND SO IS {who}",
        ],
        Some(College) => &[
            "the page is missing from every copy", "THEREFORE", "42 is only the first part", "all the maps agree. think about it", "Prof. {given} is made of three smaller ones", "let x be [afraid|the number of us left|{given}]", "I HAVE UNDERSTOOD IT AND WOULD LIKE TO GIVE IT BACK", "footnote: no", "{given} passed. {given} should not have been asked that",
            "THERE IS NO SHELF NINE. there is a gap", "what is the plural of us", "silence please. it is [thinking|on the stairs]",
        ],
        Some(Heart) => &[
            "I FOUGHT FOR THIS SQUARE AND LOST", "{who} RESIGN", "the statue turned round once", "pay your tithe [sleep well|in teeth]", "THE CLOCK IS [FAST|LYING|FOR THEM]", "{given} for mayor. {given} is a cat", "they bury the keys under this", "stood here [all night|since {year}]. nobody came",
            "WE WERE PROMISED [A FOUNTAIN|AN ANSWER|LAMPS]", "{who} counts us from the balcony", "meet here if it happens again", "GOOD PEOPLE DON'T LOOK DOWN THAT GRATE", "{near} has a better one",
        ],
        Some(Market) => &[
            "the scales are {who}'s and so is the thumb", "YESTERDAY'S FISH KNOWS YOU", "[two|three] for one. one for them", "{given} sells it back to you", "I dropped a [coin|ring|glove] here in {year}. leave it", "NOTHING IS FREE AFTER NOON", "whose hand is that on the {given} stall", "buy the [plain|brown] ones. the shiny ones look at you",
            "weigh him, not the meat", "PRICES UP AGAIN. so are we, all night", "{near} HONEY IS NOT HONEY", "the butcher waved. nobody was there",
        ],
        Some(Garrison) => &[
            "halt who", "I heard it as well", "relief at six. relief at six. relief at", "the wall is hollow {given} is in it", "THE CAPTAIN SALUTES IT", "[thirty|forty] on the list, {given} on the wall", "sleep standing up. it can't tell", "the gate was shut. I shut it. I shut it", "{near} HAS BETTER BOOTS",
            "count the shields. count the men", "no letter for {given}",
        ],
        Some(Foreign) => &[
            "go home (this is home)", "WE CAN SMELL YOUR SUPPER [it smells good|and we are hungry]", "same machines here as there", "it means welcome. mostly", "{given} from {near} wants his [pot|name|umbrella] back", "OUR DOORS OPEN THE OTHER WAY AND THAT IS WHY WE ARE STILL HERE", "say it slower. no, slower", "[nine|six] words for bread and none for them",
            "we came for a week in {year}", "the old country had one too",
        ],
        Some(Villas) => &[
            "the hedge is watching you", "THEY HAVE A MAN FOR IT", "{who} cries in the summer house", "one of these gates is not a gate", "NO HAWKERS NO HYMNS NO {given}", "the gardener has buried [the silver|worse]", "this was a field and we were in it", "lovely curtains. who are they for",
        ],
        Some(Edge) => &[
            "past here it's theirs", "LAST LAMP", "{given} walked to the trees and [back|we have his hat]", "don't hang washing out on Ashday", "the scarecrow has been [moved|fed|paid]", "TURN ROUND {given}", "[four|five] fences and it steps over them", "the ditch is new. nobody dug it", "good night fields",
        ],
        _ => SCRAWLS,
    }
}
/// The watch, among themselves. `{place}` `{n}` `{who}` `{near}`
pub const STANDING: Lines = &[
    "Whoever has the [north|west] side is to [knock on the wall every hour, and wait|go in twos, and to know the other one's middle name]",
    "If the bell rings and nobody is ringing it, it is to be [let ring|written down, with the hour]",
    "Persons who say that they are lost are to be asked [the way|what they had for supper as children]. Those who know at once are to be brought in",
    "Lanterns are to be carried low. It has been found that they [come to the high ones|count lanterns]",
    "The cells are to be counted before they are opened. If there is one too many, [shut it again, and fetch the captain|do not speak to any of them]",
    "Nobody is to take money from {who}. [It is noticed|Nobody is to say that nobody is to]",
    "The dog is [to be believed|not to be sent in first again]",
    "Boots are to be dry. {n} of us slipped on the same step last month, and there is nothing wrong with the step",
    "Whoever [whistles|hums] on duty pays for the next round, and is to say where he heard it",
];
/// Things for the notice board that nobody will be paid for. `{who}` `{thing}` `{price}` `{inn}` `{weekday}` `{hour}` `{near}`
pub const PINNED: Lines = &[
    "Found, by the [bridge|well]: a boot, laced, with a foot's worth of sand in it. Can be had back at {inn} by whoever can say which",
    "Will whoever takes the milk from number [seven|nine] please leave the bottles. [We do not mind about the milk|We would like to know how the lids are put back]",
    "Swap: one {thing} for anything that does not remind me. {who}",
    "To the kind person who mended my roof on {weekday} night: thank you. I live on the ground floor. {who}",
    "The {weekday} circle will read the same chapter again. It has [changed|been asked for]",
    "I am {who}, and I have not died. There has been a mistake at the office. Kindly stop [bringing cake|asking for the chairs]",
    "There will be no [market|school] on {weekday}, on account of [the smell|last time]",
];

// ------------------------------------------------------------- the sea, and papers

pub const SHIPS: Lines = &["Patience", "Second Patience", "Good Intent", "Widow's Portion", "Merry Annie", "Lantern", "Grey Goose", "Nine Brothers", "Eight Brothers", "Slow Return", "Prudence", "Cormorant", "Long Memory", "Tidewife", "Marrow"];
/// `{ship}` `{who}` `{from}` `{near}` `{n}`
pub const VOYAGE: Lines = &[
    "Wind fair. [Sounded, and found no bottom where there was one last month|A bird came aboard and would not be fed]",
    "Lay becalmed [a day|two days]. [The men asked me not to have the lead dropped again|Something was keeping pace with us, and stopped when we stopped]",
    "Passed {near} after dark. No lights. [Hailed, and were answered, in one voice|Went on]",
    "{n} hands signed on. {n} hands paid off. [They are not all of them the same hands|I make no remark]",
    "Took on water at {near}. [Threw it out again|It keeps too well]",
    "Hove to, to let [a raft|a bed, made up,] go by. Nobody in it",
];

// ------------------------------------------------------------- school, and home

/// On a blackboard: a sum, a sentence to be copied. `{near}` `{way}` `{n}` `{place}` `{custom}`
pub const TAUGHT: Lines = &[
    "Seven nines are sixty-three.\nSeven tens are seventy.\n\nWho moved the map?\nNobody moved the map.",
    "Today:\n\nWhat lies {way} of us: {near}.\nHow a bell is cast.\nWhat to do when you hear one.",
    "Copy three times:\n\nI will not answer to my number.\nI will not answer to my number.\nI will not",
    "A machine takes one in every ten.\nThere are {n} of us in the class.\n\nHow many must be away on that day?\n(Not aloud.)",
    "{custom}\n\nWhy do we do this?\n1. Because\n2.",
    "Please leave this up.\n\nPlease leave this up.\n\nIT IS NOT A LIFT.",
    "The parts of the lamb:\n\nneck, shoulder, rack, loin, leg.\n\nThe parts of the child:\n(rubbed out)",
    "Spelling:\n\nneighbour\nbeautiful\nharvest\nHarvest\nseparate\nseparated",
];
/// Under a drawing, in large letters. `{mum}` `{dad}` `{sib}` `{me}` `{age}` `{pet}`
pub const CRAYON: Lines = &[
    "This is {mum} and {dad} and me and the thing from the wood. It is not as big really. By {me}, {age}",
    "our house. that is the man who stands there. {me} aged {age}",
    "{mum} said I can't draw him so I drew the hat. {me}, {age} and a half",
    "ME. And {sib} (small because of being bad). And the sun and the other sun. {me}",
    "This is when I am old and nobody took me. By {me} aged {age}",
    "A cow. Another cow. The one with a number is my favourite. {me}, {age}",
    "for {dad}. it is you with all your arms. love from {me}",
    "The dog is not dead he is lying down. {me} age {age}",
    "I did the machine smiling so it won't be cross. {me}, {age}",
    "This one is {mum} and this one is also {mum}. By {me}",
];
/// In a diary. `{who}` whoever they live with, or see; `{thing}` `{price}` `{weekday}`
pub const DAYS: Lines = &[
    "Nothing. I write it down because [it was a good nothing|somebody ought to]",
    "{who} looked at me over the soup. I looked at the soup",
    "Bought {thing}: {price}. My mother would have [fainted|gone back to the shop]",
    "Woke at the same minute again. [Lay and listened to it not being anything|Got up and wrote down the time. That makes nineteen]",
    "{who} says I talk in my sleep. [Numbers, mostly|Asked what I say. 'You ask me to hold still']",
    "Rain. [Sat in it|The good sort]",
    "Laughed until I had to sit down. I cannot now remember at what, and it does not matter. [It was with {who}|I was alone]",
    "Counted my money and then my teeth. [All there|One of the two was short]",
];
/// The Crier. `{place}` `{n}` `{thing}` `{price}` `{who}` `{near}`
pub const EDITORIAL: Lines = &[
    "We are asked why this paper never prints how many were taken. We print what we are [sent|allowed]. The figure we are sent is always a round one",
    "It has been a good year. We say so every year, and [every year it is noticed|nobody has written to disagree, not since {near}]",
    "This paper has [been burned once and bought twice|had nine editors, and prints their names on the inside of the wrapper]. It will be out on {weekday} as usual",
    "A correction. Last week we wrote that {who} had died. {who} has been in, and [has had a biscuit|we have shaken hands on it]",
];
pub const SMALL_ADS: Lines = &[
    "{thing}, as good as new, one owner, no longer in need of it. {price}. Ask at the paper",
    "GENTLEMAN, quiet, wishes to meet lady, quiet. Object: [quiet|a shared stove]",
    "{who} is no longer responsible for the debts of {who}",
    "FOR SALE, one bell, small, rings by itself. [Cheap|Or to be taken away]",
    "Would the person who sat beside me on {weekday} and breathed out please [write|breathe in]",
    "TEETH bought. Hair bought. [Best prices|We come to you]",
    "PIANO lessons. {who}. [All fingers preferred|The neighbours have moved]",
];
/// Where somebody was from, that is not known by name. `{who}`
pub const UNKNOWN: Lines = &["The name has been taken off, carefully, with a chisel. The dates have been left.", "Known to somebody.", "Four of us carried him, and none of us had met him.", "NOT THE ONE YOU ARE LOOKING FOR"];

// ------------------------------------------------------------- over the door

/// Under the name of a shop. By what it sells.
pub fn motto(a: u16) -> Lines {
    use crate::civ::arch::{self, *};
    match arch::kin(a) {
        BAKERY => &["Yesterday's, half price. The day before's, ask.", "We begin when you stop.", "Nobody has ever sent it back."],
        BUTCHER => &["Ask about the meat.", "Everything but the voice.", "Fresh. Do not ask how fresh."],
        TAILOR | WEAVER => &["Let out, taken in, and nothing said.", "You will be measured once.", "Mourning at short notice."],
        SMITHY | FOUNDRY | TOOLSHOP => &["Hinges first.", "If it breaks, bring both halves.", "Sharpened while you wait. Do wait."],
        TAVERN | INN | CLUB | MEGA_HULK => &["No credit, no whistling, no counting.", "The last one out is on the house.", "Leave your troubles at the door. Somebody does."],
        PHARMACY | CLINIC | HOSPITAL => &["If it tastes nice, bring it back.", "The big bottle is cheaper. It is always cheaper.", "We do not do teeth. We do not talk about why."],
        GENERAL | MART | DEPARTMENT => &["If we have not got it you did not need it.", "Rope, lamps, regrets.", "One to a customer. It will be plain which."],
        BOOKSHOP | BINDERY | LIBRARY => &["Return it as you were.", "Second-hand, and in one case third.", "We buy libraries. We are sorry for your loss."],
        CAFE | TEAHOUSE | RESTAURANT | NOODLES | STREETFOOD => &["What there is is on the board.", "Sit where you like. Not there.", "The cook has seen worse, and so have you."],
        BARBER => &["We only take off what grows.", "Hold still.", "Hair bought by weight."],
        JEWELLER | PAWN => &["Everything here was loved once.", "We remember what you brought.", "No teeth on Restdays."],
        TOYSHOP => &["Wound by hand.", "Broken ones taken in exchange. We mend them, or they mend one another.", "For ages from three."],
        FLORIST | GREENHOUSE => &["Fresh today. Fed today.", "For weddings, for funerals, and for saying that you know.", "Do not put your face in."],
        GRAVEYARD => &["Please shut the gate.", "Visitors until dusk."],
        _ => &["Knock, and mean it.", "Established before you.", "Mind the step. It minds you."],
    }
}

// ------------------------------------------------------------- what is written by a fire

/// The first line of a notebook: alone, and in company.
pub const SETTING_OUT: [Lines; 2] = [
    &["Going out {aim}. By myself, [which is how I like it|since nobody else had boots|and I have told nobody the hour|with the good knife and the bad one], and there is bread for {n} days.", "Out by the back gate, {aim}. Nobody with me. Bread for {n} days, [and an onion|if I am strict|and I have never been strict]."],
    &["Going out {aim}. There are {k} of us, [and one good knife|and as many opinions|and nobody has said who leads|and one pair of dry socks between us], and there is bread for {n} days.", "{k} of us, {aim}. We have bread for {n} days, [a rope|two kettles|a goose that would not be left], and [no map worth the name|somebody's grandfather's map]."],
];
/// And of a morning.
pub const NIGHT: Lines = &[
    "Slept badly. Something walked round the fire and did not come into the light.",
    "Frost on the blankets. [It had drawn leaves on them, and no leaf I know|The kettle had to be asked twice].",
    "Rain in the bread. [Ate it with a spoon|It is called soup now].",
    "Nothing in the night but [an owl, and then not even that|the river, talking to itself].",
    "Stars all night, and [one of them going the wrong way|a row of lights under them, a long way off, that were not stars|somebody else's fire, on the far side of nothing].",
    "Found my own [glove|tracks] this morning, [an hour ahead of us|on the far side of the stream]. I had not been there.",
    "Wind. [It knows my name and has not much else to say|It took the second-best hat|One gets used to leaning].",
    "Ate the last of the [cheese|onions|ham]. A low point.",
    "[Nettles|Midges|Burrs|Wet feet] again. I write it down so that nobody says I did not warn them.",
    "A bird sang nine notes, and stopped, and something [down the valley|behind the hill] sang the tenth.",
    "Mended a boot with [the string from the cheese|a strip of the tent], and [the tent with the string from the boot|walked on].",
    "Lay awake counting. I do not know what. I had got as far as [four hundred|sixty-one] when it got light.",
    "Slept like a stone, and [woke like one|dreamed that I was at home, and somebody was counting the spoons].",
    "Fog till noon. [We called to one another, and there was one answer too many|Sat still in it and was rained on by nothing in particular].",
];
pub const NIGHT_ALONE: Lines = &[
    "Woke with the fire built up. I had not got up.",
    "Talked to the kettle. It [is coming round to my view|has heard worse].",
    "It is a long time since anybody interrupted me.",
    "[Sang|Whistled] a while. Stopped when [it was taken up|I heard how it sounded].",
];
pub const NIGHT_TOGETHER: Lines = &[
    "Frost on the blankets. Nobody complained, which worries me.",
    "Woke before the others and watched it get light. Worth the feet.",
    "Nothing in the night but our own snoring.",
    "We counted ourselves twice this morning. The same both times.",
    "There was one cup too many out this morning. Nobody owns to it.",
    "Words about [the rope|whose turn it was|the onion]. All friends by noon. [Mostly|I have written down who said what].",
    "Everybody dreamed of the same corridor. We have agreed not to talk about it, and [talk of nothing else|here I am writing it down].",
];
pub const MET: Lines = &[
    "Met {x} and company, out of {y}. Shared a fire and lied a little about what we had seen.",
    "Met {x}, from {y}. Neither of us would say where we were going, so we talked about boots.",
    "Somebody else's smoke. It was {x} from {y}, and they had salt.",
    "Met {x} of {y} coming the other way. They said there was nothing behind them. I looked at their bags.",
    "Met {x}, from {y}, who [was lost and would not say so|asked me the date, and wrote it down|had been talking to a horse, and there was no horse]. We swapped [an onion for a match|bad news].",
];
/// What one adds to it when one has written down that there it is.
pub const SEEN: Lines = &["", "", "", " [I did not touch it|I went back to look at it twice|It is better in the drawing|Nobody will believe the colour].", " Put a stone on a stone, so that [I find it again|it knows that I was here].", " [It was very quiet round it|There were tracks, and they were small|The birds go round it]."];
/// The last thing in the notebook of somebody who did not come home.
pub const LAST: Lines = &[
    "It is very quiet. I am going to stop now, and look round.",
    "There is somebody at the fire who was not there before. I am writing so as not to look up.",
    "I can hear it counting. It has got as far as",
    "If you find this, turn round. It will be behind",
    "It is [kinder|slower] than I had thought. It [has put my hat straight|asked my weight, and I told it].",
    "The lights have gone out, one, and one, and one. That leaves the one that is",
];

// ------------------------------------------------------------- in the cities that nobody has found

/// The books in their houses: what they are called, and what is on the pages. `{here}` `{who}` `{house}` `{other}` `{n}`
pub const KEPT_BOOKS: &[(&str, &[&str])] = &[
    ("The Order of the Sweeping", &[
        "One begins in the middle and goes outward. One does not begin again before one has been to the wall. [Whoever begins twice has only made two halves|A corner is a place where two people each thought of the other]",
        "The black stone is swept dry. The green is not swept; it is wiped, and thanked. [The ninth stair is done twice, and nobody has written down why|Of the gold in the joints one takes no notice, or it comes loose]",
        "If somebody should come in while it is being done, one finishes the step one is on. They will have waited longer than that",
    ]),
    ("Who Has What", &[
        "The house of {house} has the lamps on the [left|right] hand, going down. The house of {other} has the bell, and the not ringing of it",
        "It has been asked whether a house may give up what it has. It may, if another house will have it. In {n} generations nobody has asked twice",
        "The gate belongs to nobody. It is open. That is all there is to do about it",
    ]),
    ("What Is Outside, for Children", &[
        "Outside there is a wood, and it has another side. On the other side there is somebody who is late",
        "They are not lost. One can be late without being lost. [You were late yourself, {who} says, and look at you|Your grandmother was late every day of her life, and was never once lost]",
        "When they come you will know them, because you will not know them. Then you say: You are late. It does not matter. Sit down. And then you may fetch somebody",
    ]),
    ("The Ninth Chair", &[
        "There is a chair over at every table in {here}. It is not for anybody who has died. Those have been thanked, and their chairs are used",
        "One dusts it. One does not hang a coat on it. Children who sit in it are not scolded; they are only asked whether they have come far",
        "Somebody of the house of {other} once laid a full plate there, every evening for {n} days, to see. In the mornings it was as it had been. [It is not known what they had hoped for|They ate it cold, and said nothing]",
    ]),
    ("Things That Were Heard at the Gate", &[
        "Rain. A branch. Something with four feet, that breathed, and went round. Rain",
        "In the year in which {who} was small, singing: one voice, a long way off, not very good. All of {here} came down to the gate and stood there until it was too dark to see each other. It did not come again",
        "A knock. (Struck out. It was a branch.)",
    ]),
];
pub const KEPT_NEWS: &[&str] = &[
    "Swept: all of it, as far as the [bell|second well]. Come: nobody. The weather is as it was, and expected to go on. The house of {other} has a new broom, and would like it to be mentioned",
    "The lamps burnt evenly. Stair number {n} has a crack in it, and {who} has been shown it. Nobody has come. There is soup at the house of {other}, for whoever is on the stairs after dark",
    "It is said that somebody saw a light in the wood. It was the moon. The house of {house} asks for its ladder back. Nobody has come",
];
pub const KEPT_LESSONS: &[&str] = &[
    "How many stairs? {n}. How many chairs? One more than we are. How many gates? Four. How many people have come in by them?",
    "WE DO NOT RUN ON THE BLACK STONE. We do not run on the green. If we are asked who we are we say our name, and then what our house has",
    "You are late. It does not matter. Sit down. (Again, all together, and look at the door while you say it)",
];
pub const KEPT_NOTICES: &[&str] = &[
    "Whoever has the broom with the red band: it is the house of {other}'s, and they have been sweeping with a coat",
    "The gate has been oiled. Nobody is to read anything into it. It has only been oiled",
    "There is to be a table in the street when lamp number {n} has been cleaned. Bring the chair as well",
];
pub const KEPT_LETTERS: &[&str] = &[
    "You left your lamp with us, and it has been lit every evening since, so that it should not feel it. Send somebody small to fetch it; they like the stairs. {who} of the house of {house}",
    "I said a thing yesterday, on the stairs, about your corners. They are good corners. I have swept past them again this morning, slowly. {who}",
    "I have been thinking about what is on the other side of the wood. Burn this. Or do not burn it, but put it under something. {who} of the house of {house}",
];
/// What is cut under the name on a stone. There is no year to put there.
pub const KEPT_STONES: Lines = &[
    "Has been thanked. The chair is in use again",
    "Swept as far as here. [Somebody else has the broom|The rest is being seen to]",
    "Did the ninth stair twice, every morning. [Nobody knew of it until there was dust there|Now we do it twice]",
    "Was never late. [There was nowhere to be late for|It was mentioned at supper]",
    "Had the lamps on the left hand, going down. They burn [evenly|a little lower there, and we leave them so]",
    "Did not see who comes. [Would like to be told|If you are whoever comes, knock]",
    "Heard something at the gate, once, and spoke of it for the rest of [the evening|a long life]. It was a branch",
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever is filled in is filled in as one says it, numbers too: nothing can hang on to the end of it, or there will be a
    /// thirty-threeth stair.
    #[test]
    fn nothing_hangs_on_to_a_number() {
        for l in KEPT_NEWS.iter().chain(KEPT_LESSONS).chain(KEPT_NOTICES).chain(KEPT_LETTERS).chain(KEPT_STONES).chain(KEPT_BOOKS.iter().flat_map(|b| b.1)) {
            assert!(l.split('}').skip(1).all(|rest| !rest.starts_with(char::is_alphabetic)), "{l}");
        }
    }
}
