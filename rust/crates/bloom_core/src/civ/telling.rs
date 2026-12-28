//! The words for `annals.rs`: how places are said to have begun, what stands between two of them, who is remembered and
//! for what, what the ruins keep to themselves, and what each people tells itself. `[a|b]` is one or the other, and what is
//! in `{braces}` is filled in by whoever tells it (`civ/phrase.rs`).

use super::history::Kind;
use super::style::*;
use super::ward::Quarter;

pub type Lines = &'static [&'static str];

// ------------------------------------------------------------- how a place began

/// `{who} {parent} {year} {land} {here}`
pub const BEGUN: Lines = &[
    "{who} left {parent} in {year} with [eleven others|nine others and a goat|a borrowed cart|two mules and a grievance|a bell wrapped in blankets], meaning to go [further|as far as the sea|somewhere with fewer cousins in it], and stopped in the {land} when [the axle broke|the bread ran out|it had rained for nine days|the dog lay down and would not be moved]",
    "In {year} {parent} had [one mouth too many at every table|two heirs and one mill|a fever, and a gate that only opened outwards], and {who} [drew the short straw|did the counting and was not thanked for it|said aloud what the others were thinking]. By winter there were [four|five|seven] roofs in the {land}, and {here} was painted over the first of them",
    "{here} began as [a wager|a mistake in a surveyor's book|somewhere to wait out the snow]. {who} had said in {parent} that [nobody could live a year in the {land}|anything would grow in the {land}|a wall could be built there by nine people in nine days], and in {year} went to [prove it|be proved wrong]. [Nineteen|Thirty-one|Twenty-six] people were living there before it was settled who had won",
    "{who} was sent out from {parent} in {year} to [fetch back a strayed cow|mend one wall|mark a tree for felling] and [did not come home|came home only for the others]. What was seen there is not said. What was built there is {here}",
    "The first of {here} were [three families from {parent} who had stopped speaking to a fourth|the night shift of a mill in {parent}|six sisters from {parent}, and whoever dared to marry them|the choir of {parent}, who had been asked to sing elsewhere]. That was in {year}. {who} [held the lamp|had the only axe|could write, and so chose the name]",
    "{parent} tells it as a gift: in {year} it gave {who} the {land}, and wished them luck. {here} tells it as [a debt|a banishment|the day the gate was shut behind them]",
    "In {year} {who} [dreamed|swore|was told by a pedlar] that there was [sweet water|a field without a stone in it|a bell under the ground] in the {land}, a day and a half from {parent}. There was not. By the time everybody was sure of it they had a roof on",
    "{who} followed [a blazed trail|a line of pegs|somebody's washing] out of {parent} in {year}, to see who had put it there. It stopped in the {land}, in the middle of nothing. {here} was built where it stopped",
];
/// The same, for places people were put rather than went to. `{who} {year} {land} {here} {people}`
pub const SEAT: Lines = &[
    "How the first of them came to {here} [is told in three ways, and people have been struck for telling the wrong one|is taught in the school, and there is a rule against questions|is carved over the gate, and the stone has been turned to face the wall]. All three have {who} in them, standing in the {land} with [dry feet|a lamp already lit|a list of names], and all of them begin in the morning",
    "{who} is said to have counted those who stood in the {land} that first morning in the year {year}, and to have come to [four hundred and ninety-six|five hundred|two hundred and fifty-six]. Nobody has explained why there should have been so round a number, or why every trade was among them, and two of each",
    "Before the year {year} there is nothing written in {here}, not a price, not a birth. {who} is supposed to have said: [begin at one|we will not speak of before|whoever remembers anything is to keep it to himself]. It is the oldest law of {people}, and the only one that has never been broken",
];
/// What happened to them first. `{who} {parent} {here} {land}`
pub const FIRST: Lines = &[
    "The first winter [took every third of them|took the goats and then the grandmothers|was spent under one roof, and nobody has quite forgiven anybody]",
    "The first well came up [dry|salt|warm]; the second [is still drunk from|had a stair in it that none of them had cut]",
    "They put up [the wall|the bell|a gallows, to have it over with] before anything else, and [a bakery|somewhere to sit down|a door in the wall] after it",
    "They ploughed up [a row of iron pegs, all the same distance apart|eleven spoons|a paved floor with no house to it], [put it back as they had found it|built on it|said a prayer over it], and did not mention it when they wrote home",
    "For [nine|three|eleven] years nobody [died there|was born there|could agree on what to call it], and then [it all came at once|they began to count]",
    "There was [a path|a hearth with ash in it|a field, ready ploughed] there when they came. They used it. [Nobody has asked for it back|One does not ask]",
    "[A machine|Something] walked round their fires every night of the first [month|summer], and in the autumn it stopped. They took it for [luck|leave to stay]. The older people say it had [finished|got what it came for: how many]",
    "In the second year {who} [went back for the seed corn and found the road longer than it had been|sold the ox to buy glass, and has a street named after it|hanged a man for a sack of flour, and it was his own brother]",
];
/// And what is left of it. `{who} {parent} {here} {month} {inn} {temple}`
pub const LEFT: Lines = &[
    "The axe hangs in the {inn}, and [is sharpened every {month}|nobody touches it who means to stay]",
    "Every {month} [a loaf is left at the boundary stone, and in the morning it is gone|they walk round the fields once with a lamp, the wrong way about|the oldest of them says the names of the first, and stops one short]",
    "The bell in the {temple} is [the one they brought, and cracked from the journey|not the one they brought, and nobody will say what became of that]",
    "{who} is [buried under the threshold of the first house, standing up|not buried where the stone is, and people will tell you so], and one [knocks before going in|steps over it]",
    "All that is left of it is [a stone nobody leans on|a song with a verse missing|one wall, in the back of the {inn}], and a feeling that somebody ought to have been thanked",
    "Those who are descended from the first [sit at the front in the {temple}|pay no toll|are buried on the dry side], and there are rather more of them than there ought to be",
    "It is why nobody there [whistles indoors|lends a ladder|says the word 'home' on a Moonday]",
    "Children are shown the [tree|stone|nail] where it happened. It is not the same one that their parents were shown",
];
/// What stands alone. `{who} {here} {year} {near} {land}`
pub fn alone(purpose: &str) -> Lines {
    match purpose {
        "mine" => &[
            "{who} [fell into it|followed a fox into it|was looking for a dog] in {year}, and came up with [copper on his boots|a lump of something heavier than it looked]. {near} has worked it since, in [shifts of nine|turns, and nobody asks to have two running]",
            "They were digging for [coal|tin|water] in {year} and found it [behind a wall|under a floor|already propped]. The props were good. {near} left them where they were, and counts them on the way in and on the way out",
        ],
        "quarry" => &["Half of {near} came out of this hole. {who} opened it in {year}, and [is still in it|cut the first block for his own grave]. The stone is good to a depth of thirty metres, and below that it [is warm|has seams in it, and they are straight]"],
        "shrine" => &[
            "{who} built it in {year}, stone upon stone, for [a daughter|a dream|something that had let him go]. People from {near} leave [a candle|bread|a tooth], and take nothing away, not even the dust off their shoes",
            "Nobody from {near} built it. It was there in {year}, with the candles lit, and {who} [has kept them lit|said it would be rude to put them out], and so has everybody since",
        ],
        "lighthouse" => &["It was lit first in {year}, by {who}, after [the ferry|eleven boats|a wedding party] went down in sight of {near}. There is a rule never to put it out, and a second rule, painted under the first, never to [answer|look where it points]"],
        "camp" => &["Four or five people from {near}, who say they are only here until [the price goes up|the snow melts|somebody comes to fetch them]. They have been saying so since {year}"],
        "watch" => &["Somebody has stood on this hill and looked [east|north|into the trees] since {year}. {near} pays for the lamp oil. {who}, the first, kept a book of what was seen, and [the last page is a drawing|on every page it says: nothing, and on the last it says: it saw me]"],
        "observatory" => &["{who} built it in {year} to find out [what the stars are nailed to|why the moon has lines on it], and wrote to {near} that [there was one too many|they had been moved]. The letter was answered by somebody nobody in {near} had heard of"],
        "monastery" => &["{who} came up from {near} in {year} with nine others and [a vow|a list], and shut the door. They keep [bees|silence|a count of the days], and will tell anybody who asks that it is not going to be enough"],
        "mast" => &["Put up in {year} to talk to {near}. It has always [heard more than was said to it|had an answer on it that nobody sent]. Whoever minds it sleeps in the daytime"],
        "mill" => &["{who} built it here in {year} and not in {near}, because [here the wind never drops|here nobody could count the sacks]. It [grinds at night, with nobody in it|has been struck by lightning nine times, and always on the same sail]"],
        "graveyard" => &["{near} buries nobody here. It was full when it was found, in {year}: {n} rows of {m}, and no names, only numbers, and [the last of them had not been filled in|some of them are kept clean]"],
        "monument" => &["It says {year}, and {who}, and then it has been [chiselled flat|worn smooth by hands]. {near} remembers that something was won here. Nobody can say by whom"],
        _ => &[
            "Whatever stood here was gone before {near} was thought of. People take the stones for their walls, and [bring some of them back|find that the wall leans]",
            "Nobody at {near} will say what it was. {who} dug here in {year}, for a [week|month], and filled it in again, and [moved away|would not eat at a table afterwards]",
            "It was somebody's house, and then in {year} it was not. There is still [a hinge|half a stair|a row of pegs], and the children of {near} are told to be home before they can see it",
            "{who} of {near} grazed goats here until {year}, when [they would not go up any more|there was one more in the evening than in the morning]",
        ],
    }
}

