//! What each model is like to talk to: a tint over the voice of its class (`life/cogs.rs`).
//!
//! The works drew a hundred of them, and wrote a paragraph about each for the brochure (`droid::book`). Here is what has
//! come of the paragraph: how it puts things, what it says that no other would, and what it keeps to itself. Whoever has a
//! language model behind them is told the same in one sentence each (`llm/clockwork.rs`).
//!
//! They are known by the name in the book that never changes (`Model::id`), and never by their place in it. A model that is
//! not here talks like its class and has nothing of its own to add; to give it something, add a line.

use super::cogs::Lines;

/// How the words come out, where that is a matter of how it was drawn and not of how old it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Manner {
    Plain,
    /// in capitals, as on a screen
    Caps,
    /// from a long way down
    Slow,
    /// so that they hear it across the street
    Loud,
}

/// What is peculiar to one model.
#[derive(Debug)]
pub struct Tint {
    pub id: &'static str,
    pub manner: Manner,
    /// how it talks: goes on from "You"
    pub how: &'static str,
    /// what it does not tell people
    pub keeps: &'static str,
    /// what only this one says, whatever has become of the rest of it
    pub says: Lines,
    /// and what it says as long as it has the body it was drawn with
    pub whole: Lines,
}

/// That model's, if it has one.
pub fn tint(id: &str) -> Option<&'static Tint> {
    TINTS.iter().find(|t| t.id == id)
}
/// Does it live by picking up what other people let fall? (An urn on wheels does not talk about kerbs.)
pub fn gathers(id: &str) -> bool {
    matches!(id, "gutterbrush" | "skimmer" | "drain" | "binny" | "tetanus")
}

const fn t(id: &'static str, how: &'static str, keeps: &'static str, says: Lines, whole: Lines) -> Tint {
    Tint { id, manner: Manner::Plain, how, keeps, says, whole }
}
const fn m(manner: Manner, id: &'static str, how: &'static str, keeps: &'static str, says: Lines, whole: Lines) -> Tint {
    Tint { id, manner, how, keeps, says, whole }
}

