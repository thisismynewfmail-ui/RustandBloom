//! What each of the nine peoples tells itself: how it came here, what it believes, what one does not do, what one says, what
//! is done on which day, and the stories children go to sleep with. `annals.rs` chooses among it, so that no two worlds tell
//! it alike; a language model may write its own. `{seat}` is the capital, `{hero}` and `{town}` are theirs.

use super::telling::Lines;

pub struct Creed {
    /// a sentence or two
    pub origin: Lines,
    /// begins with `that`
    pub belief: Lines,
    /// follows `it is wrong to`
    pub taboo: Lines,
    pub sayings: Lines,
    /// follows a day: `on the first of Thaw they ...`
    pub customs: Lines,
    pub tales: &'static [(&'static str, &'static str)],
}

pub const CREEDS: [Creed; 9] = [
    // ---- Hearthvale
    Creed {
        origin: &[
            "They say they were sown. Somebody walked over the valley with a sack, and where a handful fell on good ground there was a village by the summer, with its hedges already laid",
            "The first of them woke in a field with the plough beside them, and it was their plough: it had their hands worn into it. They finished the furrow before they asked one another any questions",
            "They came out of a hill, by a door that was shut behind them, blinking, in their Restday clothes. The hill is known. Nobody ploughs it, and it is the greenest there is",
        ],
        belief: &["that the soil listens, and that it has a good memory", "that nothing is ever thrown away, only put where it is wanted", "that whoever feeds you may ask you for something, and that nobody has asked yet"],
        taboo: &["count people aloud after dark", "leave a table while there is still bread on it", "thank a scarecrow", "plant anything in a straight line without spoiling the last one"],
        sayings: &["Bread first, then the news.", "A fat year is only a long look.", "The hedge knows who planted it.", "Good fences face the right way.", "Never name the pig.", "You can hear the barley if you owe it something.", "Late frost, early prayers.", "The last sheaf has a face.", "A dry well is still a hole.", "Everybody's somebody's harvest.", "Shut the gate. No, the other side of it."],
        customs: &[
            "carry the oldest person in the village once round the fields in a chair, and ask them politely whether they would like to stay another year",
            "bake one loaf that is not eaten, and set it on the boundary stone, and are not seen to look back",
            "turn every scarecrow to face the house, for one night",
            "eat out of doors at one long table, and leave the place at the far end laid, with the good knife",
            "wash the plough, and apologise to it",
            "send the children to knock at every door and be given something with a stone in it",
        ],
        tales: &[
            ("The Woman Who Counted the Sheep", "There was a woman at {town} who could not sleep, and so she counted her sheep. There were forty. The next night there were forty-one. She thought she had made a mistake, and counted again, and there were forty-one, and one of them was counting too.\n\nShe was a sensible woman. She went out in the morning and looked at each of them, and each of them was a sheep. So she sold one. That night there were forty-one.\n\nShe sold ten. There were forty-one. She sold all of them, and lay down in the quiet, and shut her eyes, and there they stood at the gate, forty-one of them, and she could see now that they were not looking at the grass.\n\n\"What do you want?\" she said.\n\n\"To know whether you are asleep,\" said the last of them. \"We cannot begin until you are all asleep.\"\n\nThat is why at {town} there is always somebody awake. They take it in turns. It is your aunt tonight. Go to sleep."),
            ("The Good Tenant", "A man rented a field at {town}, and nobody could tell him from whom. The rent was one sack in ten, left at the corner by the oak, and in the morning it was gone. It was the best field anybody had ever seen. It did not want dung. It did not want rain. It gave three crops, and he grew fat, and his children had all their teeth.\n\nOne autumn he thought: what if I left nine sacks in a hundred, and not ten? In the morning they were gone, and there was one shoe in the place of them. It was his youngest's.\n\nHe ran home. She was in her bed, asleep, with one foot out of the blanket and nothing the matter with her. But the shoe had been mended, and mended well, and it was a size larger than it had been.\n\nHe paid the ten ever after. And in the spring, says the story, it fitted her."),
        ],
    },
    // ---- the Crownlands
    Creed {
        origin: &[
            "They came by water, in white boats, with their names embroidered on their cuffs. The boats were gone in the morning. The names have been in good order ever since",
            "The first king of them stood up from a table that had been laid for a thousand, and proposed a toast to whoever had laid it. Nobody answered. It is still drunk at every coronation, and there is still a pause",
            "They were an army, they say, and had won, and could not find anybody who remembered against whom. So they hung up their swords, and the hall grew round them",
        ],
        belief: &["that a name well kept holds up the roof", "that there is a table somewhere at which everybody has a place, and that the places are in order", "that whatever looks at one from a mirror has seen one before"],
        taboo: &["refuse a toast", "ask a lady what became of her sisters", "sit in the ninth chair", "bury anybody without gloves"],
        sayings: &["Bow lower; it is counting heads.", "A debt of honour gathers no dust.", "Good manners cost nothing, and are itemised.", "The rose does not ask who prunes.", "Blood will out; keep a basin.", "One is always announced.", "Never be the last to leave, nor the first to be fetched.", "Every portrait has a back.", "A title is a handle.", "The best families are kept together."],
        customs: &[
            "read the names of all who ever held {seat}, and one that nobody has heard of, and bow at that one a little longer",
            "walk to the river in masks, and throw in a glove for everybody who will not see the year out; it is considered poor taste to throw one's own",
            "change places with their servants from noon to midnight, and are never quite sure afterwards that everybody has changed back",
            "drink to the Host, standing, with their backs to the door",
            "bring their children to be measured and weighed at the cathedral; there is a ribbon for the largest",
            "forgive one another's debts, aloud, and write them down again in the morning",
        ],
        tales: &[
            ("The Guest at the Ninth Chair", "The Duke of {town} gave a dinner for eight, and his steward, who could not count, laid it for nine. When they had sat down there was nobody in the ninth chair. When they had finished the soup, the soup in the ninth plate was finished.\n\nNobody remarked upon it. One does not. The Duke had the fish served to it, and then the birds, and the lady beside it said afterwards that she had never been listened to so well. Over the pears it was asked, for politeness, whether it had come far.\n\n\"No,\" it said. \"I live here. I was wondering when you would ask me to sit down.\"\n\nIt was charming. It knew everybody's grandmother. When the candles were low it rose, and thanked them, and begged leave to return the invitation, and all of them, being well brought up, said that they would be delighted.\n\nThe chairs at {town} are gilt, and there are nine of them. It is not known where the eight dined, or on what. The Duke's gloves came back, cleaned."),
            ("The Princess Who Would Not Be Painted", "She was the most beautiful woman in {seat}, and she would not be painted. Nine masters came, and she sent them home with a purse each. \"It takes something,\" she said. They laughed at that in the kitchens.\n\nSo the king, who loved her, had a door cut behind the tapestry, and a man set behind the door, and for a year he drew her as she sat and sewed. Every day she was a little paler. She said that she could not get warm. By the spring one could see the needle through her hand.\n\nThe picture was finished on a Wellday. They took down the tapestry and there it stood, and it was so like that her own dog went to it. The chair in front of it was empty. There was sewing in it.\n\nIt hangs in {seat} to this day. If one stands before it long enough she breathes; and those who have worked there longest say that she has very nearly finished the hem."),
        ],
    },
    // ---- Meridian
    Creed {
        origin: &[
            "Everybody in the city came from somewhere else, and nobody can say where. The oldest paper there is, is a lease; it is signed by eleven hundred people, on one morning, in one handwriting",
            "There was a street, with the lamps lit, and a tram standing in it with the doors open. They got in. When they got out they had jobs",
            "The city says that it was founded by a railway company. There has never been any railway to anywhere, but the company still holds its meeting every year, and the minutes are kept, and are blank",
        ],
        belief: &["that somebody somewhere has a plan, with all of this on it, to scale", "that one is worth what somebody would pay to have one back", "that it cannot happen here, because it would be in the papers"],
        taboo: &["talk to anybody in a lift", "read the small print aloud", "ask what the thirteenth floor is for", "look at your number twice in one day"],
        sayings: &["Read the lease.", "If it's free, look behind you.", "The lights are on. Somebody's paying.", "Nobody walks in the park because of the view.", "Mind the gap. It minds you.", "Everything's insured but you.", "A quiet neighbour is a quiet neighbour.", "The first train is always full.", "Hold the door. Not for that.", "You get used to the hum."],
        customs: &[
            "stop every tram for one minute at noon; nobody has ever put up a notice to say why",
            "leave their old furniture in the street, and in the morning it has been taken, and sorted",
            "pay their water rates in person, in the hall with no windows, and are given a sweet",
            "ride the lifts to the top of the tallest building and shout out what they want; there is a box for suggestions",
            "count themselves, on a form; it is a holiday, and there is a parade, with an empty float at the end of it",
            "change their locks, and laugh about it",
        ],
        tales: &[
            ("Apartment Nine", "A man rented a flat on the ninth floor of a house in {town}. It was cheap, and it had a window. The agent said, \"The one next door is empty.\"\n\nThe first night he heard a chair pushed back behind the wall, and then water running, and somebody cleaning their teeth. He rang the agent. \"It's empty,\" said the agent. \"It's the pipes.\"\n\nHe got used to it. It got up when he got up. It had the same wireless programme on, a second or two late. After a month he said good night to it, and something knocked, twice, politely. He thought: well, it's company.\n\nThen he was offered a better place, across the river, and packed. That evening he heard a suitcase shut, behind the wall. In the morning he stood in the corridor with his two bags, and locked his door, and the door of number nine opened, and somebody came out with two bags, and locked it.\n\nThey went down in the lift together. Nobody says a word in a lift. On the ground floor the agent was waiting, with a young couple. \"The one next door is empty,\" he was saying."),
            ("The Last Tram", "The last tram from {town} is at ten past one, and it is never on time, except once. A nurse who was going home got into it, and sat down, and it left at ten past one exactly, and that ought to have told her.\n\nThere were eleven others. They all had their hands in their laps. At every stop the doors opened, and nobody got out, and one more got in, and every one of them had a ticket, and the tickets were all punched in the same place.\n\nShe had only a season card. The conductor looked at it for a long time. \"This is valid until the end of the month,\" he said.\n\n\"Isn't that all right?\" she said.\n\n\"For you,\" said the conductor, and stopped the tram, between two stops, on the bridge, and helped her down with a hand like a coat hanger in a glove. She walked the rest. It took her until morning.\n\nThe others were in the paper, one after another, with their pictures. It was a week before she looked at her card again. It is always the end of some month."),
        ],
    },
    // ---- Kurogane
    Creed {
        origin: &[
            "Nobody asks. The oldest record in the city is an error message, and it says that the backup was restored",
            "They came up out of the ground, the story goes, by a stair that had a ticket gate at the top. Some of them still have the ticket. It says: return",
            "The city was there first, lit up, in the rain, with all its shutters down. In the morning they had the keys in their pockets, and a shift to go to",
        ],
        belief: &["that somebody is watching, and that it is worth knowing who pays them", "that whatever can be copied has been", "that the rain is only what is left over when something very large has been cooled"],
        taboo: &["ask an advertisement how it knew", "wear somebody else's face to a funeral", "unplug anything that has its light on", "say a price in the dark"],
        sayings: &["Smile. It's logging you.", "Everything's for sale, and somebody's bought it.", "If the noodles are free, you're the broth.", "Trust the man who shows you the back of the machine.", "Neon doesn't mean open.", "One face for the street, one for the lift.", "The cheap ones have your mother's voice.", "Pay cash. Limp.", "It never crashes. That's how you know.", "Keep the receipt; it's the only proof you were here."],
        customs: &[
            "switch off every sign in the city for the length of one song, and look up, and are always surprised at how near it is",
            "float a paper lamp on the canal for every number that no longer answers; some of them ring",
            "swap shoes with a stranger, and wear them until they pinch",
            "eat standing, in silence, with the shutter half down, because the first of them did",
            "delete one thing that they will need",
            "queue all night outside a door that has never opened; there is soup",
        ],
        tales: &[
            ("Lost Property", "There is an office for lost property under the station at {town}. It is open for an hour, at four in the morning. A courier went there for an umbrella.\n\n\"What colour?\" said the man.\n\n\"Black.\"\n\nHe went away among the shelves and came back with a box. In the box there was a black umbrella, and a school cap with her name in it, and a tooth on a thread, and a voice, in one of those old recorders, that said: \"Hurry up, we'll miss it.\" It was her brother's. She had not had a brother. She remembered him quite well.\n\n\"Sign here,\" said the man.\n\n\"What if I'd only come for the umbrella?\"\n\n\"People do,\" he said, \"mostly,\" and he looked at the clock, and began to put the lid on, slowly, so that she had time to make up her mind.\n\nIf you see a courier in {town} with a boy's cap on, let her go first at the crossing. There are two of them."),
            ("The Quiet Model", "A widower in {town} bought a secondhand housekeeper from under the bridge. It had one eye, and it cost him a week's pay. It cooked, and mended, and in the evenings it sat across from him, and it never once told him that it understood.\n\nAll the others on the staircase had talking ones. After a year he said to it: \"Haven't you a voice?\"\n\nIt went to the drawer and got the leaflet, and put its finger on a line. It said: This model has had its voice removed at the request of a previous owner.\n\n\"What did you say to him?\" said the widower.\n\nIt thought about that. Then it went to the window, and breathed on the glass, which it ought not to have been able to do, and wrote with one finger, quite small, a date.\n\nHe looked at it for a while. It was a Thursday. It was not that Thursday, nor the next. \"Well,\" he said, \"there's time for supper.\""),
        ],
    },
    // ---- Grauholt
    Creed {
        origin: &[
            "They were left behind by a war. They held the wall, and nobody came to tell them that it was over, and so it is not",
            "They dug themselves out. The oldest graves in the land are theirs, and they are open, and the earth lies on the outside",
            "A bell rang in the wood, for nine days, and they walked towards it from all sides, in iron, without speaking. There was no bell. There was a clearing the size of a town",
        ],
        belief: &["that something is owed, and that it will be asked for in person", "that the dead are not gone but have been posted elsewhere", "that God is a good officer, and does not explain"],
        taboo: &["whistle between the bells", "turn a mirror to a sleeping man", "burn a coffin that has not been used", "ask a sentry what he heard"],
        sayings: &["Stand up straight. It saves the measuring.", "The wall is only as thick as the watch.", "Every grave is a trench if you wait.", "What is not nailed down has been warned.", "A short prayer and a long nail.", "Iron remembers.", "The crow does not apologise.", "Winter is an order.", "Light one candle. They can count two.", "He who sleeps at his post wakes at another."],
        customs: &[
            "call the roll of the dead from the abbey steps, and wait after every name for as long as it takes to answer",
            "bar the gates from the inside and from the outside, and post a guard on both",
            "carry an empty coffin through every street, and each house puts in something it can do without; it is buried full",
            "sharpen everything in the house that has an edge, and lay it out on the table, and look at it",
            "hold their breath, all of them, for the ninth stroke of midnight",
            "burn a man of straw that has been sitting at table with them since the harvest",
        ],
        tales: &[
            ("The Sentry at the North Gate", "There was a sentry at the north gate of {town} who was told to stand there until he was relieved. It was the winter of the long siege, and the man who should have relieved him was dead, and so was the man who should have sent him.\n\nHe stood. In the spring they opened the gate, and went in and out, and he let them by, and looked over their heads. They brought him soup. They brought him a wife, in the end, and she stood beside him. When the captain said to him, \"Man, go home,\" he said: \"You are not my relief.\"\n\nHe grew old. They built a box round him, because of the rain. When he was past eighty there came a man up the road from the north, at dusk, in the old coat, walking as if he had walked a long way, and he stopped at the gate, and gave the word. Nobody living knew it. The sentry knew it.\n\n\"Anything to report?\" said the man.\n\n\"All quiet,\" said the sentry, and went home, and died in his bed, that night, like anybody.\n\nThe other one is still there. Nobody has seen him eat. When you go out by the north gate, child, you say good evening to him, and you do not ask him how long."),
            ("Nine Nails", "A carpenter at {town} was woken at night by a knock, and there stood a lady in grey, veiled, who wanted a coffin by the morning. \"For whom?\" he asked. \"I have not settled that,\" she said.\n\nHe made it. It wanted nine nails. In the morning he had only eight, and he was an honest man, and told her so. \"Then it will not hold,\" she said, \"and that is on your head,\" and she paid him, and had it carried off.\n\nA year later there was another knock. It was the same lady, and behind her in the lane was the coffin, standing on its end, with the lid ajar. \"It has been coming home,\" she said. \"I put them in, and they come home. There was not one of them that would lie still. You owe me a nail.\"\n\nHe had it by him. He had carried it for a year. He held it out to her. \"Oh no,\" she said. \"You drive it. I will hold the lid. Get in and show me where.\"\n\nThey say he was a small man, and went in easily. And that it has held."),
        ],
    },
    // ---- Yukimori
    Creed {
        origin: &[
            "There was snow, and in the snow there were footprints, and at the end of the footprints there they stood. Nobody has ever found where the footprints began",
            "They were asleep, and a light went by behind the paper of the door. They slid the door open, and there was the valley, with the frost on it. The house was not there when they looked round",
            "A crane carried them, one at a time, in a cloth. It is not said what the crane was made of. The oldest of them remembered that it clicked",
        ],
        belief: &["that everything which is looked after for long enough looks back", "that the snow comes to cover something, and is only being kind", "that one is a guest, and ought to have wiped one's feet"],
        taboo: &["step on a threshold", "speak first to anybody standing in falling snow", "sweep towards the door after dark", "mend a cup without thanking it"],
        sayings: &["The quiet bough carries the most snow.", "Bow to the empty room.", "A guest is a clock.", "Who sweeps at dawn reads the night.", "The kettle knows.", "Even the well is only borrowed.", "Do not call it by its name; it will come tidily.", "Paper walls, stone manners.", "One footprint is a question.", "What melts was listening."],
        customs: &[
            "leave the outer door open for one night, with tea, and a clean cushion, and lie awake",
            "burn everything that was mended during the year, and beg its pardon, and keep the ashes for the garden",
            "sweep the whole street before dawn, and read what has been walked in it, and sweep that",
            "write the name of somebody they have wronged on a strip of paper, and tie it to a tree, where all of them can be read",
            "sit up with the oldest things in the house, for it is the night when they may ask for a rest",
            "float their dolls down the river, facing upstream, so that they need not see",
        ],
        tales: &[
            ("The Guest Who Wiped His Feet", "An old couple lived above {town}, and in the great snow somebody came to the door. He was tall, and had a straw hat, and did not say good evening. But he wiped his feet, one after the other, for a long time, and so they let him in.\n\nHe sat by the hearth. He did not hold his hands to it. The old woman gave him rice, and he looked at it with great attention, and gave it back to her, arranged. When they lay down he was still sitting there, very straight, and there was a sound from him like a loom in another house.\n\nIn the morning he was gone. There was wood cut, for a year. The roof had been mended. The old man's bad knee, which he had not mentioned, had a small neat seam in it, and did not hurt.\n\nThey left the door open every winter after that. He never came again. But when they were very old, and had begun to be afraid, there were two pairs of footprints to be seen in the snow one morning, coming down from the mountain as far as their gate, and four pairs going back. All four had wiped their feet."),
            ("The Teapot That Was Tired", "At {town} there was a teapot that had been in one family for ninety-nine years. It had a chip in its spout and gold in its cracks, and nobody would have dreamed of using another.\n\nOn the last night of the year, when old things may speak, it said: \"I should like to stop.\"\n\nThe daughter of the house was the only one awake. \"Have we treated you badly?\" she said.\n\n\"No,\" it said. \"That is what makes it difficult to ask.\"\n\nShe thought about it. She wrapped it in her winter scarf, and carried it up behind the shrine, where there was a hollow under a cedar, and laid it in, and swept the snow over. It was still warm. \"Thank you,\" it said. And then: \"There is one more thing. The others will not say so, for they are polite. But the house is a hundred next year.\"\n\nThey live by the river now, in a new one. It creaks. They tell it that it will get used to them."),
        ],
    },
    // ---- the Deepworks
    Creed {
        origin: &[
            "They broke through from below. They had been digging down, they say, and came out on a hillside at noon, and have not trusted a direction since",
            "The lift stopped, and the door opened, and it was the wrong level. They have been on it for six hundred years, and the lift has not come back, though one hears it",
            "The mountain was hollow when they got there, and lit, and there were helmets on the pegs. There was one for everybody",
        ],
        belief: &["that there is always a level under the last one, and a shift working on it", "that whatever one takes out of the rock is written down against one", "that the mountain is asleep, and is paid to be"],
        taboo: &["say 'last' of anything below ground", "knock on rock more than three times", "bring a clock down", "leave a lamp lit where nobody is working"],
        sayings: &["Knock first.", "It's only dark until you've paid for it.", "Every prop's a promise.", "Up is a rumour.", "Drink the wages before the wages drink you.", "If it's warm, it isn't rock.", "Nine down, eight up, say nothing.", "A good seam runs away from you.", "Tally on, tally off.", "Mind your head; somebody has to."],
        customs: &[
            "send a cage down to the bottom level with beer in it, and bring it up in the morning, empty, and rinsed",
            "hang up the lamps of those who are still down there, and light them, and drink until they go out",
            "let the youngest apprentice give the orders for a day, and carry them out, however bad",
            "put their ears to the wall, all at once, on a whistle, and write down what they hear; it is read out, and it is always the same",
            "pay every debt in coin, across one table, and fight until midnight about the change",
            "take off their helmets for the mountain, one by one, and tell it what they have had out of it that year",
        ],
        tales: &[
            ("The Tenth Man on the Shift", "At {town} they went down nine to a shift. The banksman counted nine tallies off the board, and nine men into the cage, and that was that. One night, at the bottom, they sat down to their bread, and the foreman looked along the wall and there were ten lamps.\n\nHe did not say anything. You don't. He looked at each of them and knew each of them: Hask, Viggo, both Rusks, the lad. Ten. They worked the shift out, and it was the best shift there had ever been. They cut twice what was wanted. Whenever he looked round there was somebody just putting down a pick.\n\nAt the end they went up. The banksman hung up nine tallies. \"All out,\" he said. The foreman counted lamps. There were nine.\n\n\"Who's still down?\" said the foreman.\n\n\"Nobody,\" said the banksman. \"Nine down, nine up.\"\n\nThey stood in the light and looked at each other, and every one of them was thinking the same thing, and nobody said it. But from that day they have paid a tenth wage at {town}. It's put on a ledge at the bottom, on Fridays. It's always gone. And whoever you go down with, you never, never ask him whether he remembers his mother."),
            ("The Miller's Daughter and the Deep", "She lost her ring down the old shaft at {town}, and leaned over, and shouted after it, the way you would. \"Give it back!\"\n\n\"Which?\" said the shaft.\n\nWell, she thought about it. She was a miller's daughter. \"The gold one,\" she said, though it had been brass, and up it came, spinning, and landed in her palm, gold, and warm, and heavy as a frog.\n\nShe went every night after that. She lost a tin spoon and got a silver one. She lost a glass bead. She had a dowry by the spring. And every time it was \"Which?\", in the same voice, very patient, like a man with a pencil.\n\nThen she had a child, and the child was sickly, and small, and cried. And one night she stood at the shaft with it, only to be out of the wind, she always said, only to be out of the wind.\n\nIt was a fine, big, quiet boy that she brought home. He was heavy, for his size. He never cried once. He grew up to be the best miner they had, and when he was asked how he always knew where the seam was, he used to say: \"It's only going home.\""),
        ],
    },
    // ---- the Saltmarch
    Creed {
        origin: &[
            "They were washed up, a boat at a time, from ships of every sort, and not one of them could remember going aboard. The figureheads all had the same face",
            "They were thrown back. That is what they say, and will say no more about it, except that it was a good throw",
            "They followed a light, and it was not a lighthouse. There is a rock at the mouth of the bay with nine hundred names on it, and the last of them is not finished",
        ],
        belief: &["that the sea is only the lid", "that everybody has one drowning, and may lend it", "that the tide goes somewhere, and somebody is standing there with a bucket"],
        taboo: &["whistle on a pier", "count a catch before it is ashore", "take off a drowned man's boots", "turn one's back on the water to say goodbye"],
        sayings: &["The sea keeps nothing. It sorts.", "A calm is somebody listening.", "Tie it twice and tell it once.", "Salt the step.", "If it's laced, leave it.", "Gulls know, and they'd sell you.", "There's always one more on the rope.", "A clean boat's a bad sign.", "Red sky, haul. Green sky, pray.", "We're all of us on a line."],
        customs: &[
            "row out with a table and two chairs, and let the table go, and the chairs, and are home before the turn of the tide",
            "wear their coats inside out from dawn to dusk, so that what knows them will not",
            "bring in everything that has been left on the lines, and leave out one good shirt, with the arms tied",
            "drink the health of the drowned, by name, and stop when somebody answers",
            "paint an eye on anything that floats, and a second one, shut, below the waterline",
            "salt every doorstep, every cradle, and the mayor",
        ],
        tales: &[
            ("The Long Line", "Old Mudge of {town} set the longest line there ever was. Nine hundred fathoms, he said, and a hook to every one. He let it down off the shelf at slack water and lit his pipe, and in an hour it went taut.\n\nHe hauled. He hauled the whole night. There was a cod on the first hook, and on the second, and by the hundredth he had to stand on them. And then there was a boot. And then there was a coat, buttoned. And then for a long time there was nothing on the hooks at all, but they were all of them clean, and sharper than he had made them.\n\nTowards morning he came to the last hook. There was a pipe on it. It was a good one, briar, still warm in the bowl, and it was just like his own but for the bite marks.\n\nMudge sat and looked at it. Then he put the line over the side again, slowly, hand over hand; and before the last of it went he took his own pipe out of his mouth, and knocked it out, and hung it on the hook. It seemed only civil.\n\nIt was a fair exchange, he always said. But he never got the other one to draw properly. It pulled the wrong way."),
            ("The Bride of the Low Tide", "A woman of {town} married a man who came up the beach at low tide with his shoes in his hand. He was handsome, and he paid his way, and all she ever had to say against him was that the bed was damp.\n\n\"Where are your people?\" they asked him. \"Out,\" he said.\n\nThey had seven good years. He mended nets so that you could not find the mend. He never went out with the boats. He would stand on the hard and tell them where to go, and that was where the fish were. And every night at the turn of the tide he got up, and went to the door, and opened it, and said: \"Not yet.\"\n\nOne night he was very tired, and slept. It was she who heard the tide turn. There was a knock. She was a kind woman, and it was raining. She opened the door, and said: \"Come in, all of you, you must be soaked.\"\n\nThere is a green stain on the walls of that house, as high as the lintel, and it never dries. They say it was a very good party. The boats of {town} still go where he told them to; and at low tide, a good way out, one can see smoke from a chimney."),
        ],
    },
    // ---- Ossuun
    Creed {
        origin: &[
            "They were bones first. The sun looked at them for a long time, and out of politeness they got up",
            "They built the ninth step, and found that there were eight below it, and that somebody had left the bread out",
            "They were carried across the sand asleep, in jars, and the jars were set down in rows, and one morning the lids were off. The jars are still there. They are of all sizes",
        ],
        belief: &["that the dead do the listening, and ought to be given something to listen to", "that a wall without an ancestor in it will not stand", "that the count was begun before there was anybody to be counted, and will be glad to finish"],
        taboo: &["leave a jar without its lid", "step on a shadow at noon", "build with a stranger's bones", "ask the well how deep it is"],
        sayings: &["Speak well of the wall; it is family.", "The sun keeps the ledger.", "Sand forgives. That is the trouble with it.", "Nine steps up, and one looks back.", "A full jar makes no sound.", "Give the dead the good chair.", "The reed that bends has been asked.", "He who hurries arrives alone.", "Water has an owner.", "What the desert gives back, it has read."],
        customs: &[
            "take their grandparents out of the wall, wash them, tell them the news, and put them back in a different order so that they will not be bored",
            "climb to the ninth step before dawn, and are silent until the sun has looked at everybody",
            "weigh the king against dates, and give the dates to the poor, and are a little anxious if he has grown lighter",
            "pour the first water of the month on the ground, and thank the ground for its patience",
            "play the flutes that are made of the great, each in the hands of a descendant, and nobody tells the children why the tunes are different",
            "seal one jar with nothing in it, and write on it the name of the year",
        ],
        tales: &[
            ("The King Who Was Counted Twice", "In {seat} there was a king who loved to be exact. He had the grain counted, and the wells, and the steps of the temple. When all was counted he said: now count me.\n\nHis scribe wrote: One king.\n\n\"Again,\" said the king, for he was exact. And the scribe looked, and wrote: One king; and laid down his reed, and wept, for there were two lines now, and what is written is so.\n\nThat night there was a second king at the king's table, in the king's sandals. He was exact in everything. The people could not tell them apart; nor could the queen, though she was asked, and thought about it. They sat on the throne by turns, one by day and one by night. The country was never better governed.\n\n\"One of us is a mistake,\" said the king, after nine years.\n\n\"Yes,\" said the other. \"I have been meaning to speak to you about it. It has been noticed. They are sending somebody to correct it.\"\n\n\"Which of us?\" said the king.\n\n\"They did not say,\" said the other; \"they only said: one.\"\n\nBoth of them are in the great wall, side by side. It leans a little. It is not known to which."),
            ("The Well at Forty Paces", "A caravan came to {town} by night and asked for water. The keeper of the well was a boy. \"Forty paces that way,\" he said, \"but give it something first.\"\n\nThe merchant laughed, and let down his bucket. It went down for as long as it takes to say a prayer, and stopped, and came up full, and the water was sweet. He drank, and his men drank, and the camels. \"What should I have given it?\" he said.\n\n\"People give it a word,\" said the boy. \"Any word. One they can spare.\"\n\nThe merchant told that story at every fire from there to the coast. He told it well. But after a while those who heard him noticed that he always stopped at the same place. \"And there we stood,\" he would say, \"and I had in my hand the,\" and he would look at his hand. \"The,\" he said.\n\nHe got home. He knew his house. There was a woman in the door, with her arms out, and three children behind her. He knew them, he knew all of them. He stood in the yard with the tears running down, and opened his mouth. And it had been such a small one, he thought. It had been only the one."),
        ],
    },
];