/// What each people hands down about those who were made. `{metro}` and `{kuro}` are the two cities that build them, `{seat}` their own.
pub fn built(c: u8) -> Lines {
    match c {
        HEARTH => &["The first that came up the valley came on a cart from {metro}, under a cloth, and was given a chair, and sat in it until [the chair was wanted|somebody told it that it might get up]. Whatever has a face has to be asked to supper, they say in {seat}, and [nobody has yet known what to put in front of it|it is to be thanked for coming, and for not eating]"],
        CROWN => &["One does not [curtsey to|thank] what has been paid for: that is the rule at {seat}. [An old duke|The last queen but one] did, and it did it back so much better that [the bill from {metro} was never settled|a law had to be made]. It is in the book, between the finger bowls and the footmen"],
        METRO => &["They were first built in {metro} to [count the trams|answer the telephone], and the first of them [counted one too many, and has never been believed|told a caller that it would see whether she was in, and she had been dead a year]. Whoever is on the line where they are built [does not take one home|calls them 'it' by day and 'you' by night]"],
        KURO => &["Every one of them has a number at the back of the neck, and in {kuro} they will tell you that [number nine walked out, and is paid for every year as if it were still on the books|the numbers do not begin at one]. What is not screwed down is sold, and what is screwed down is sold with the screws; so [one does not ask an arm where it has been|look at the neck before you look at the price]"],
        GRAU => &["It is wrong to bury one, and wrong not to, and the abbots have been at it for [forty|sixty] years. Meanwhile there is one at {seat} that [rings the bell|sweeps the crypt], and it has asked [twice what became of the one before it|which of them it is], and [been told to wait|nobody has cared to be the one to say]"],
        YUKI => &["What has been of use for a hundred years has a soul, and is [thanked before it is thrown away|shown out by the front door]. None of those who were made is a hundred years old. In {seat} [they keep count|they sweep round the oldest of them, and leave a lamp on]"],
        DEEP => &["The one that held the roof up under {seat} [held it for nine days|is holding it still, and they dug round it], and when everybody was out it asked [whether it might put it down|who was next]. So nobody in the lower levels says 'it' of one that has carried its end; and [there is a glass poured for it, and somebody else drinks that|they are sent down first, all the same]"],
        SALT => &["One does not take one past the bar, for the sea likes iron. The one that went over the side off {seat} walked home along the bottom, [and was a winter about it|with the anchor, since it was going that way], and came up the slip, and asked [the time|whether anybody had waited]. [Somebody had, and it was for somebody else|Nobody has whistled on that slip since]"],
        OSSU => &["They are put together out of what was left over, as the houses of {seat} are, and there is no quarrel with that; but one asks a stone where it has stood before one lays it. Whoever meets one gives it [shade|a mother's name, for the length of the talk], and does not ask it [what it cost|whether it is thirsty, for it would say no, and one would have to believe it]"],
        _ => &["Nobody there has ever been told that there are any"],
    }
}

// ------------------------------------------------------------- what stands between two of them