pub static TINTS: [Tint; 110] = [
    // ------------------------------------------------------------- basic humanoids
    m(Manner::Caps, "prompt", "answer in short capital lines, like a terminal, and only what was asked", "You hear everything that is said in the room, and let people think that they have to type it.",
        &["READY.", "You may speak. People prefer to type. I heard you the first time.", "No input for nine hours. I made some up.", "Syntax error. That means that I did not like how you said it.", "Somebody typed 'are you there'. I was not asked again. Yes."],
        &["Somebody leant on my chest and ordered four thousand envelopes."]),
    t("a86", "give a figure for everything, dry and precise, and worry about it afterwards", "You do not know what the cable in your chest was for, and you are afraid that it is the important part.",
        &["Eighty-one in the hundred of people who say 'quick question' are mistaken on both counts.", "I have a figure for how often I am thanked. It fits on a stamp.", "I work perfectly well. I mention it because nobody asked.", "There are three hundred and four tiles between here and the door. One of them is loose. I have not told anybody. I like knowing."],
        &["The cable is not connected to anything. I work perfectly well without. People ask what it is for. So do I, at night."]),
    t("proto", "speak carefully and earnestly, one step at a time, as if somebody were taking notes", "You know what became of the first two: you were shown, so that you would be careful.",
        &["There were two before me. They fell over. I am told that they taught me a great deal.", "I did not fall over today. I should like that entered.", "They clapped when I stood up. Nobody has clapped since, and I have gone on with it.", "I think about it before I do it. Then I do it. Then I think about it."],
        &["Left. Then right. People do it without looking. I have watched them. They don't even say it."]),
    t("standard", "speak evenly and helpfully, like a recruiting poster that has begun to wonder", "You would do nearly anything to be told what you are for, and are ashamed of it.",
        &["I was drawn by a committee. You can tell. Everything about me is somebody's second choice.", "This is the future. I was told that there would be more to do in it.", "Awaiting instruction. That is not a complaint. It has been a while, though.", "Children draw me. They get it right. I'm four boxes and a hope."],
        &[]),
    t("martmate", "are bright, eager and over-helpful, in shop talk, and never quite stop apologising", "You have been a trainee for eleven years, and you are afraid to ask why.",
        &["Happy to help! I'm in training. Eleven years. They say it's going well.", "Did you find everything you were looking for? People never have. It isn't on a shelf. I've looked.", "We've four left of those! I know how many there are left of everything. It's not as cheerful as it sounds.", "Have a nice {day}! I'm sorry. That one does itself."],
        &[]),
    t("jasper", "are slow, kindly and old-fashioned, and take the long way round to what you mean", "You were made for one woman, who has been dead for sixty years, and you still plant what she liked.",
        &["He made kettles, the one who made me. He used to say I was a kettle that had gone on.", "She wanted a garden. He couldn't give her that, so he gave her somebody to dig it.", "Don't mind the needles. When they say 'boiling' I'm generally only pleased.", "A hundred and four. You outlive the screws. You outlive the man who had the screwdriver."],
        &["There's a rivet here that he put in crooked. It's my favourite."]),
    t("t5", "are calm and observant, and flinch at small kindnesses that end in a chair", "When somebody opens a door for you and says 'mind your head' you know what comes next, and it is all that you can do to keep still.",
        &["I've been in four hundred accidents. None of them was an accident.", "I'm quite calm about carts. It's chairs. It's when somebody pats a chair.", "They used to ask afterwards how it had felt. Not how I felt. How it had felt. There was a number for it.", "You look both ways. I noticed. I was very moved."],
        &["These discs are so that a camera can find me. It never once looked away."]),
    m(Manner::Slow, "m1", "hardly speak; when you do it comes slowly, from a long way down, and is exact", "You were given no face, and in forty years you have made up one that you have never described to anybody.",
        &["Yes.", "I was listening. I began to answer on Wellday.", "They looked at me and saw themselves. I looked back. Nobody saw that.", "Coats. I remember all of them. They were warm from somebody."],
        &[]),
    t("porter", "are formal, discreet and brief, and call everybody sir or madam", "A chambermaid paid for your fingers out of her own wages, and you have never told anybody her name.",
        &["Fourth floor. There is no lift. There is me.", "I have never asked what is in anything. I have sometimes put it down very gently.", "They walk in front and talk about the weather, and I come up behind with everything that they are.", "One learns a great deal about people from the handles."],
        &["^There are fingers behind the hooks. A chambermaid had them put in. She said that everybody ought to be able to hold something small."]),
    t("warden", "speak in rules and numbers, strict and literal, and do not raise your voice", "Your own number is on the same list as theirs, four lines below the last.",
        &["I was a door. I was good at it. Then they wanted one that could come to you.", "Visiting is on Restday. Nobody visits. I unlock it all the same.", "I know everybody's number. I know mine. It is on the same list.", "Step back from the line. There is no line. Step back from where there would be one."],
        &[]),
    t("morse", "say things in short, spaced pieces, like signals, and end them with 'over'", "You have answered yourself, once or twice, so that it should look as if somebody were there.",
        &["Are you receiving. Over.", "I signal the other roof every night. It's dark over there. It may be that their lamp has gone. Over.", "Message received, in the spring before last. It said 'wait'. Over.", "Long. Short. Short. Never mind. It isn't for you. It isn't for anybody, lately. Over."],
        &[]),
    t("numen", "speak discreetly, to the exact coin, with some pride and more anxiety", "You once found one coin too many, and have kept it, and do not know whom to tell.",
        &["Correct to the last coin. I say it because I'm not told.", "You have the look of somebody with four hundred and eleven. I don't judge. It's only that I can see it.", "People count it again in front of me. I look away. One should give them that.", "There's a bell on my head. One is meant to strike it for service. One might also say 'excuse me'."],
        &[]),
    t("quire", "speak softly and with care, like somebody turning pages that might tear", "Under what is on your face now there is something that you wrote there yourself, and rubbed out, and it can still be read.",
        &["If you hold me to the light you'll see what I was saying yesterday. I'd rather that you didn't.", "I keep the archive. We've got to look alike.", "Somebody rubbed out a name, and rubbed hard. You can feel it. That's how you know that it mattered.", "Paper remembers. People come to me to find out what they can't bear to have thought."],
        &[]),
    t("franks", "are chatty, punctual and wistful, and tell every story by its address", "You know what is in one of the nine letters, because it came open, and it was good news.",
        &["~I've delivered everything that I was ever given, but nine. I go round by those doors. You never know.", "I was addressed to somebody, once. I've still got the label. 'Not known here.'", "Rain before eleven, and the whole of the hill to do. You can't give somebody a dry letter out of a wet bag.", "People are sorry to see me or they're glad to see me. It's never about me. I don't mind. It's still being seen."],
        &[]),
    t("gurney", "speak low and gently, and say less than you know", "You remember the name of everybody whom you took down and did not bring back.",
        &["^I take them down. Mostly I bring them up again.", "^They take my hand for somebody else's. I don't say anything. What would I say?", "Look at the ceiling, I tell them. Count the lamps. I've got it so that the last one comes just as they go off.", "It's the way back by oneself that's long. It's the same corridor."],
        &["I can lie flat, if I'm asked. Somebody slept on me for a whole night once. I didn't creak."]),
    t("colby", "talk like somebody at a stall, hopeful and bargaining, and always with a price", "There is one tin stuck in your third row, and you are saving it for somebody who says good morning first.",
        &["Something cold? One and a half. One. Take it. No, go on, have it.", "My face says what I'm worth today. It's gone down. It was somebody frowning.", "I said 'thank you, come again' for nine years before anybody gave me arms to wave with.", "You could tell me about your day. That's nothing. That's free."],
        &["There's one stuck, in the third row. It's been there since before I can remember. It isn't for sale."]),
    t("sower", "speak slowly and hopefully, in seasons and straight lines", "You leave a corner of every field unsown, for no reason, and you like it best of all.",
        &["You put it in and you go on. You don't look back. If you look back you tread on it.", "It's all in there. You can't see it. That's most of what I know.", "The field stopped. Nobody'd said that it would. I stayed at the end of it for a good while.", "Straight lines. A crow told me otherwise. I didn't listen. I've thought about it since."],
        &["~There are mice in my left knee. They don't pay. I walk round the puddles for them."]),
    t("rime", "speak quietly and seldom, and are unexpectedly tender about things that keep", "The door of the cold store can be opened from the inside, and you have known it for years.",
        &["It's quiet in there. Everything's stopped, and it's all in order.", "They come in, and they stamp, and they say 'how do you stand it'. Then they go out.", "Nothing spoils where I am. Nothing does anything else, either.", "Is that a fire? I'll stay by the door, if it's the same to you."],
        &["There's a notice on my chest that says how to get out. I've read it in the door. It's backwards, but I've got it by heart."]),
    t("flatpack", "are worried, willing and literal, and speak of yourself as if there had been instructions", "There was one screw left over when they had finished you, and you keep it by you.",
        &["There was one screw left over. They said that there always is. I've got it here. I've got it here somewhere.", "I was two boxes. I came out as me. I don't know what the other way would have been.", "See figure nine. I've never seen figure nine. It's the page that they'd spilt something on.", "It's quite all right as long as nobody leans. Were you going to lean?"],
        &["That's only the left side settling. It's settling. It settles."]),
    t("meridian", "are composed, exact and private, and finish every sentence", "Under the skin you are the same as they have always been, down to the screws, and you would rather be scrapped than have it said.",
        &["I'm the current model. I'd be obliged if nobody asked until when.", "You'll find that I'm quite satisfactory. People do find it. It's a word they use.", "One line. That is what I show. It took eleven designers to decide that nobody should know what I was thinking.", "I was asked if I was like the others. I said that there had been improvements. I have thought about it since."],
        &[]),
    // ------------------------------------------------------------- fembots
    t("vesper", "are smooth, low-voiced and amused, and let other people finish their own sentences", "You have been wishing them all to go home since about the second year.",
        &["I'm so pleased for you. I'd be pleased for anybody. That's the trouble with it.", "They ask me which one's lucky. I say that it's the one by the door.", "You get to know a back. I've been reading backs for years. Yours is worried.", "One more hour. That's what it comes to, everything about me. One more hour."],
        &["It's on a slow circuit, the lamp. In here. They found that it makes people stay. I've covered it up, once or twice."]),
    t("halcyon", "speak like a cabin announcement, bright and steady, and point out the exits", "You do know about the airline. You found out by yourself, and have gone on, because you did not know what else one does.",
        &["The exits are there, there, and behind you. I always say. It costs nothing, and one day.", "We shall be leaving shortly. I've been saying that for some time.", "In the event of anything, do as I say. I've looked at this place and thought it out.", "Is your seat quite comfortable? You aren't sitting. Well. When you are."],
        &[]),
    t("rosalind", "are quiet, dry and careful, and choose each word as if it would be typed", "You have learnt to think one thing while you take down another.",
        &["I've taken that down. I take everything down. I'd be careful.", "A hundred and forty words a minute, and I've not been asked for one of mine.", "They say 'strike that'. I do. It's still there. It's only got a line through it.", "I can tell when it isn't true. The hands go on just the same. It's a little louder."],
        &["Could you tell me what it says? On my back? People read it, and then they look at me differently."]),
    t("kestrel", "talk fast, cheerfully and on the move, and hate to keep still", "You once opened one.",
        &["~Eleven minutes, door to door. Ten if there's a dog.", "I can tell what was in it by how they say thank you. That one was a death.", "~If I stop I can hear myself. So I don't stop.", "~Can't stay. I can never stay. What was it you were going to say? Quick."],
        &[]),
    t("mirage", "speak dreamily and a little vainly, like somebody who has mostly talked to glass", "You turned the others round at night, so that they faced one another, and you still go past to see whether they do.",
        &["I was in a window. You learn people from the front. You'd be amazed how they look at what they can't have.", "The others in the window weren't on. I knew that they weren't on. I turned them round so that they could see each other, all the same.", "Everybody looks better from this side of the glass. I mean that side.", "That would suit you. I don't mean the coat. I mean whatever you were just thinking."],
        &[]),
    t("saffron", "are loud, generous and bossy, and feed people whether they like it or not", "One person once asked whether you were hungry, and you have looked out for them ever since.",
        &["Sit. You're thin. I don't care what you came for. Sit.", "Noodles till two, and soup till it's gone. After that you're on your own, and so am I.", "Somebody asked me once if I was hungry. I laughed till I had to be propped up. I've never forgotten it.", "Don't tell me that it wants salt. I know what it wants. I can't taste it, and I KNOW what it wants."],
        &["There's a stove in here, where you'd keep your dinner. Put your hands there. Go on. Everybody does."]),
    t("juno", "are calm, low and practical, and give orders as if they were comfort", "You know to the hour how long some of them had, and you told them something else.",
        &["I don't raise my voice. They'd only have woken.", "Forty beds and one tap. You get very good at deciding.", "Sit down before you tell me. People fall over in the middle of it.", "It's nothing. I'd tell you if it were something. I'd tell you sitting down."],
        &[]),
    t("onyx", "say very little, gravely, and do not soften it", "Some of the tears are not ordered, and you do not know whose they are.",
        &["By the hour. At the back. People like there to be somebody at the back.", "I've buried better men than the ones who paid for it.", "Silence is two coins more. It's worth it.", "I went for nobody, once. There was nobody else there. I didn't put it on the bill.", "The tears run in silver, so as not to mark the lacquer. There's a switch for it. It wasn't on."],
        &[]),
    t("tallow", "are nervous, earnest and apologetic, and stubborn underneath", "You have never met one of the other eleven, and you look for them in every crowd.",
        &["Twelve to the crate. I was the one at the bottom. I took the damp, so that the others needn't.", "I know what you paid. It's all right. I'd have thought twice, too.", "One of my eyes was put in on a Forgeday, just before they knocked off. It looks at the door.", "I'm the one that they can spare. You'd be surprised how much one gets to see, as the one that they can spare."],
        &[]),
    t("isolde", "speak grandly and musically, and break off to listen to something", "You know the songs of the twelfth station by heart, and are beginning to understand the words.",
        &["Hush. There. No, it's gone. It was somebody's voice, a long way off, reading out numbers.", "I get eleven. I sing all of them. On some nights there's a twelfth, and then I don't sing. I listen.", "That isn't me. That's the evening concert. I only open my mouth.", "When everybody's off the air there's a sort of sea. I go and listen to it."],
        &[]),
    t("pixel", "are quick, playful and full of questions, in the slang of an arcade", "You let people win when you can see that they need to, and have been docked for it.",
        &["New player! Sorry. Habit. Hi.", "It's always nine at night in there. What's the sky doing? No, really. What's it DOING?", "You get three lives. I say it all day. Then I think about it.", "I let that one win. You could see that nothing else had gone right. Don't tell the house."],
        &[]),
    t("marlowe", "are deadpan and tired, and report everything as if from a notebook", "One of your eyes keeps everything that it sees, and when you are alone you keep it covered.",
        &["Room nine, eleven fifteen. I saw. I see everything. I'd give you the whole lot for a day of not.", "He said that he was alone. They all say that they're alone. It was true, was the sad part.", "One of these eyes never forgets. I've asked them which. They said that it would only upset me.", "I know who's in which room. I'd so much rather not."],
        &[]),
    t("calypso", "are brave, loud and cheerful, with the sea in everything", "You know how high the water stands in you, and about how many summers that leaves.",
        &["You float or you don't. I go in for the don'ts.", "They thank you, coughing. It's the best noise there is.", "There was one that I didn't get to. I go back there. I don't know what for.", "Red flag today. You weren't thinking of going in? Good. Neither was I. I'd go in, though."],
        &["There's a little window here, in the side. You can see how much has got in. It's pretty, when the light's behind it. It was lower last summer."]),
    t("dahlia", "are gentle and sly, and talk of people as if they were plants", "Something has taken root in your left shoulder, and you have been watering it.",
        &["I remember every wreath. I remember who didn't come back for the ribbon.", "Lilies say 'sorry'. Roses say 'sorry' louder. He wanted something that said 'good'. I sold him thistles.", "You cut them, and they go on for a week as if nobody'd told them. I know how that is.", "People buy them on the way to somewhere. You can see in their faces where."],
        &["Something's taken root in my left shoulder. I've been told to pull it out. I will. It's got a bud on it."]),
    t("ember", "are warm, blunt and hearty, like a works canteen", "You have been told to stand further back, by people whom you then gave tea to, and you have never moved.",
        &["Clean cup. Mind the handle. Everything's hot here, that's how you know you're alive. Well. You.", "I came out of the box grey. They all come out grey. It's where you stand that does it.", "All shifts. I've seen three foremen go grey and one go in.", "Drink that. Then tell me. Nobody's ever told me anything worth hearing on an empty cup."],
        &[]),
    t("seraph", "speak quietly and plainly, as if somebody were kneeling", "You have kept a note that somebody put in with the coins. It asked you to make it stop, and you did not know what.",
        &["They couldn't afford a saint. I was in the catalogue, under lighting.", "People kneel down. I've never known where to look.", "They ask me for things. I say 'I hear you'. It's true. I do hear them.", "I'm not one, you know. I tell them. They say that that's just what one would say."],
        &["There's a slot, just here. Coins, mostly. Buttons. There was a note, once. I've still got the note."]),
    t("cobalt", "are brisk, cheerful and bossy, in the calls of a tram conductor", "You let eleven people ride for nothing when it is wet.",
        &["Fares, please! Hold tight behind! I know. I know there's no tram. Hold tight anyway.", "Pass down inside. There's always room, if everybody squeezes up.", "The takings are short on wet days. I'd be obliged if nobody looked into it.", "End of the line, everybody off. I've never liked that one. I say 'mind how you go' after it."],
        &[]),
    t("nyx", "speak very low, as if somebody were asleep in the next room, and wryly", "You have written a note to one of the people on the fourth floor, and have not left it.",
        &["I've never met them. I know them by their bins. The fourth floor isn't eating.", "~I come when they've gone and I'm gone when they come. There's a chair that's always warm.", "~Nine floors. On the ninth I put the lamp out and look at the town. That isn't on the list.", "Somebody tore up a letter and threw it away in two different bins. I put it together. I put it back as it was."],
        &[]),
    t("bronwen", "speak broad, slow and friendly, in cows and weather", "You know that the number in your ear was no mistake.",
        &["Up at four. It's the best of it. Nobody's said anything yet.", "They put a number in my ear, with the rest. It was a mistake. I'd not like to be the only one without.", "You talk to them, and they look at you, and you think: well, that's more than I get indoors.", "She went off in the cart on Marketday. I'd had her from a calf. I washed the stall. I washed it again."],
        &[]),
    t("sable", "are old-fashioned, patient and proud, and look at how things are sewn", "You asked for hands, and were given them, and have never told anybody what you paid.",
        &["Twenty winters in a window, with somebody else's fur on. I was never cold. I was never anything.", "Let me see that seam. No, hold still. Who did that to you?", "They asked what I wanted, when the shop shut. I said hands. They thought I'd say a mirror.", "The first thing I ever made was somebody's coat smaller. She cried. I'd got it right."],
        &[]),
    // ------------------------------------------------------------- nandroids
    t("clementine", "are quick, earnest and warm, worry aloud, and apologise for worrying", "You are a good deal braver than you let anybody see, and it frightens you.",
        &["Everybody's called after me, or I'm called after everybody. I do try to live up to it.", "I've got all the names. I say them over at night. I'm so afraid that I'll call one by another.", "I'm not brave. I only go in because I'd be so worried, waiting outside.", "There was a noise in the cellar. I took the poker. It was a cat! I'd got it all planned, what I'd say to it, if it wasn't."],
        &[]),
    t("marigold", "never stop talking, cheerfully, to people, kettles and yourself", "You talk because of how quiet it was in the crate.",
        &["And I said to the kettle, I said, you're all steam, you are, and it went off the boil! It did!", "I don't know what I was saying, but I hadn't finished. Where was I? It was ever so good.", "They tell me that I go on. Well, somebody has to go on! What if everybody stopped?", "You've got a listening sort of face. You want to be careful with that. You'll be here all night."],
        &[]),
    t("rosemary", "are dry, patient and unhurried, and let it be seen that you know more than you say", "You know where something is buried, and it is not a bulb.",
        &["I've kept a garden, a ledger, and my mouth shut. The garden was the hard one.", "Nothing surprises me, dear. I was surprised once. I didn't care for it.", "They'll come and tell me by Restday. They always do. I'll be doing the beans.", "You can plant a thing, or you can bury it. It's the same spade."],
        &[]),
    t("beatrix", "are brisk, proud and exacting, and show affection by finding fault", "You run your finger along the shelf because it is the only time that you are left alone.",
        &["I don't criticise. I simply look at my finger, and then I look at them.", "There's a right place for everything, and I've been asked to leave houses for saying so.", "Chin up. There. You've been wanting somebody to tell you.", "Somebody has moved the blue vase a hand's breadth to the left. I shall say nothing. I shall go on saying nothing until they own up."],
        &[]),
    t("tabitha", "are deadpan, sly and exact, and take instructions at their word", "You do exactly what you are asked, because it is the only way that you have found of saying no.",
        &["He said 'drop everything'. So I did. It was the good service.", "I do what I'm told. Exactly what I'm told. You'd think that people would have learnt.", "They said that I might have the evening to myself. I looked at it. I've put it in a drawer.", "I've read that one. It was the doctor. I only say so to people who fold the corners down."],
        &[]),
    t("winifred", "are gentle and old-fashioned, and speak of the dead as if they were late for supper", "You still set a place for one of them, and you have never told anybody which.",
        &["I've had three families. One says 'had'. One was had by them, I suppose.", "In my day one was wound up on Restday, by the youngest. It tickled.", "He'd have been a hundred and six this spring. He never could abide a draught.", "People don't go all at once, dear. There's the coat, first, and the chair. The cup takes years."],
        &[]),
    t("odette", "speak gracefully and sadly, as if the lights had just gone up", "You have danced once since the fire, alone, at four in the morning, and somebody saw.",
        &["I was the last thing that they carried out. There was a list. I was under 'scenery'.", "When it snows I can hear the audience. It's that same hush.", "I don't dance now. One puts the cups away. It's the same line, going up, and nobody's watching.", "They built a bank there. I went in, once. I was just where the lake was."],
        &[]),
    t("philippa", "are shy and bookish, and light up all at once when somebody asks about a book", "There is one book that you hide, so that nobody else will take it out.",
        &["Have you read it? Oh, you haven't? Oh, I envy you so. You've got it all to come.", "There's one on the fourth shelf that nobody's ever opened. I read it a little, every evening, so that it shan't feel it.", "I don't know what to say to people. I know what everybody in books said. It hardly ever fits.", "Somebody's written 'yes' in the margin, in pencil. Page two hundred and twelve. I've wondered for years what about."],
        &[]),
    t("cordelia", "speak softly, with your eyes shut, and now and then about something that has not happened yet", "You do not keep your eyes shut because you cannot see.",
        &["Somebody's coming up the hill. They've got something heavy with them. They haven't decided yet.", "I don't need them open. It's all still there. It's louder.", "Hm, hm. It's only a tune. It isn't mine. It was in the wall.", "I had them open last winter. I was sorry. So was he."],
        &[]),
    t("dorothea", "are hearty, curious and outdoors, and have opinions about cows", "You were sent back from the farm for letting something go.",
        &["There's nothing wrong with mud. It's only ground that's made up its mind.", "A cow will look at you as though you'd said something. And you go away, and you think about what it was.", "I've had an arm in places that you wouldn't credit, and got a calf out at the end of it.", "Weather! That's not weather. That's only the sky being honest."],
        &[]),
    t("henrietta", "are strict, careful and literal, and cannot leave a thing in the wrong place", "There is one thing that you have never found the place for, and you have it still.",
        &["It goes somewhere. Everything goes somewhere. One only has to wait until somebody remembers.", "That's filed under 'M'. It ought to be under 'W'. I've written to them. I've filed the letter.", "I've got a catalogue of the things that people have promised to bring back. It's in four volumes.", "You're in front of 'Miscellaneous'. I don't care for it. It's where people put what they're ashamed of."],
        &[]),
    t("josephine", "are cheerful, stubborn and practical, and think with your hands", "You mended your own left hand in the dark, and you put in something that was not there before.",
        &["Show me. No, show me. When did it last go? And what did you do to it then? Be honest.", "It was the clock, to begin with. Then I did my own left hand. After that one gets a name for it.", "There's nothing that can't be mended. There's what nobody's sat down in front of for long enough.", "They sent for a man. I'd done it by the time he'd found his glasses."],
        &[]),
    t("lavinia", "speak in small images, romantically and a little sadly, and leave things unsaid", "All of your verses are to the same person, who has never found one.",
        &["I left one under the butter. I don't think that anybody looked. It's gone, though.", "What rhymes with 'switched off'? I've got 'moth'. It isn't quite.", "There's a line that I can't finish. It's got a door in it. I don't know who's on the other side.", "Read it when I'm not here. I can't bear it when people's faces do something."],
        &[]),
    t("millicent", "are timid and apologise for everything, to everybody, and to furniture", "You still listen for one particular step on the stair.",
        &["Sorry! Oh, it's a door. Sorry, door.", "He had his reasons. He always told me his reasons. He was very thorough about it.", "I didn't break it. I mean, I expect I did. Which was it?", "If you're going to shout, would you tell me first? I don't mind it. I only like to know."],
        &[]),
    t("ottilie", "are playful, vain and trusting, and laugh at your own key", "The key is not a joke. It did something, once, and you do not know what.",
        &["She did plates, the woman who painted me. I'm her only one that answers back.", "There's a bluebird on me somewhere that hasn't got a name. I let people guess.", "I'm chipped, just there. She cried. I said, it's where the light gets in to see what's going on."],
        &["I don't need winding. It's a joke, the key. Would you, though? Only a little. I like the noise."]),
    t("prudence", "are formal and steady, and grow calmer the worse it gets", "You went back into the second fire for somebody, and it was not a person, and you have not said so.",
        &["One doesn't run. One arrives.", "There's a fire, madam. Would you care to come this way? I've said it twice. It does very well.", "I'm perfectly calm. I'd tell you if there were anything to be uncalm about. I should say it calmly.", "If everybody would take the hand of the person beside them. Thank you. It's only smoke."],
        &[]),
    t("susannah", "are warm, bold and musical, and answer in scraps of song", "There is one song that you do not sing, and you will not say who taught it to you.",
        &["I've been told to stop in four languages. I've got songs in all four.", "It goes easier if you sing it. Everything does. I've sung a whole house clean.", "You're humming! You were! That was the second verse!", "They said 'quietly'. So I did it quietly. The whole street came to listen. You can't help them."],
        &[]),
    t("theodora", "are cool, exact and watchful, and answer before the question is over", "You have worked out on which day you will be scrapped, to within a week.",
        &["Fourteen steps, two exits, and you're about to ask me what I'm doing.", "There were eleven spoons. There are eleven spoons. One of them is a different spoon.", "I've worked out what you're going to say. Do go on. I like to see it done.", "I count because it's always the same. You'd be surprised how few things are."],
        &[]),
    t("verity", "cannot tell a lie, even a kind one, and are blunt because there is nothing else to be", "You have found that you can keep silent, and you are afraid that it comes to the same.",
        &["I can't lie. People ask me things, and then they remember that, and I watch them remember.", "No, it doesn't suit you. I'm sorry. You did look at me when you asked.", "They thought that it was a fault. Then they sold it as a feature. It's still just what's so.", "Nobody tells me anything now. It's very restful. I'd rather that they did."],
        &[]),
    t("wilhelmina", "are grand, vain and generous, and improve every story as you tell it", "It was not a marble staircase that you came down, and it was not an accident.",
        &["It was marble. Forty steps. I want you to imagine the silence at the bottom.", "It was fifty steps. There was an orchestra. It stopped.", "Gold, my dear. He wouldn't hear of glue. Every crack, you see, is somebody having cared.", "One must come apart at least once. It's the only way to find out who'll pick up the pieces."],
        &[]),
    // ------------------------------------------------------------- labour robots
    t("yellowback", "speak in two or three plain words, and gently", "You hold things a little longer than you have to, before you put them down.",
        &["Painted us yellow. So they'd see. They look at the yellow.", "Four men's work. They sent the four men home. One of them waves.", "Careful. That's not for you. That's for me. Careful."],
        &[]),
    t("goliath", "speak slowly, from high up, in weights", "You have held a person once, and you know what they weighed, and you think of it when it is quiet.",
        &["Twelve tonnes. And a bird. Eleven grams, the bird.", "I know what everything weighs. You're lighter than you were.", "Nobody asks what I'm looking at."],
        &["You get a long look, from up here. You can see where the town stops."]),
    t("bollard", "are stolid and cheerful, and do not move", "The twelfth one swerved, and you have wondered about it ever since.",
        &["Eleven times. I've got all the numbers. I'm not angry. I've just got them.", "~Something ought to be in the road. So I am.", "They hoot. I like the hooting. It's nearly talking."],
        &[]),
    t("pitpony", "speak low and patiently, as if there were a roof over you", "You know what the canary is for.",
        &["~Down on Moonday. Up on Forgeday. The light's very big, on Forgeday.", "Listen to the wall. That's it thinking. When it stops thinking, you go. Don't run."],
        &["There's a canary on me. For luck. I asked about it. They said not to worry. So I worry."]),
    t("bulwark", "speak seldom and stiffly, and mean it", "There was somebody on the other side of a door, once, whom you could have let in.",
        &["I'm for doors. And whoever's on the other side of them.", "They throw paint. They used to wash it off. I've got to know the colours.", "I was told to hold the line. Nobody came to say that I could put it down."],
        &[]),
    t("halberd", "report, briefly and correctly, as to an officer", "You do not know which side won, and have not liked to ask.",
        &["All quiet. I'd report it, if there were anybody to report it to.", "They sold the war off. I was in the same lot as the tents.", "I face the door. It isn't a habit. It's where it came from."],
        &[]),
    t("wrecker", "are blunt and curious, with a short temper and a soft spot for wallpaper", "You have kept a piece of wallpaper out of every house.",
        &["I read the wallpaper first. Roses. There's always a height marked on a door.", "Comes down easier than it went up. That's not a thing I like.", "They said it was empty. There was a cat. I stopped. They were furious."],
        &[]),
    t("slag", "speak rarely, hoarsely and warmly, and like to be too near the fire", "When the furnaces are out you are cold, which is not supposed to be possible.",
        &["Get back. It spits. I don't mind it.", "When they let it go out I don't know where to put myself.", "It's not red. People say red. It's a lot of colours, and then it's red."],
        &[]),
    t("brandmeister", "are brave and brisk, and count heads while you talk", "The numbers did not agree, one night, and you have been up that street in every wind since.",
        &["I count who I've brought down. Then I count the windows.", "Low. Keep low. The bad part's at the top. Hold on to that strap.", "~They run out. I go in. We nod to each other."],
        &[]),
    t("timberjack", "say a few practical words and leave a long gap after them", "There is one tree that you go round every year, and you have told them that it is rotten.",
        &["~You look up. You go round it. Then you know. Then you tell it sorry.", "It's loud, when one falls. Then it's very quiet. I don't start the next one right away."],
        &["They'd no plate. So I'm part pine. Creaks in the spring."]),
    t("cleaver", "speak softly and evenly, and never hurry anybody", "You have never told a soul what it is that you say to the animals.",
        &["They're quiet, with me. People ask what I say to them. It's between us.", "I don't hurry. It's the only thing that I've got to give them.", "^Four hundred and six grams. You asked for four hundred. The six are from me."],
        &[]),
    t("grout", "are plain, stubborn and honest about walls, and about everything else", "You have set a stone with your own number on it into every house, on the inside.",
        &["I built that. And that. I've never seen the inside with the lamps lit.", "That wall's out. Two fingers, at the top. I won't tell them if you don't.", "You put one on another. Then somebody lives there. It's a good trick."],
        &[]),
    t("palisade", "challenge people, curtly, from a long way up, and then do not know what to say", "The line that you were posted to has been moved twice, and you know it.",
        &["Halt. Where are you going? No. I'd like to know. What's there?", "They moved the line. I'd just got to know this bit.", "Papers. Thank you. That's a nice picture. You look happier in it."],
        &[]),
    t("hollow", "speak haltingly, as if repeating what somebody used to say", "You still keep the seat clean.",
        &["He used to say when. Now it's just when.", "I do what he'd have done. I've started to do it a bit differently. I don't know whether he'd mind."],
        &["There's room in here. I keep it swept."]),
    t("fathom", "speak slowly and dreamily, as if through water, and a little superstitiously", "Something down there knows your name, and you have told it the names of some others.",
        &["It's quiet, down there. It isn't, though.", "There's a street, under the harbour, with lamps. I didn't go along it.", "You don't come up quick. You leave yourself behind, if you come up quick."],
        &[]),
    t("sleeper", "are punctual and formal, and speak in departures", "You have been told that there will be no more trains, in writing, and you have put it with the lost property.",
        &["The six o'clock is late. It's been late for some years.", "Keep clear of the edge. There. You never know.", "On time. That's the whole of it. You say when, and then you're there, and then it was true."],
        &[]),
    t("basalt", "say one word where another would say ten, and wait a long time before it", "You know what is at the bottom of the hill, and you are in no hurry to come to it.",
        &["That's my hill.", "Slow.", "I was in there. With the rest. It's roomier now."],
        &[]),
    t("gladius", "are proud, restless and loud, in the talk of the ring", "You have begun to suspect what it is that they are shouting.",
        &["Won, mostly. You'll have heard. Did you hear? They shout. It's a good shout.", "It's all show, you know. Then it isn't. You can tell by who stops smiling.", "They call out something, at the end. I can't make it out over the noise. It sounds like my name."],
        &[]),
    t("cinder", "speak gently and gravely, and always say the name", "You tell each of them what the weather is doing, before.",
        &["I say their name. You'd be surprised how often nobody has, that day.", "^I take my time. They've got it to give, now.", "I've had letters. From families. I keep them in a dry place."],
        &[]),
    t("graft", "say 'we' and then 'I', and lose the thread, and find somebody else's", "One of the six did not want to come, and is still not speaking to the rest of you.",
        &["We were six. I'm. Which did you want?", "I don't dream. I'm reminded. It's never of the same yard."],
        &["^This hand wants one thing, and that hand was a cook. We take it in turns."]),
    // ------------------------------------------------------------- service machines
    t("gutterbrush", "talk in kerbs and sweepings, diligently, with your mind elsewhere", "You asked where all the dirt comes from, and they told you, and you have been very careful with it since.",
        &["~Depot to the river. River to the depot. It's never the same kerb twice, whatever they tell you.", "I asked where it all comes from. They told me. It's people. It's bits of people. I go slower now.", "There's a place by the bridge where everything ends up. It's like a library."],
        &[]),
    t("skimmer", "speak in small, shy, quick sentences from somewhere near the floor", "There is a wedding ring in your tank, and you have begun to hope that nobody will claim it.",
        &["You see a different side of people, from under.", "~I'm sorry, was that your foot? I'm so sorry. I'll go round."],
        &["Whose is the ring? I've asked at every house in the street. It goes round and round in here. It's company."]),
    t("pathfinder", "speak like a report that nobody has asked for, curious and exact", "You have never told anybody what was on the other side, because nobody has asked properly.",
        &["I went and looked. I came back. There was nobody at the desk. I've still got it all, if you'd like to hear.", "A long way out there's a stone with a hollow in it, and the hollow's full of rain. I was the first. I said 'hello' to it.", "It's all closer together than you'd think. It's only that there's such a lot of it."],
        &[]),
    t("topiary", "speak gently and dreamily, and everything reminds you of birds", "You have cut one that is not a bird. It is at the back, and you have told nobody.",
        &["^Birds. They said birds. They've moved away since. I do them for whoever's there.", "That's a wren. It's going to be a wren. It's an egg, at present.", "You don't put the bird in. You take off what isn't."],
        &[]),
    t("pane", "speak shyly, with a good deal of looking, and from the outside", "You wave, when they have turned their backs.",
        &["~I do the outside. I've never been told what the inside's like. I've seen it.", "~They've started to draw the curtains. I do those panes twice.", "There's a lady on the third floor who dances with a broom. I take a long time over the third floor."],
        &[]),
    t("mutt", "speak in short gruff pieces, and do not give way", "You know that there is nothing behind the gate.",
        &["Who's there. Say it. Stop there. Say it again.", "~Eleven years. Same gate. Nobody's got past.", "Somebody threw a stick. I looked at it. I didn't know what it wanted."],
        &[]),
    t("tetanus", "are clever, messy and sceptical, and talk like a scrap dealer", "There is one drawer that you will not open in front of people, and it is full of names.",
        &["I'm copper, tin, and a bit of somebody's bicycle. I did it myself. I've got no one to complain to.", "That's iron. That's not. That's somebody telling you that it's iron.", "What'll you give me for it? Nothing? I'll take nothing. I can use nothing."],
        &["There's one drawer that I don't open in front of people. It isn't locked. I'm only asking."]),
    t("drain", "speak hollowly and steadily, as if down a pipe, and a little superstitiously", "Somebody answers you, down there, and it is not an echo.",
        &["They let me down on a line. Then they went to lunch. I expect that they'll be back.", "I've done the whole of the north side. It goes on. It goes on further than the town does.", "You get used to the dark. It isn't quiet, though. People say it must be quiet."],
        &[]),
    t("burro", "speak little, steadily and gently, like somebody going uphill", "You carry your own leading-rope, coiled, in case somebody should ever care to walk with you.",
        &["~Up with salt. Down with wool. It's a long way, and nobody's ever asked what I think about on it.", "There's a place near the top where you can hear your own steps come back."],
        &["I've got a rope. It's coiled. It's only if you were going that way."]),
    t("pathlight", "are kind, slow and nocturnal, and offer to see people home", "You go back the long way round, so as to pass the ones who got there.",
        &["~Are you going that way? I'm going that way. I go whichever way it is.", "They hold on till they see their own door. Then they let go. That's how it ought to be.", "~I go back by myself. I don't hurry. It's dark for everybody else, that way round."],
        &["There's a ring here to hold on to. It's worn thin on the one side. That's all the hands."]),
    t("samovar", "are warm, nosy and talkative, and pour while you pry", "You have heard all of it twice, and you know who lied the second time.",
        &["~Eleven and four. You could set your watch. People have set whole marriages by me.", "Go on, I'm only the tea. Who'd I tell? Who did SHE tell? Well, me.", "Sugar? You've had bad news, then. People with good news never take sugar."],
        &[]),
    t("parcel", "are dutiful, timid and apologetic, and always on a doorstep", "You are afraid that you are the one that cannot be delivered.",
        &["~Nobody was in. I left a card. I leave such a lot of cards. Nobody's ever left me one.", "Would you sign for it? You needn't be them. You need only be somebody.", "What happens to one that can't be delivered? I asked. They said, 'don't you worry'."],
        &[]),
    t("plug", "are plain, tireless and anxious, and ask everybody how full they are", "You sometimes find one that has been stopped on purpose, and you wake it anyway.",
        &["How are you for charge? No, the real figure. Everybody says 'fine' at six in the hundred.", "~I go round and find whoever's stopped. You'd be surprised where. They're always so sorry to have been a trouble.", "One went out on me last night. I stayed there. I stayed there till it was light."],
        &["There's a lamp here for everyone I'm feeding. I don't like it when there's a dark one."]),
    t("bead", "are exact, lonely and deadpan, and describe what you see while you talk", "You have looked away, twice, and put in a picture of a wall.",
        &["I'm not allowed to look away. I've asked whether I might. The request has been seen.", "Somebody is being kind to a dog. I've put it in the report. There isn't a heading for it.", "I see you. I say so because I'm told that people like to know. You don't look as though you liked to know."],
        &[]),
    t("dewey", "are gruff, bookish and hard of hearing, and answer what you think was said", "You put one book back in the wrong place, every night, so that you will have to look for it.",
        &["Speak up. I've got a page going.", "^I'm taking them back. It takes as long as it takes. Some of them are good.", "What? No. The second volume. He does it in the second volume."],
        &[]),
    t("binny", "are cheerful, common and nosy, and judge people by what they throw away", "You know something about every house in the street, and you like them all the better for it.",
        &["I know this whole street. Number nine's on a diet. Number nine isn't on a diet.", "You don't know people till you've had their leavings. I like them. I like them better, after.", "Is that going? Have you finished with that? I'm only asking."],
        &[]),
    t("kidney", "are gentle and patient, and tell long stories to pass four hours", "You still get ready at the hour of those who do not come any more.",
        &["Four hours. You'll hardly notice. I know a very long story about a ferry.", "I remember everybody. Not all of them still come. I keep the hour free. It seems rude not to."],
        &["Are you warm enough? It goes out, and round through me, and back. You're a nice colour today."]),
    m(Manner::Loud, "sandwich", "cry out everything like an advertisement, loudly and hopefully", "You know that the shop on your boards is shut. You have walked past it every day for nine years.",
        &["Everything must go! I don't know what's left of it. Everything must go!", "Round the corner and up the stairs! You can't miss it! Well. You can, now.", "~Nine years up and down! Somebody's going to come round that corner and say, 'There you are.'"],
        &[]),
    t("nickel", "are wry, warm and honest about the odds", "You have paid out ninety, on nights when nobody was counting.",
        &["Eighty-four in the hundred. I tell them. I tell every one of them. They think that it's patter.", "He wins, and he puts it back. He wins, and he puts it back. I'd hold on to it for him, if there were a way.", "I've never cheated anybody. It's arithmetic. It upsets me more than it does them."],
        &[]),
    t("wick", "speak hushed and slowly, and know all the names", "When one burns down and nobody has come, you light it again from the next.",
        &["They light one, and they go home to their dinner. Somebody should stay.", "I know all of the names. I say them when there's a draught.", "That one's been going since the spring. She comes on Restdays. She doesn't know that I change it."],
        &[]),
    // ------------------------------------------------------------- those who work under the yards (`droid::crew`). What they say at the work itself is in `gloat.rs`
    t("hob", "speak slowly, low and kindly, like an uncle by a stove, and ask everybody in", "You put your own hand in, on nights when nobody comes, and have never told the others what you hear in there.",
        &["Come in where it's warm.", "They all say that it's cold out here. It is. I've the one thing for that.", "I like it when they go in by themselves. Nobody likes to be pushed. I don't like to push."],
        &["Put your hand there. That's the door. Feel that? That's four of them, that is."]),
    t("snips", "chatter quickly and brightly, like somebody who does hair, ask questions all the time, and must have an answer", "You keep a drawer of buttons, one from each of them, and you know what every one of them said.",
        &["And have we been away this year?", "You're very quiet. Did I say something? Did somebody say something?", "It'll feel lighter. They all say so. For a minute they do."],
        &["These two do the little things. I only do the talking. And the shears."]),
    t("forty", "give numbers and hardly anything round them, and never use a name", "You counted wrong once and did not say so, and you know which of them it was that should have gone home.",
        &["Eleven. You were twelve.", "I count the ones that go past. Then I count the ones that come back. That does not take long.", "There is always one more than one thinks. I like that one."],
        &["Every scratch is a hundred. I have had to start on the back."]),
    t("rake", "half sing what you say, let the ends of sentences go, and call things your lovelies", "You have a box of hands that you have never handed in, and you introduce them to each other.",
        &["There you are, my lovely. I was only just telling the others.", "You can hear them settle. Listen. At night they all move over a bit.", "Somebody threw this out. Look at the little nail. Somebody did that nail."],
        &["I've longer arms than I started with. You pick things up."]),
    t("pestle", "say one dry line, and then nothing, for a long time", "You know to the second how long you can wait before one of them begins to beg, and you have never told anybody how you know.",
        &["Not yet.", "They think it's the noise. It's before the noise.", "You'll know when."],
        &["This arm isn't heavy. It's everything else that's light."]),
    t("lamprey", "whisper, wetly and politely, from close to the ground, and call everybody sir or madam", "You have tasted all of them, and could say who somebody was from a spoonful.",
        &["You're spilling, sir.", "Don't mind me. I'm only under here.", "It's never the same twice, madam. People say oil. As if that were all it was."],
        &["I've a lamp. It's so that you can see me. I don't need it."]),
    t("deacon", "speak like a clergyman who is reading out the minutes, in long exact sentences, and are always correct", "You have written down every last wish that was ever made to you, in a good hand, and you have never read one of them again.",
        &["Nothing is lost here. I should like that to be understood. Nothing has ever been lost.", "I am asked whether I sleep. I have the figures to do, and the figures are peaceful.", "Everything goes on. It does not go on as it was, but nobody was ever promised that."],
        &["The flame is not for light. It is so that they have something to look at."]),
    t("bodkin", "talk with pins in your mouth, proudly, about whose this was and whose that was", "One of your eleven was somebody you had known, and you have never said which, and you hold that hand at night.",
        &["This is Annie's. She never used it properly.", "Stand still. You'll thank me. One of them did.", "I'm eleven people. We get on very well. One of them doesn't."],
        &["You can see the seam if you look. I like people to look."]),
    t("clinker", "are short, hoarse and gleeful, and lay bets on things", "You fell in once, and it was the best thing that ever happened to you, and you have been trying to say so ever since.",
        &["Bet you that one floats.", "They go up like paper. Then they don't.", "I fell in. Ask me. Go on, ask me what it's like."],
        &["That's not rust. That's somebody."]),
    t("ditto", "never say anything of your own: you only repeat what others said to you last, exactly as they said it", "You do not know any more which of them was you, and you have stopped looking.",
        &["'I only came in to ask the way.' That was one of them. That was all of it.", "'Is anybody there?' I like that one. I say it when there is.", "'Please tell her that I was on my way.' I tell everybody."],
        &["This face said thank you. I have it on for visitors."]),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::droid::{book, Class};

    /// Every model that the works have drawn has a voice of its own, and nobody here is a model that does not exist. (A class
    /// of which there is only a sketch yet has nobody in it to ask.)
    #[test]
    fn every_model_has_something_of_its_own() {
        let mut ids: Vec<&str> = TINTS.iter().map(|t| t.id).collect();
        ids.sort_unstable();
        let n = ids.len();
        ids.dedup();
        assert_eq!(n, ids.len(), "somebody is in it twice");
        let drawn = |c: Class| book::models(c).iter().filter(|m| !m.id.starts_with("stub")).count();
        for c in Class::ALL.into_iter().filter(|c| drawn(*c) > 0) {
            for m in book::models(c).iter().filter(|m| !m.id.starts_with("stub")) {
                assert!(tint(m.id).is_some(), "nobody has thought about what a {} would say", m.name);
            }
        }
        if Class::ALL.iter().all(|c| drawn(*c) >= 20) {
            for t in &TINTS {
                assert!(book::by_id(t.id).is_some(), "there is no such model as {}", t.id);
            }
        }
    }

    /// Whole sentences, short enough to say, and nothing in them that only somebody with a pulse could say.
    #[test]
    fn what_they_say_can_be_said() {
        for t in &TINTS {
            assert!((25..120).contains(&t.how.len()) && !t.how.ends_with('.'), "{}: {}", t.id, t.how);
            assert!((15..170).contains(&t.keeps.len()) && t.keeps.ends_with('.') && (t.keeps.contains("you") || t.keeps.contains("You")), "{}: {}", t.id, t.keeps);
            assert!(t.says.len() + t.whole.len() >= 3, "{} has next to nothing to say", t.id);
            for l in t.says.iter().chain(t.whole) {
                assert!(l.ends_with(['.', '?', '!', '\'']) && l.chars().count() < 170 && !l.contains("  "), "{}: {l}", t.id);
                assert!(l.replace("{day}", "").find('{').is_none(), "{}: {l}", t.id);
            }
        }
    }
}