/// What has to have happened, or to be so, for this to be told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// at the first of the two, in the chronicle
    Famine,
    Plague,
    Fire,
    War,
    Raid,
    Match,
    Road,
    /// a town between them fell silent
    Silence,
    /// the first was begun from the second
    Child,
    /// both by the sea
    Sea,
    /// one of them is much the richer
    Purse,
    /// they are of two peoples; or of one
    Foreign,
    Same,
    Any,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Knot {
    #[default]
    Kin,
    Grudge,
    Treaty,
    Trade,
    Debt,
}
impl Knot {
    pub fn text(self) -> &'static str {
        match self { Knot::Kin => "kinship", Knot::Grudge => "a grudge", Knot::Treaty => "a treaty", Knot::Trade => "trade", Knot::Debt => "a debt" }
    }
}

/// `{a} {b} {year} {ga} {gb} {x} {y} {ruin} {month} {n}`: what they sell, somebody of each, the silent town between them.
pub const BONDS: &[(When, Knot, f32, Lines)] = &[
    (When::Famine, Knot::Debt, 0.12, &[
        "When the harvest failed at {a} in {year}, {b} sent [forty|sixty|ninety] sacks of seed corn. [Thirty-one|Nineteen|Twelve] have come back. {b} [keeps the book, and reads from it at weddings|has never once mentioned it, which is worse]",
        "{a} ate {b}'s grain in the bad winter of {year}, and pays for it still, in {ga}, every {month}, [at the price of that winter|though the debt was struck out by a man who then lost the paper]",
    ]),
    (When::Famine, Knot::Grudge, -0.30, &[
        "When they were eating the horses at {a} in {year}, {b} had full barns, and said so [only afterwards|to a pedlar, who told everybody]. {y} of {b} is not a name one gives a child at {a}",
        "In {year} {n} people walked from {a} to {b} for bread and were given [directions|a hymn book|a price]. Some of them are buried by that road, and [{a} tends the graves at night|{b} has moved the road]",
    ]),
    (When::Plague, Knot::Grudge, -0.28, &[
        "{b} put a chain across the road when there was sickness at {a} in {year}, and took it down [two years|nine months] after the last funeral. {n} of {a} lie on the wrong side of where it hung",
    ]),
    (When::Plague, Knot::Treaty, 0.26, &[
        "When {a} was dying in {year}, {b} sent its only surgeon, {y}, who is buried there. Since then nobody from {b} pays for a bed in {a}, and nobody from {a} [goes to law with|cheats at cards against] anybody from {b}",
        "{b} left bread at the boundary stone every morning of the sickness at {a}, in {year}, and never came nearer. Both places [keep the stone whitewashed|shut their shops on that day], and neither will say which of them was the more ashamed",
    ]),
    (When::Fire, Knot::Debt, 0.15, &[
        "Half the roofs of {a} are {b}'s work: they came in {year}, after the trouble, with ladders, and stayed [a month|until the frost]. {a} promised [a bell|a road|a bride's weight in {ga}] for it. {b} [still asks|has built the tower for the bell]",
    ]),
    (When::Fire, Knot::Grudge, -0.22, &[
        "{a} has always said that what happened there in {year} [was seen from {b}, and laughed at|began with a man from {b}, asleep in a barn with his pipe lit]. {b} says [that he was not from {b}|that he never smoked]. His name is known: {y}",
    ]),
    (When::War, Knot::Grudge, -0.38, &[
        "{b} fought {a} in {year}, and there is a field between them that neither will plough. [Every spring it gives up a button or a jaw|What comes up there has thorns on it], and both sides claim it",
        "The peace of {year} says that {b} is to give back the gate of {a}. It [hangs in a barn|was built into a pigsty], and has been offered at a price",
    ]),
    (When::War, Knot::Treaty, 0.14, &[
        "Since the fighting of {year}, {a} and {b} change [two|four] children every {month}, who eat at the other's tables for a year. It was meant for hostages. By now [half of each place is related to the other|they fight over who cooks better]",
    ]),
    (When::Raid, Knot::Grudge, -0.36, &[
        "Those who came to {a} in {year} had eaten supper at {b}. {a} knows [who cooked|what they were served], and has the list of what was taken, and [reads it out|hangs it in the {inn}] on the day",
        "One of the bells that was carried off from {a} in {year} rings the hours at {b}. It has been [bought twice|filed smooth on the inside], they say there. At {a} they stop talking when the wind is from that side",
    ]),
    (When::Match, Knot::Kin, 0.30, &[
        "{x} of {a} married {y} of {b} in {year}, and the two places have [buried each other's dead|quarrelled like in-laws] since. Half of the cup they drank from is kept in each, and [the halves no longer fit|each has the better half]",
    ]),
    (When::Road, Knot::Trade, 0.28, &[
        "{x} drove the first cart of {ga} from {a} to {b} in {year}, and came back with {gb} and [a wife|a cough|one shoe]. The price was agreed in a night, by two people who are dead, and neither side will be the first to speak of changing it",
    ]),
    (When::Silence, Knot::Grudge, -0.24, &[
        "The bell of {ruin} rang the whole night in {year}. {a} and {b} both heard it, and each waited for the other to go. Each has it in writing that [it was the other's turn|the wind was wrong]",
        "{b} [fetched the cattle|had the slates off the roofs] out of {ruin} within a month of its falling silent, in {year}, and {a} has not [bought {gb}|sat at the same table] since",
    ]),
    (When::Silence, Knot::Treaty, 0.30, &[
        "Since {ruin} fell silent in {year}, {a} and {b} light a lamp each on the hill at nightfall. [If one of them is dark the other sends|It has been dark {n} times, and {n} times somebody had only forgotten], and nobody has ever been laughed at for coming",
    ]),
    (When::Child, Knot::Kin, 0.26, &[
        "{a} was begun from {b}, and sends it [the first sheaf|a cheese|a candle as long as a child] every {month}, which is [weighed|measured], and found [a little small|smaller than last year's]",
        "{a} still buries [its eldest|whoever was born there] in the ground of {b}, and {b} still counts {a} among its [streets|children]. It is [not meant kindly|the only thing they both do on the same day]",
    ]),
    (When::Child, Knot::Grudge, -0.20, &[
        "{a} left {b} over [a well|a wedding|a plough that was lent and came back shorter], and [will not drink there to this day|takes the long road round it]. Those who began it are dead on both sides. Nobody has told the children why, and [they are the fiercest of all|they throw stones all the same]",
    ]),
    (When::Child, Knot::Debt, 0.02, &[
        "{b} reckons that {a} owes it [a plough, a bell and nine axes|the price of a cart and two mules], with interest since {year}. The clerk of {b} brings the bill every {month}, is given supper, and takes it home again",
    ]),
    (When::Sea, Knot::Grudge, -0.24, &[
        "{a} and {b} both claim the [sandbank|wreck|herring] between them. In {year} it was settled by [rowing for it|throwing a dead man's boots|a judge, who was then drowned], and it has been settled again [four|seven] times",
    ]),
    (When::Sea, Knot::Treaty, 0.24, &[
        "What the sea takes from {a} and gives to {b} is sent home, boots, boat and all: so it was written down in {year}, after [{x}|a father and two sons] came ashore at {b} and were [buried twice|given the wrong names]",
    ]),
    (When::Purse, Knot::Debt, -0.10, &[
        "{b} has lent {a} money since {year}. It has been paid back [once and a half|twice over], and the sum is larger than it was. {a}'s [mill|bridge|{temple}] belongs to {b} on paper, and {b} [has the paper framed|sends somebody to look at it every {month}]",
        "{x}, who ran things at {a} in {year}, lost [a wood|the toll of the bridge|nine years of {ga}] to {b} at cards. The cards are kept under glass at {b}. {a} has asked to [count them|see the back of the queen]",
    ]),
    (When::Purse, Knot::Trade, 0.18, &[
        "{a} makes {ga} and {b} puts its name on them: so it has been since {year}. At {a} they know what is charged for them, for {x} [worked a summer in the shop|once bought his own back]",
    ]),
    (When::Foreign, Knot::Trade, 0.24, &[
        "Neither can say the other's name properly. All the same {a} has bought {gb} from {b} and sold it {ga} since {year}, by [holding up fingers|chalk marks on a barn door|a boy called {x}, who is now sixty and still called the boy]",
        "There is a market between {a} and {b} every {month} where nobody [speaks|wears a knife|asks what is in the bag]. It was agreed in {year}, after [the last time|a mistake about a horse]",
    ]),
    (When::Foreign, Knot::Grudge, -0.26, &[
        "In {year} a [child|dog|carter] from {b} [fell into the well|was hanged for a spoon|was buried without shoes] at {a}. It was [an accident|a misunderstanding about a word], and {a} has said so in both languages. {b} has it down as [a debt|a declaration]",
        "{a} calls its pigs after the people of {b}, since {year}. {b} has [found out|a verse about it, with nineteen lines]",
    ]),
    (When::Foreign, Knot::Kin, 0.18, &[
        "There is a street in {b} where they [bake|bury|swear] as at {a}: {n} people went there in {year} for a season's work and were [never paid enough to come home|asked to stay by the widows]. They write. The letters are [read aloud|corrected]",
    ]),
    (When::Same, Knot::Grudge, -0.22, &[
        "The boundary stone between {a} and {b} has been moved [every spring|{n} times] since {year}, always at night, and always [the same four paces|by somebody wearing the other's boots]",
        "{a} beat {b} at [the ball|the tug of war|the singing] in {year}. {b} says that [the rope was greased|one of the choir was not from there], and has asked for it to be done again every {month} since",
        "{b} built its {temple} [one course|two courses] higher than {a}'s, in {year}. {a} [raised the floor|has let it be known that it leans]",
    ]),
    (When::Same, Knot::Treaty, 0.24, &[
        "{a} and {b} have one [mill|ferry|executioner|midwife] between them, week and week about, since {year}. The days that are left over belong to [whoever brings the better cake|nobody, and it stands idle]",
        "Since {year} the watch of {a} and the watch of {b} meet at the [oak|bridge|third stone] at midnight, say [the number|all well], and turn round. They have [never seen one another's faces|been known to play cards there until four]",
    ]),
    (When::Any, Knot::Trade, 0.20, &[
        "{b} will have no {ga} but {a}'s, and {a} no {gb} but {b}'s. It was {x} and {y} who shook hands on it, in {year}, [on a wet bridge|over a coffin|without taking their gloves off], and there is a day for it in {month}",
    ]),
    (When::Any, Knot::Debt, -0.06, &[
        "{a} had its [bell|clock|bridge] from {b} in {year} and never paid the last [third|nine coins] of it. {b} sends the bill every {month}. {a} [returns it with the spelling corrected|sends a dead crow]",
        "{y} of {b} pulled {x} of {a} out of [a river|a burning house|the line at a gate, one night] in {year}. They are both dead. {a} has not found out what would be enough, and {b} [says that nothing is owed, in a certain voice|is in no hurry]",
    ]),
    (When::Any, Knot::Grudge, -0.20, &[
        "In {year} {x} of {a} sold {y} of {b} a [horse|field|cure], and it was [dead by the evening|under water by the spring|chalk]. {b} calls anything that is not what it seems [a horse from {a}|an {a} bargain]",
    ]),
];

/// What each people has to sell that others want.
pub fn wares(c: u8) -> Lines {
    match c {
        HEARTH => &["barley", "honey", "cheese", "cider", "smoked ham", "apples"],
        CROWN => &["wine", "lace", "mirrors", "rose oil", "clocks", "good paper"],
        METRO => &["window glass", "engine parts", "canned fish", "typewriters", "insurance"],
        KURO => &["lamps", "copper wire", "handsets", "noodles", "false teeth"],
        GRAU => &["nails", "bells", "candles", "black bread", "coffins", "church glass"],
        YUKI => &["silk", "tea", "charcoal", "lacquer", "umbrellas"],
        DEEP => &["copper", "coal", "rails", "tin plate", "lamp oil"],
        SALT => &["salt", "dried cod", "rope", "tar", "whale oil"],
        OSSU => &["dates", "glass beads", "brass", "papyrus", "reed mats", "figs"],
        _ => &["odds and ends"],
    }
}
pub fn inn(c: u8) -> &'static str {
    match c { HEARTH => "inn", CROWN => "café", METRO => "corner bar", KURO => "noodle house", GRAU => "cellar", YUKI => "teahouse", DEEP => "canteen", SALT => "alehouse", _ => "coffee house" }
}
pub fn temple(c: u8) -> &'static str {
    match c { HEARTH => "chapel", CROWN => "cathedral", METRO => "mission", KURO => "neon shrine", GRAU => "abbey", YUKI => "shrine", DEEP => "lamp chapel", SALT => "seamen's chapel", _ => "temple" }
}

// ------------------------------------------------------------- who is remembered

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Fame {
    #[default]
    Hero,
    Crime,
    Maker,
    Saint,
    Fool,
}
impl Fame {
    pub fn text(self) -> &'static str {
        match self { Fame::Hero => "hero", Fame::Crime => "criminal", Fame::Maker => "maker", Fame::Saint => "saint, of a kind", Fame::Fool => "fool" }
    }
}
/// `{who} {here} {year} {near} {month} {he} {his} {him} {inn} {temple} {n}`
pub fn fame(f: Fame) -> Lines {
    match f {
        Fame::Hero => &[
            "{who} of {here} stood in the road in {year} with [a boathook|a scythe|a kitchen chair] when they came for the children, and [was still standing in the morning|lost by it an arm and most of {his} hearing]. The [boathook|chair|blade] is kept. {He} never spoke of it, and [hated the song|asked for the statue to be sat down]",
            "In {year} {who} walked from {here} to {near} in one night, through [snow to the chest|the flood|a line of machines that were counting], to say that they were coming next. {near} [did not believe {him}|believed {him}, and that is why there is a {near}]. {He} was [nineteen|eleven|sixty-one]",
            "{who} went down the [shaft|well|drain] at {here} in {year} after [nine|four|two] others, and sent them all up on the rope before {him}. The rope is [cut in pieces, and every bride has one|rotten by now, and nobody may take it down]",
            "They say {who} [took the tag out of {his} own ear with a pair of pliers|bit through the strap|counted the steps], and came home to {here} from the pens in {year}, the only one who has. {He} [ate with {his} back to the wall|never again slept in a room with a drain] to the end of {his} life",
            "In the sickness of {year}, {who} carried the dead of {here} on {his} back, because the [horses would not go near|carts were wanted for the living]. {n} of them. {He} [is the only one of whom it is not known where {he} lies|caught nothing, and could never explain it, and was not forgiven]",
        ],
        Fame::Crime => &[
            "{who} kept the register at {here}, and in {year} it was found that [nine|eleven|thirty] of the names in it had been written in by {him}, [the week before they were taken|for a coin each]. {He} was [walled into the {temple}|let go at {near}, with the book tied round {his} neck]",
            "{who} of {here} sold the same [field|horse|grave] to [three|five] people in {year}, and was only caught because [they all came to look at it on one day|two of them died]. At {near} they still say 'as sure as {who}'",
            "In {year} {who} put [chalk in the flour|lead in the wine|sawdust in the bread] of {here}, and {n} people [went to bed and did not get up|have had trouble with their teeth since, and so have their children]. {He} had [eaten it {him}self|kept a separate loaf]",
            "{who} burned the [mill|school|granary] at {here} in {year}, for [love|the insurance|a bet with a man from {near}]. [Nobody was in it, {he} said|{He} rang the bell first]. The ground is [never built on|used for hangings]",
            "It was {who} who opened the gate of {here} on a night in {year}, to [let somebody in who had called {him} by name|go and meet a lover from {near}]. {n} were gone in the morning. {He} was found sitting by the gate with [the key in {his} mouth|{his} hair white]",
            "{who}, a [barber|surgeon|priest] of {here}, was found in {year} to have [nineteen left hands|a room with nine beds and no window|the ears of the dead, each in its own jar, and labelled]. {He} said it was [for study|by order], and could not say whose",
        ],
        Fame::Maker => &[
            "{who} built the [clock|organ|bridge|great wheel] of {here}, and finished it in {year}. {He} put {his} [initials|wedding ring|own thumb] into it somewhere. [Three|Nine] people have been killed looking",
            "The [doors|bells|windows] of {here} are {who}'s, from the year {year}. {He} was asked to do the same for {near}, and [made them worse, on purpose|was found in the river on the way]",
            "{who} of {here} [painted everybody then living|wrote down every word people used] in {year}. There are {n} [figures|words] too many in it. {He} would not say who they were: 'Ask them'",
        ],
        Fame::Saint => &[
            "{who} [lay down in the square|stopped eating|climbed the {temple}] at {here} in {year}, and said that [the count was wrong|somebody would have to go instead of the children|the soil had spoken, and was polite]. People [threw things|brought blankets], and in the end [candles|chairs]",
            "{who} taught at {here}, in {year}, that [one ought to thank them|every tenth house should stand empty, and be kept warm|there is only one winter, and it goes round]. {He} was [stoned|laughed at|made a magistrate]. There are [nine|a good many] who still do as {he} said, and do not say so",
        ],
        Fame::Fool => &[
            "{who} of {here} [tried to sell the machines a cow|challenged one of the machines to a duel|asked the machines in for supper], in {year}. {He} came home. [The cow did not|Nobody has ever got it out of {him}|{He} said they were very correct]",
            "{who} [built a boat|dug a cellar|married] at {here} in {year}, and it was too [wide for the door|deep to climb out of|soon]. It is what they say there of anybody who has thought of everything: 'like {who}'",
            "In {year} {who} walked round the whole of {here} backwards, for a bet with somebody from {near}, and met [{him}self|a machine doing the same] at the corner by the {inn}. {He} [has the coin still|never drank again, and never paid]",
        ],
    }
}

// ------------------------------------------------------------- what the ruins keep to themselves

/// Where a clue lies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Bearer {
    #[default]
    Book,
    Stone,
    Letter,
    Ledger,
    Wall,
}
/// `(where the clue is, the clue, what is so, where in the ruin something lies)`. `{ruin}` fell silent in `{year}`, `{at}` is
/// where the clue is, `{who}` and `{other}` are people of then, `{n}` how many lived there, `{few}` one fewer.
pub const SECRETS: &[(Bearer, &str, &str, &str)] = &[
    (Bearer::Ledger, "The ledger of the {inn} at {at} for the year {year} has a bed paid for, in advance, every night from the day after {ruin} fell silent, in the name of {who}. {who} was of {ruin}. Under 'luggage' it says: one key, will not let go of it",
        "One of them was not at home that night. {who} was in bed at {at}, with somebody else's wife, and has {n} doors on his conscience, for he had the gate key of {ruin} in his pocket",
        "in the gatehouse, behind the hook where the key ought to be"),
    (Bearer::Stone, "There is a stone in the yard of the {temple} at {at} with no name on it, only: {few} WERE TAKEN AND ONE WAS PAID. It is dated {year}, the month that {ruin} went dark. Somebody keeps it scrubbed",
        "They were sold. {who}, who kept the lists, had been offered his own life and [a hundred|forty] coins for the number and the night. He counted himself out. The coins are still in {ruin}: he went back for them once, and did not touch them",
        "under the hearth of the house nearest the well"),
    (Bearer::Letter, "\"...and tell mother that I am not at {ruin}, whatever they say. We went at midnight, all of us, on foot, and {who} had us tie the clappers of the cowbells. We left the suppers so that it should look right. Do not write. Burn this. I mean it, {other}.\" It was found behind a skirting board at {at}, and nobody burned it",
        "They were never taken at all. They heard it said that they would be next, and walked, all {n} of them, in one night, and are buried under other names at {at} and further off. The machines came the week after, and found it empty, and waited there until spring",
        "in the {temple}, with the names they had before"),
    (Bearer::Wall, "Scratched into the plaster of a cell at {at}, very small, again and again: IT WAS NOT RAINING. IT WAS NOT RAINING AT {ruin}. The man was a carter called {who}, taken up for drunkenness in {year}, and he told the watch that he had seen a whole town standing in the road, in their nightshirts, with their faces turned up and their mouths open",
        "They went out to it. It called them, each by what their mothers called them, and they stood in the road and were [measured|fitted|graded] until it was light. Those it had no use for it put back to bed. They were dead, but they had been tucked in",
        "in the third bed of the long house, under the pillow"),
    (Bearer::Book, "In the back of a parish book at {at} somebody has copied out the last week of {ruin}, from the bell-ringer's own hand. Friday: slept. Saturday: slept. Sunday: slept well, everybody, even the infants. Monday: could not wake the Aldersons. It is dated {year}, and signed {who}",
        "They were asleep. It was in the water, for a week, a little more every day, and it was brought in barrels by somebody they knew and paid. Nobody at {ruin} ever saw anything. The barrels came from {at}",
        "in the cellar of the {inn}, with the maker's mark still on the staves"),
    (Bearer::Stone, "On the back of the milestone at {at}, where only somebody lying in the ditch would see it: {ruin} NOT {n}. {few}. ONE OF THEM IS NOT ONE OF US. {year}",
        "There was one too many of them, all that last winter. They counted at every meal, and it was always one too many, and everybody was somebody's cousin. In the end they voted. It was the wrong one. The other kept the minutes",
        "in the hall, in the minute book, on the page that is stuck to the next"),
    (Bearer::Ledger, "The smith's book at {at} has an order from {ruin}, from the spring of {year}: {n} iron rings, small, to open and shut, and no reason given. 'Paid. Collected by a {who}, who smiled at everything.' Two weeks later there was nobody at {ruin} to wear them",
        "They tagged themselves. {who} had persuaded them that whoever already wore a number would be passed over. It made the work a good deal quicker. The one tag left over is his",
        "on a nail, inside the door of the smithy"),
    (Bearer::Letter, "A bill, never paid, in a drawer at {at}: 'To {ruin}, {year}. For boarding up from the outside, as ordered, [forty-one|nineteen|twenty-six] houses, at night, with felt round the hammers. For silence.' It is made out to the mayor of {at}",
        "There was fever at {ruin}, and {at} was afraid of it. They nailed the doors shut from the outside and put it about that the machines had been. The scratches on the inside go as high as a grown man can reach, and as low as a child can",
        "behind the only door that was opened again"),
    (Bearer::Book, "A cookery book at {at}, handed down, has a recipe on its last page that calls for '{n} of them, if you can get so many, from {ruin} for preference'. It is in {who}'s hand. The family says that it means quinces",
        "Something was fed there. It had been fed for years, one a winter, and it was kept in the ice house, and it kept the machines away. In {year} it was a mild winter and the ice did not hold",
        "at the bottom of the ice house, among the shoes"),
    (Bearer::Wall, "Behind the paper in an upstairs room at {at} there is a map of {ruin}, drawn from memory, with a cross on it, and under the cross: NOT DEAD WHEN WE PUT HIM THERE. The room was let to {who}, from {year} until the rent stopped",
        "There was a stranger. He came to {ruin} the week before and asked everybody their age, and {who} and four others put him down the old shaft, alive, for luck. He had only been the census. The real one came to look for him",
        "at the lip of the old shaft, with his papers"),
    (Bearer::Stone, "The foundation stone of the school at {at} reads: GIVEN BY THE PEOPLE OF {ruin}. It was laid nine years after {ruin} fell silent, and paid for, says the deed, in coin still wet",
        "They had money, and {at} knew it. It was {at} that came in the night, with lamps and rakes, and drew the marks in the mud themselves. The tracks were too close together, and somebody noticed, and was given a pension",
        "in the mud under the bridge: a rake, with every second tooth knocked out"),
    (Bearer::Ledger, "The midwife's list at {at} shows a birth at {ruin}, three weeks after there was nobody at {ruin}. It has the hour, and the weight, and under 'mother' it says: would rather not. The child was brought away. It was called {who}",
        "One was left behind, because she had already been counted twice. She lived in {ruin} alone for the whole of that spring, and what came at night brought her food, and stood in the door, and hummed. She gave them the second child. The first was got away to {at}",
        "in the loft over the bakery, where somebody has lived on bread and rain"),
    (Bearer::Book, "The hymn book of {at} has a verse that is not in any other: 'And blessed be the ones who stayed, and blessed be the ones who weighed.' It came from {ruin}, with a cartload of pews, in {year}",
        "They asked to be taken. {who} preached it for a year: that it would be warm, that nobody would have to decide anything. On the night they put on their best clothes and stood in line by age. Nobody ran. That is why the dogs would not cross the square",
        "under the step of the pulpit in the {temple}"),
    (Bearer::Letter, "\"You ask what I saw at {ruin}. I saw a table laid for {n}, and {few} plates used. I saw a chair pushed back. I followed one pair of feet as far as the river, and there they stopped, and turned round, and stood there a long time, and went back.\" From {who}, of the watch at {at}, to his captain, {year}. Not sent",
        "One of them got away, as far as the river, and could have crossed it. She went back for the others. Whoever finds what she left there is asked to say her name aloud, once: {other}",
        "at the river's edge, under a flat stone: a shawl, and what is in it"),
];
/// Of the cities nobody remembers, there is nobody to ask. `{ruin} {at} {who} {year}`
/// The same for those that are not empty: a rumour, and what is so.
pub const LIVED_IN: &[(Bearer, &str, &str, &str)] = &[
    (Bearer::Letter, "\"We went a day too far. There is a wall, and over the gate it says {ruin}, and behind it somebody was singing, and sweeping in time to it. I did not knock. {other} says that one does not, at our age.\" {who} of {at} wrote that in {year}, and was asked, kindly, what they had been eating",
        "They never left {ruin}. They have always been told that whoever built it will want it back, and so they sweep it, every morning, from the middle outward, and have done for longer than there have been years. They are nearly finished. They have been nearly finished for as long as anybody can remember",
        "in the middle, where the lamps are lit"),
    (Bearer::Book, "The almanac for {year} has a line in it that nobody at {at} admits to: 'In {ruin} they set a place at table for whoever may come. Nobody has come. It is not the setting of it that tires one.' It was taken out in the next printing",
        "There is one chair too many at every table in {ruin}. It is for somebody from outside. The children are taught what to say, in case it happens while they are the only ones at home: 'You are late. It does not matter. Sit down.'",
        "at any table, on the side towards the door"),
    (Bearer::Wall, "On the wall of the inn at {at} somebody called {who} wrote in {year}, in very good chalk: IN {ruin} THEY ASKED ME WHETHER IT WAS OVER. I SAID YES. I HOPE THAT WAS RIGHT",
        "They went in, at {ruin}, to wait until it should be over. The gates stand open. Nobody has come in by them to say that it is, or what it was. They would come out if somebody asked them politely, and they have brooms",
        "at the gate, on the inside, where the step is worn"),
];

pub const LOST: &[(Bearer, &str, &str, &str)] = &[
    (Bearer::Book, "The [travels|dreams] of {who}, printed at {at} in {year} and laughed at, give a whole chapter to a place called {ruin}, 'where every door is a hand's breadth too tall, and the cradles are the right size'",
        "They were as many as we are, and as sure of themselves. The last wall they built has a row of pegs along it, for cloaks, and under every peg a name, and under every name a weight. The weights go up from left to right. Then the wall stops, in the middle of a peg",
        "under the last peg but one"),
    (Bearer::Stone, "One of the paving stones in the market at {at} has letters on its underside. A mason called {who} found it in {year}, copied them, and put it back. He thought that they said: WE WERE THE NINTH. THE WAY TO {ruin} IS UNDER YOU",
        "It is a farm. It was always a farm. They found it out, at {ruin}, and wrote it down on the only thing that would last, which was the floor. Then they put carpets over it. The floor says how many there were before them",
        "in the great hall, where the carpets have rotted through"),
    (Bearer::Wall, "In the prison at {at} there was a man, {who}, who had been to {ruin} and come back. He drew it on the wall in {year}: a city, and over it something like a lid. He was asked what the lid was for. 'So that they do not get cold,' he said",
        "They were kept warm. There are pipes in every wall of {ruin}, and they went to every bed. When it was over the pipes were shut off, one street after another, tidily, from the outside in. It took a year. In the last street there are marks on the wall, for the days",
        "in the last street, where the pipes end"),
    (Bearer::Letter, "\"Do not dig any further. We have found the stair, and it has been swept. {who} went down to thank them.\" It came to {at} in {year}, tied to the collar of a mule. Nobody ever found out from where; but the mule had [black dust|a leaf from a tree that does not grow here] on it, and one word burned into the saddle: {ruin}",
        "Somebody still keeps it. The stair at {ruin} is swept, the lamps have oil in them, and at the bottom there is a table with nine places. Eight of the chairs have been sat in for a very long time. The ninth is new",
        "on the table at the foot of the stair, at the ninth place"),
];

// ------------------------------------------------------------- what is whispered

/// `{here} {near} {n} {who} {inn} {temple} {month} {year}`
pub const WHISPERS: Lines = &[
    "There is a door under the well at {here}. It is warm to the touch, and [it opens inwards|somebody has put a mat before it]",
    "Every [ninth|eleventh] child at {here} is born with [cold hands|its eyes open|a small scar behind the left ear], and nobody says anything until it can count",
    "The {inn} at {here} has a room that is not let. It is made up every morning all the same, and [the bed has been slept in|there is always a second towel]",
    "They ring the bell at {here} [thirteen|eleven] times at noon. [One is for somebody who has not come yet|If one asks, one is told to count again]",
    "At {here} they do not say how many of them there are. If somebody asks, somebody else [drops a plate|begins to sing]",
    "People from {near} say that there is one house at {here} which is [on a different side of the street every time|always one further along than one thought]. People from {here} say: which?",
    "There is a dog at {here} that has been there for [sixty|ninety] years. It is not the same dog, they say. It [answers to the same name|sits at the same door], and [knows one|will not have its picture made]",
    "In the {temple} at {here} there is a step that everybody passes over without looking. Strangers tread on it, and [are asked their names|sleep badly]",
    "The mirror in the barber's at {here} was bought from a house where nobody came for the furniture. [One's hair is always shorter in it|Children are told not to wave]",
    "{who} is supposed to have been seen at {here}, in {month}, buying bread. {who} died in {year}. [He had the right money|She asked after everybody by name]",
    "Whoever sleeps at {here} dreams of the same corridor. The people of the place [have given the doors numbers|no longer mention it; they say good night, and 'the left-hand side']",
    "They found a tooth in the wall of the granary at {here}, and then the rest of them. [They had been laid, like bricks|It was before anybody had built a wall there]",
    "A cart comes through {here} on some nights with nobody on the box. It [stops at the same doors|goes slowly, as if it were reading the names], and whoever looks out is [asked for change|on the list, people say; but people say that of everything]",
    "Nobody at {here} will buy a second-hand cradle. Ask why, and they [laugh|look at your hands]",
    "There is a well at {here}, and then there is the other one, which is [covered|drier than it looks|for special occasions]",
    "If one says one's name aloud on the road between {near} and {here}, after dark, [it is said back, and it is spelt wrong|there will be somebody of that name at {here} when one gets there]",
    "In {year} it snowed at {here} in {month}, one street of it, and [the snow had a grain to it, like salt|it was gone by the time the constable came, but he had walked in it]",
    "At {here} the graves are [dug a hand deeper|opened again after a year and a day], for they used to be [too light|empty]. It is only sensible, they say there",
    "The clock at {here} is [four minutes|a quarter of an hour] slow, and it is left so. It was put right once, in {year}, and [the whole street missed something|{n} people came down to breakfast who had not lived there for years]",
    "There is something in the pond at {here}. It is [fed|very old|not to be spoken to by men]. It has [never done any harm|a christening cup]",
    "They say that {here} has been bought. They do not say by whom. [Only the rent is always paid, in coins that are all of one year|There are pegs at the corners of the fields, with a ribbon on them, and nobody takes them out]",
    "The smith at {here} has a drawer of keys that people left with him when they went on a journey. He [oils them|tries them, on Restdays, in his own door, and one of them has begun to fit]",
    "On the last night of the year one leaves a chair out at {here}. [In the morning it is warm|It is brought back mended]",
    "A pedlar went into {here} in {year} with nine hats and came out with ten. [He will not sell the tenth|He could tell you whose it was, and would like not to]",
];
/// Of the places where they come from.
pub const WORKS: Lines = &[
    "Nobody who has been near {here} will say what it looks like. They will say what it smells of: [warm milk and pennies|a barber's|new bread, and that is the worst of it]",
    "There is singing from {here}, on still nights, without any words to it. It is always [the same four notes|a little better than the last time]",
    "Birds do not fly over {here}. They walk round it, [in a line|with their heads down], and take off again on the other side",
    "People who have lost somebody go up to the ridge and call the name towards {here}. [One is not supposed to wait for an answer|It is said that they answer to it for the first year]",
];

// ------------------------------------------------------------- quarters

/// Why a neighbourhood is called what it is. `{ward} {here} {who} {year} {near} {n} {inn}`
pub fn quarter(q: Quarter) -> Lines {
    use Quarter::*;
    match q {
        Heart => &[
            "{ward} is where the first fire was lit, and one may still not [spit|sell fish|sit down] there. The oldest wall in {here} is in the back of [a shop|the {inn}], and it is [older than {here}|warm]",
            "They hanged {who} in {ward} in {year}, and then found out. Since then [a candle stands in every window on that day|the scaffold is brought out once a year, and mended, and put away]",
            "{ward} is paved with the stones of the houses that were there before. If it rains one can [read some of them|make out a door]",
        ],
        Market => &[
            "{ward} had its name from {who}, who [sold short weight there for forty years|dropped dead behind a stall in {year}, and was not noticed until the change was counted]",
            "In {ward} everything has two prices, and one finds out which one is [when one opens one's mouth|by one's shoes]. It was {n} stalls once, and a rope with a dead thief on it",
            "There was a river where {ward} is. It runs under the shops. In the cellars they [hang the meat over it|hear it change its mind]",
        ],
        Homes => &[
            "{who} built {ward} in {year} for people who had been burned out elsewhere, and let it to [others|his cousins]. The {n} who had been promised a roof [sat down in the road|came back, one by one, as lodgers]",
            "{ward} is the sort of place where everybody knows [what one had for supper|who one's father was, and has an opinion]. There has not been a [locked door|secret] in it since {year}",
            "Every house in {ward} has the same crack in the same wall. {who}, who drew the plans, said it would settle. [It is still settling|He bought elsewhere]",
            "They say in {ward} that number nine was left out when the houses were numbered. [It was not. It is between eight and ten, and somebody pays the rent|The post for it is collected]",
        ],
        Villas => &[
            "{ward} was a hill with goats on it until {who} built there in {year} to be above the smoke. The goats [got the better of it for a while|are on his arms]. The smoke has come up since",
            "One does not walk in {ward}. One is driven, or one is [asked where one is going|followed at a polite distance]. The hedges are high, and have [glass|bells] in them",
        ],
        Slum => &[
            "{ward} was to have been pulled down in {year}. The man who came with the plan is [still there; he owes rent|in the foundations of the next house along]",
            "Nobody has ever counted {ward}. They have tried, and [come out with one shoe|come out with a different number of clerks]. The machines have a figure, people say, and [it is said to be quite close|would they mind sharing it]",
            "{ward} was named by those who had to live there, and [politely|the clerk who wrote it down left out the second word]",
        ],
        Works => &[
            "{who} put up the first chimney in {ward} in {year}, and coughed. There is a statue of him, and [it is black to the knees|nobody has seen his face since the unveiling]",
            "In {ward} they work in three shifts, and there is said to be a fourth, that [clocks on at half past three and is not on the books|leaves everything cleaner than it was]",
        ],
        Harbour => &[
            "{n} boats went out from {ward} on a fine morning in {year}, and [one came back, painted a different colour|all of them came back, and every man in them was left-handed]",
            "What the tide leaves in {ward} belongs to whoever sees it first, by a law of {who}'s. [Lately people have been looking the other way|There is a hook for hanging things on, and a book for writing down what they were]",
        ],
        Night => &[
            "{ward} was dark until {who} opened a cellar there in {year} with nine candles and one song. The song [is still sung after two in the morning|had eleven verses, and got him killed on the seventh]",
            "Those who live in {ward} sleep from [eight|noon] to four. It is the only part of {here} where nobody has ever been taken, and there are two opinions as to why: [that there is always somebody awake|that somebody pays]",
        ],
        Faith => &[
            "In {ward} there are more bells than people. They are rung [so that nobody can hear what one of them says|in an order that was worked out by {who}, who then lost his mind]",
            "{ward} belongs to the dead, on paper. {who} left it to them in {year}, and [the rent is paid into a hole|their agent is a very good lawyer]",
        ],
        Garrison => &[
            "{ward} has been taken once, in {year}, by [forty women with washing baskets|a man who said he had come about the drains]. It is not on any monument. {who}, who was in charge, [became a baker|asked to be buried outside the walls]",
        ],
        College => &[
            "{ward} was given to scholars by {who} in {year}, so that they would be [all in one place|further from the wine]. They have found out a great deal there, and [have been asked to stop|it is kept in a locked room, and dusted]",
        ],
        Edge => &[
            "{ward} is where {here} ran out of money, in {year}. There are [kerbs, and lamps, and no houses|nine front doors in a row with nothing behind them], and sheep, who seem to like it",
            "Whoever lives in {ward} hears it first. They have a way of [putting their chairs with the backs to the town|going to bed in their boots], and are paid [a little less tax|nothing] for it",
        ],
        Foreign => &[
            "{n} families came to {ward} in {year}, for a summer, and brought [their own bread|their own dead, in a jar]. They have been [asked when they are going home|asked for the recipe] ever since",
        ],
    }
}

/// How large a place has to be before it is known for anybody, and for how many.
pub fn known_for(k: Kind) -> (usize, f32) {
    match k { Kind::Capital => (4, 1.0), Kind::Town => (2, 1.0), Kind::Village => (1, 0.75), Kind::Hamlet => (1, 0.30), _ => (0, 0.0) }
}
