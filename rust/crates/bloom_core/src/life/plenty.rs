//! Everything there is, sorted: what the bag has on its first page in creative mode.
//!
//! A **sort** is a key on that page, and a **row** one place on it. Where there is only one way for a thing to be, its place is the
//! thing itself. Whatever comes in many ways (a rifle, somebody's left arm, a hat, a chair, a plank) has one place all the same,
//! and a drawer behind it: one says which, whose, how good, or leaves any of that to chance, and some of them are laid out to
//! choose from. What can be asked of a weapon there is what the gardener's bench asks (`arm_row`); here everything is asked the
//! same way. So a page is hardly ever longer than one can see, however many there are of anything.
//!
//! [`SORTED`] says what goes where. A new thing turns up without being written down there: whatever nobody has named goes by its
//! tags, and what has no tag that is known by what it is made of and what it is for ([`stray`]). Tests hold that nothing is left
//! out, that nothing is there twice, and that whatever is laid out can be had just as it lies there.

use super::hands::BAG;
use super::item::{self, *};
use super::person::PLAYER;
use super::plant::{self, Kin};
use super::society::Society;
use super::stage::Stage;
use super::wrought::wares::{self, Goes, WARES};
use crate::body::wardrobe::{self, Garment, Slot};
use crate::civ::style::PEOPLES;
use crate::color::Rgb;
use crate::droid::{self, book, Limb, Lump, Seat};
use crate::genome::Bloom;
use crate::rng::{hash, Rng};
use crate::world::block::{self, f, BLOCKS, SAPLING};
use crate::world::props::{self, Use};
use bloom_arms::dice::Dice;
use bloom_arms::piece;
use bloom_arms::story::STORIES;
use bloom_arms::Load;
use rustc_hash::FxHashMap;
use std::sync::OnceLock;

/// Everything of one sort: what stands on its key, the painted icon beside that, and what is in it, in a few words.
pub struct Sort {
    pub name: &'static str,
    pub sign: &'static str,
    pub says: &'static str,
    pub rows: Vec<Row>,
}
/// One place on a page, and whatever there is behind it.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub name: String,
    pub of: Of,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Of {
    /// blocks, furniture, things and clothes, by their numbers
    Kinds(Vec<u16>),
    Arm(Class),
    Part(Seat),
    /// something that somebody has been made into, by its row (`wrought::wares`)
    Good(&'static str),
}

/// What has been asked for: `which` of them, `by` whom, how `good`, and `like` what. Nought is any.
///
/// | | which | by | good | like |
/// |---|---|---|---|---|
/// | a weapon | | its maker | its grade | what it is loaded with |
/// | part of an android | its class | its model | its grade | its coat of paint |
/// | made of somebody | their class | their model | its grade | its shape, if it has several |
/// | something to wear | the garment | | how worn it is | |
/// | furniture | the thing | whose make | how fine | |
/// | a flower | | its colour | how it is built | what is on its petals |
/// | a sapling | | the tree | | whose leaves |
/// | anything else | the thing | | | |
///
/// `which` is the number of the thing itself; everything else is one more than its place in its list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Ask {
    pub which: u32,
    pub by: u32,
    pub good: u32,
    pub like: u32,
}
impl Ask {
    pub fn get(&self, k: usize) -> u32 {
        [self.which, self.by, self.good, self.like][k & 3]
    }
    pub fn with(mut self, k: usize, v: u32) -> Ask {
        *[&mut self.which, &mut self.by, &mut self.good, &mut self.like][k & 3] = v;
        self
    }
}
/// One list to choose from: which of the four questions of an [`Ask`] it answers, what stands there while nothing is chosen, and
/// what there is, each with its number. `usual`: there is an answer that is meant when nobody says anything (a hat is a new hat).
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub at: usize,
    pub any: &'static str,
    pub usual: bool,
    pub of: Vec<(u32, String)>,
}

/// A page: its name, its icon, what is on it, and its places in their order.
///
/// A place is a name and what goes into it: names of things with a semicolon between them; `a..b` for all from the one to the other as
/// they come in their table; `#a` for the block of that name, where something else is called the same; `!tag` for all furniture with
/// that tag, as if each of them had been named, and `@tag` for whatever has it and has not been named anywhere. Without a name each of
/// them has a place of its own; and with `~a..b` those have one together that are called the same as far as the first comma or colon.
/// `%arms` and `%parts` are all kinds of weapons, and all that comes off an android; `%goods` is whatever the great works make out of somebody.
type Page = (&'static str, &'static str, &'static str, &'static [(&'static str, &'static str)]);

/// What is sorted where. (Everything that is not named here finds a place by itself, on the page where one would look for it.)
const SORTED: &[Page] = &[
    ("Ground", "turf", "earth, sand, snow, rock, and what is in it", &[
        ("", "grass..trodden path; clay; peat"), ("Moss", "moss; glowing moss"), ("Leaf mould", "fallen leaves..needle litter; podzol; mycelium"), ("", "ash; cracked earth; frozen soil"),
        ("Sand", "sand; red sand"), ("", "gravel; salt crust"), ("Snow", "snow; snowfall"), ("Ice", "ice; packed ice; glacier ice"),
        ("", "stone..limestone"), ("Sandstone", "sandstone; red sandstone"), ("Marble", "marble; black marble"), ("", "chalk; slate rock"), ("Weathered rock", "mossy rock; lichened rock"),
        ("Mesa rock", "red mesa rock..ochre mesa rock"), ("", "gneiss; obsidian"), ("Cinder", "cinder rock; red cinder"), ("", "dripstone; cracked magma"),
        ("Ore", "coal seam..sapphire vein"), ("", "rock salt; #sulfur"), ("Crystal", "resonant crystal; blue crystal; green crystal"), ("", "water; lava"),
    ]),
    ("Masonry", "bricks", "stone, brick and concrete, plain and carved", &[
        ("Cobblestone", "cobblestone..deepstone cobble"), ("", "field stone"), ("Stone brick", "stone brick..cracked brick"), ("Gothic stone", "gothic stone; gothic tracery"), ("", "marble brick..bone brick"),
        ("Brick", "red brick..yellow brick; black brick; ivory brick"), ("Patterned brick", "diapered brick..long brick"), ("Glazed brick", "glazed blue brick; green glazed brick..lapis glazed brick"),
        ("", "moulded stone; fluted stone"), ("Ashlar", "cream ashlar..rose ashlar"), ("Rusticated stone", "rusticated stone..dark rusticated stone"), ("Dentil course", "dentil course..dark dentil course"),
        ("Frieze", "carved frieze..dark frieze"), ("Capital", "capital..gilt capital"), ("Stone face", "stone face; dark stone face"), ("Balustrade", "stone balustrade; dark balustrade"),
        ("", "blind arcade; quatrefoil panel; travertine"), ("Concrete", "concrete..white concrete"), ("Cast concrete", "precast panel; board-marked concrete; ribbed concrete"),
        ("Adobe", "adobe; limewashed adobe"), ("", "barnacled stone; namako wall"), ("Glazed relief", "glazed beast; glazed rosettes"), ("", "painted writing"),
    ]),
    ("Timber", "logs", "logs, planks, boards, frames and panels", &[
        ("Logs", "oak log..dead log; redwood log..jacaranda log"), ("Planks", "oak planks..weathered planks"), ("Ship's planking", "tarred planks..green hull planking"), ("", "driftwood; dressed beam; pit prop"),
        ("Clapboard", "white clapboard..peeling clapboard"), ("Board and batten", "dark board and batten..pale board and batten"), ("Timber frame", "timber frame..strutted frame; brick-filled frame; curved frame"),
        ("Panelling", "oak panelling..painted panelling"), ("", "wainscot"), ("Lacquer", "red lacquer; black lacquer"), ("", "carved lattice; bone inlay; timber fins; bamboo; bamboo wall; ladder; bookshelf; #crate; hay bale; bale of rope"),
    ]),
    ("Walls & floors", "tiles", "plaster, paper, ceilings, tiles, carpets and paving", &[
        ("Plaster", "white plaster..sea plaster"), ("Wallpaper", "stained wallpaper; striped wallpaper"), ("Damask", "red damask..gold damask"), ("Coffered ceiling", "coffered ceiling..starry coffered ceiling"),
        ("", "gilt panel; painted screen"), ("Paper screen", "paper screen; kumiko screen"), ("", "chequered tile"), ("Tile", "white tile; teal tile; octagon tile..slate tile"), ("Painted tile", "star tile..encaustic tile"),
        ("", "mosaic; terrazzo; parquet"), ("Herringbone", "oak herringbone..herringbone stone"), ("Matting", "tatami; reed matting"), ("Carpet", "red carpet..office carpet; woven carpet..bordered rug"),
        ("Paving", "pavers..plaza stone"), ("Road", "asphalt..crosswalk"), ("Tram rail", "tram rail (crosswise); tram rail"),
    ]),
    ("Roofs", "roof", "tiles, slate, thatch, awnings, and what stands on a roof", &[
        ("Roof tile", "red roof tile; burnt roof tile; blue roof tile; black roof tile; clay roof tile..ash-grey roof tile; harlequin roof tile"), ("", "gilt tile"), ("Shingle", "wood-brown shingle; wooden shakes"),
        ("Slate", "slate; fish-scale slate; red fish-scale tile"), ("Thatch", "thatch; mossy thatch"), ("", "living roof"), ("Metal roofing", "copper roofing; zinc roofing; patinated copper roofing"),
        ("Corrugated sheet", "corrugated sheet; rusted sheet"), ("", "solar panel"), ("Awning", "red awning; green awning; indigo awning; ochre awning"), ("", "chequered cloth; sailcloth"),
        ("", "weathervane; satellite dish; flag; tower clock; bell; @roof; @tower; @civic"),
    ]),
    ("Metal", "girder", "plates, bars, pipes, cladding and chains", &[
        ("", "iron plate"), ("Steel plate", "steel plate; blackened steel"), ("Rust", "rusting plate; rotten iron"), ("Copper plate", "copper plate; aged copper"), ("", "brass plate; gold; riveted iron; weathering steel; tread plate; hazard plate"),
        ("", "steel grate"), ("Bars", "iron bars; wrought iron"), ("Pipework", "pipework; brass pipework"), ("", "vent; light circuit; gauge board; cable run; air conditioner"),
        ("Cladding", "white cladding..red cladding"), ("Machine cladding", "machine cladding..rusted machine cladding"), ("", "steel fins"), ("Roller shutter", "roller shutter; tagged shutter"), ("", "chain; rail"),
    ]),
    ("Doors & windows", "doorway", "doors, gates, panes, coloured glass and shutters", &[
        ("Wooden doors", "oak door..green door; plank door..gilded door"), ("Glass doors", "glass door; shop door"), ("Iron doors", "steel door; cell door"), ("", "sliding screen"), ("Floodgate", "floodgate; raised floodgate"),
        ("Windows", "paned window; curtained window; draped window; lancet window; rose window"), ("Glass", "glass; plate glass; tinted glass; frosted glass"), ("Coloured glass", "blue glass..green glass"),
        ("Leaded glass", "leaded glass; amber leaded glass; stained glass"), ("", "curtain wall"), ("Shutters", "green shutter..white shutter"),
    ]),
    ("Light", "lantern", "lamps, candles, neon, and whatever is written in light", &[
        ("", "torch"), ("Lanterns", "lantern; paper lantern"), ("", "candle"), ("Lamps", "white lamp..strip light; watch lamp"), ("Street lamps", "street lamp; #street lamp"),
        ("Table lamps", "table lamp; @lamp"), ("Standing lamps", "floor lamp; @stand"), ("Hanging lamps", "chandelier; pendant light; @hang; @cluster; @holyhang; @grand"), ("Wall lamps", "gilt sconce; @walllamp"), ("Candlesticks", "candelabra; stand of candles"),
        ("Lamp wall", "blue lamp wall..white lamp wall"), ("Light bars", "pink light bar..violet light bar; amber light bar..white light bar"), ("Neon signs", "pink neon sign..red neon sign; framed neon; neon open sign"),
        ("Sign writing", "pink sign writing..painted sign writing"), ("Advertisements", "noodle advertisement..lotus advertisement"), ("", "display wall; chemist's light; embers; fire"),
    ]),
    ("Plants", "seedling", "trees, flowers, mushrooms, seed, and what grows under water", &[
        ("", "sapling"), ("Leaves", "oak leaves..palm fronds; willow leaves..flowering leaves"), ("", "hedge; planted wall; flower box"), ("Grasses", "grass tuft..dry grass; pampas grass"), ("", "fern; reeds; clover; dead bush"),
        ("Wild flowers", "lavender..goldenrod; heather..thistle; snowdrops; crocus"), ("", "flower"), ("Seed", "wheat seed..tomato seed"), ("", "flower seed; cut flower"), ("Crops", "wheat..tomatoes"), ("", "berry bush"),
        ("Mushrooms", "red mushroom; brown mushroom; glowcap"), ("Giant mushroom", "red mushroom cap..mushroom stem"), ("", "cactus; agave; aloe; lily pad"), ("Vines", "vine; glowing vine; hanging moss"),
        ("Under water", "kelp..violet coral"), ("Potted plants", "potted plant; bonsai; weed in a tin..orange tree in a tub; @plant; @bloom; @garden"),
    ]),
    ("Furniture", "chair", "seats, tables, beds, and whatever things are kept in", &[
        ("Stools", "stool; three-legged stool; bar stool; tabouret; sawn log; @barseat"), ("Chairs", "chair; ladder-back chair; carved chair; swivel chair; @seat; @deskseat"), ("Armchairs", "armchair; rocking chair; burst armchair; wing chair; gilt armchair; bean bag"),
        ("Settees", "sofa; patched settee; buttoned settee; state settee; diner booth; @couch; @easy; @booth"), ("Benches", "bench; pew; @bench; @pew"), ("", "throne; floor cushion; @throne; @floorseat"),
        ("Tables", "table; long table; @table; @long"), ("Low tables", "low table; kotatsu; round low table; folding tray table; @low; @kneel"), ("Side tables", "side table; @side"), ("Desks", "writing desk; @desk"),
        ("Beds", "bed; #bed; straw pallet; @bed"), ("Double beds", "double bed; @double"), ("Bunks", "bunk bed; capsule bunk; cupboard bunk; @bunk"), ("", "cradle"),
        ("Wardrobes", "wardrobe; armoire; linen press"), ("Drawers", "chest of drawers; stair chest"), ("Cupboards", "cabinet; mended cupboard; meat safe; dresser of plates; cabinet of curiosities; @cupboard"),
        ("Shelves", "wall shelf; bookcase; planks on bricks; whatnot; flat-pack shelves; store-room shelves; @shelf; @books"), ("Chests", "chest; travelling trunk; tea chest; painted dower chest; sea chest; @chest; @store"),
        ("Barrels and sacks", "barrel; crate; sack of grain; basket; rum cask on a cradle; @supplies; @cask"), ("Lockers and safes", "locker; filing cabinet; safe; strongbox; @lockers; @files; @safe"), ("Racks", "weapon rack; wine rack; @arms; @wine"),
        ("Coat stands", "coat stand; hall stand; row of nails; @coats; @shoes; @coatwall"), ("Folding screens", "folding screen; heraldic screen; @screen"), ("Mirrors", "mirror; @mirror; @dressing"),
    ]),
    ("Kitchen & bath", "bathtub", "stoves, pans, fireplaces, baths and privies", &[
        ("Stoves", "range; @stove"), ("", "kitchen counter; sink; refrigerator; @worktop; @sink; @cold"), ("Pots and pans", "cooking pot; frying pan; kettle; chopping board; preserving pan; fish kettle; bain-marie; rack of copper pans"),
        ("Kitchen machines", "toaster; microwave; coffee machine; espresso machine; meat printer; kitchen arm; water cooler; @brewer; @cooler"), ("Crockery", "plate; wooden bowl; pewter plate; plate rack; @plate; @kitchenwall"),
        ("Larder", "bread crock; clay cooling jars; miners' lunch pails; @kitchentop"), ("Fireplaces", "fireplace; @hearth; @firepit"), ("Braziers", "brazier; hibachi; fire in a drum; campfire; @brazier"), ("Fuel", "log pile; coal scuttle; @fuel"),
        ("Baths", "bathtub; @bath"), ("", "shower; @shower"), ("Washbasins", "washbasin; @wash; @basins"), ("Buckets and tubs", "bucket; wash tub; yoke and pails; laundry basket; @pail"), ("Privies", "toilet; bidet; @privy; @bidet"),
        ("For the washstand", "wooden comb; @toilet; @dressings"), ("Fans", "ceiling fan; @fan"),
    ]),
    ("Decor", "vase", "pictures, clocks, rugs, statues and keepsakes", &[
        ("Pictures", "painting; @wall"), ("Hangings", "banner; tapestry; ochre-beast hanging; scroll alcove; garland of paper stars; @banner; @garland; @alcove"), ("Clocks", "wall clock; longcase clock; cuckoo clock; water clock; candle clock; hourglass; @clock; @tallclock; @topclock"),
        ("Rugs", "rug; @rug"), ("", "vase of flowers; tablecloth"), ("Statues", "statue; bust; figurehead; gargoyle bracket; @statue; @bust"),
        ("Curiosities", "suit of armour; aquarium; caged canary; stuffed raven; @curio; @curiotop; @armour; @pet"), ("Keepsakes", "locket; geode; ship in a bottle; @keep"),
        ("Holy things", "household shrine; neon shrine; reliquary; triptych; canopic jars; sun disc; offering table; prayer kneeler; censer; @holy; @holywall; @shrine; @offering; @votive"),
        ("Odds and ends", "hand bell; servants' bells; clicking balls; mending; mousetrap; bucket under a drip; filter mask; @chore; @work; @litter; @desktop; @callwall"),
    ]),
    ("Books & play", "tome", "books and papers, music, games, toys and sport", &[
        ("Books", "book; stack of books; chained book; @read; @bookstand"), ("Letters", "letter; newspaper; recipe on a card; child's drawing; explorer's notebook; map drawn by hand; @paper"), ("Notices", "card with the hours..orders of the watch; @onwall"),
        ("Office papers", "ledger; ship's papers"), ("Pianos and organs", "piano; harpsichord; chamber organ; barrel organ; calliope; synthesiser"), ("Strings", "guitar; fiddle; harp; koto; oud"), ("Pipes and drums", "bamboo flute; mouth organ; squeezebox; drum"),
        ("Wireless and records", "radio; gramophone; jukebox; loudspeaker; smart speaker; mixing decks; @music; @tune; @speaker"), ("Screens", "television; computer; wall of screens; hologram table; dive couch; @telly; @terminal; @plan"),
        ("Games", "chess set; @game; @gameboard"), ("Games of chance", "card table; slot machine; billiard table; arcade cabinet; @casino; @arcade; @bigplay"), ("Toys", "wooden toy; rag doll; rocking horse; doll's house; clockwork beetle; @toy; @plaything; @nursery"),
        ("Smoking", "clay pipe; @smoke; @pipe"), ("Sport", "punchbag; weight bench; archery target; @exercise; @gym"), ("Playground", "slide; swings; @playground"), ("Schoolroom", "blackboard; whiteboard; school desk; @school; @board"),
        ("Globes and glasses", "globe; telescope; orrery; astrolabe; sextant; barometer; @globe; @observatory"),
    ]),
    ("Food & drink", "food", "for the hungry, the thirsty, and those who only like it", &[
        ("Hot drinks", "mug of coffee; cup of tea; teapot; gilt cup of coffee; pot of chocolate; coffee to go; bowl of whisked tea; glass of mint tea"), ("Cold drinks", "glass of water; @drink; @iced; @canned"), ("Strong drink", "tankard of beer; goblet of wine; bottle; @strong"),
        ("Bread", "loaf of bread; @bread"), ("Cakes", "cake; pie; pastry; slice of cake; tower of choux; two-tier cake; three-tier cake stand; pie cooling on a rack; plate of macarons; tray of baklava; @party"), ("Sweets", "honey; gingerbread man; @sweet"),
        ("Hot meals", "hot meal; bowl of stew; bowl of gruel; bowl of noodles; roast on a dish; raised game pie; covered dish; crock of onion soup; bowl of chowder; @feast"),
        ("In the hand", "hamburger; crimped pasty; box of takeaway; cup noodles; rice balls; lacquered lunch box; sushi board; ploughman's board; @dish"),
        ("Meat", "cut of meat; hanging ham; blood sausage; @meat; @hangfood"), ("Fish", "fish; dozen oysters; rack of drying sprats; @fish"), ("Out of the dairy", "wheel of cheese; milk; egg; @larder"), ("Fruit", "apple; berries; dish of dates; @fruit"),
        ("Vegetables", "carrot; ear of maize; tomato; mushroom"), ("", "preserve jar; travel ration; nutrient slurry"),
    ]),
    ("Street & shop", "stall", "what stands in streets, shops, yards and harbours", &[
        ("Shop fittings", "display case; shelf of goods; service counter; clothes rail; queue post; glass cake case; @counter; @goods; @cakes; @queue"), ("Shop signs", "hanging sign; barber's pole; clinic cross; slate of prices; wall menu; board by the door; @sign; @menu; @shopsign; @doorboard"),
        ("Machines for coins", "vending machine; cash machine; gacha machine; @vending; @cash; @gacha"), ("Street furniture", "post box; hydrant; tram shelter; parasol; @street"), ("Road signs", "signpost; road sign; tram signal; warning cone"),
        ("Bins", "waste bin; waste-paper basket; heap of rubbish; @bin"), ("Wells and fountains", "well; fountain; wall fountain"), ("On wheels", "bicycle; handcart; wheelbarrow; mine cart; covered load; @garage; @mine"),
        ("Farmyard", "haystack; scarecrow; milk churn; straw bee skep; washing line; @farm; @yard"), ("Harbour", "rowing boat; anchor; drying net; lobster pot; @dock; @wharf"), ("Camp", "tent; bedroll; @camp"), ("Graves", "gravestone; coffin; @grave; @crypt"),
        ("About the house", "telephone; telegraph; robot vacuum; drone dock; charger; air bar; @machine; @gadget; @phone; @wire"), ("Office", "typewriter; photocopier; @typing; @officework"), ("", "stack of bullion"),
    ]),
    ("Workbenches", "workbench", "every bench there is a trade for, and what stands beside them", &[
        ("", "workbench..control lever"), ("At a trade", "spinning wheel; bale of cloth; tailor's dummy; easel; butter churn; dough trough; cider press; candle-dipping rack; @craft; @press; @tailor; @weaver; @studio"),
    ]),
    ("Tools", "hatchet", "to dig, cut, sew, fish, find one's way and hold somebody", &[
        ("", "axe..handset; rope; NPC collar; broom; toolbox; watering can; @broom; @tool"), ("Scales", "scales; ore scales; @weigh"),
    ]),
    ("Materials", "ingots", "what everything else is made of", &[
        ("", "stick"), ("Ingots", "iron ingot..gold ingot"), ("Gems", "ruby; sapphire"), ("Coal", "coal; charcoal"), ("", "scrap metal; nails; gear; spring; wire; circuit board; rubber; lump of clay; plaster"),
        ("Cloth", "wool; thread; cloth"), ("Hides", "raw hide; leather; fur pelt; scaly hide"), ("Off an animal", "feather; bone; antler; horn; ivory; claw; quill; sinew; carapace; chitin; iron scale; tallow; venom; musk; guano; dung"),
        ("For the kitchen", "flour; grain; sugar; salt"), ("Paper", "paper; parchment"), ("Ink and dye", "ink; dye"), ("", "oil; glue; beeswax; soap; sulfur; coin"),
    ]),
    ("Medicine", "medkit", "dressings, drugs, and what stands in a clinic", &[
        ("", "bandage..poison"), ("Clinic", "drip stand; examination bed; jar of leeches; @clinic; @cure"), ("Laboratory", "glassware; microscope; @lab"),
    ]),
    ("Clothing", "tunic", "from hats to boots, for every people and every purse", &[
        ("Hats", "straw hat..fedora; beret..coif"), ("Helmets", "kettle helm; lamp helmet; kabuto"), ("Glasses", "glasses..optic visor"), ("Masks", "bandana..face paint"),
        ("Shirts", "tied tunic shirt..henley; seam-welded top; mesh crop; laced bodice; scavenged top; waistcoat and shirt"), ("Jumpers", "cable sweater; hoodie"), ("Dresses", "sundress..service dress; wrapped sheath"), ("Robes", "belted tunic; kimono..votive robe"),
        ("Working clothes", "scrubs..shirt and work apron; stock smock"), ("Coats", "denim jacket..travelling cloak; mourning coat"), ("Trousers", "work trousers..shorts; pressed slacks..breeches; hakama; scrub trousers; patched trousers"), ("Skirts", "pleated skirt..pencil skirt; wrapped kilt"),
        ("Undershirts", "undershirt..thin turtleneck"), ("Underwear", "briefs..linen braies"), ("Socks", "socks..foot wraps"), ("Shoes", "sneakers..geta; split-sole shoes"), ("Boots", "work boots..riding boots; grav boots; fur boots"),
        ("Gloves", "work gloves; long gloves; hand wraps"), ("Belts", "leather belt; tool belt"), ("Round the neck", "scarf..pendant"), ("On the back", "canvas pack; quiver"), ("For the night", "nightshirt..bath towel"),
        ("Armour", "gambeson..plate cuirass; plate greaves; sabatons; gauntlets"), ("Uniforms", "constable's tunic; warden's coat..fire helmet; duty trousers"), ("Nandroid's dress", "nandroid's uniform..folded cap"),
    ]),
    ("Weapons", "pistol", "every kind, from every maker, and what they are fed with", &[
        ("", "%arms"), ("Ammunition", "cartridge; heavy cartridge; shotgun shell; powder and shot; arrow; power cell; star jar; fuel canister; thumper bomb"), ("Parts for ammunition", "brass case..gun oil; gunpowder"),
    ]),
    ("Androids", "droid", "every part of every model, and what stands in a factory", &[
        ("", "%parts; voice box; assembly bench; sack-truck with straps..showroom plinth"), ("Racks for parts", "rack of arms..rail of bodies; rack of cells; cabinet of small parts; tool trolley; @partrack; @fitkit"), ("Belts", "conveyor; climbing belt; @belt"),
        ("", "crusher..diagnostic frame; drum of oil with a pump; wanted-parts board..case for sending somebody in"), ("Heaps", "heap of arms and legs..pressed bale; @partheap; @partbin; @bale"),
        ("On show", "cloth with parts laid out on it..tray of eyes; android hung up in its parts..chart of what is in one; @fittop; @fitwall; @hungparts"), ("", "soldering iron"), ("Machines with a head", "head rack..fortune box; @attended; @headrack"),
    ]),
    ("Husbandry", "gaff", "the machine that keeps people: its walls, its flesh, its tools", &[
        ("", "ribbing..vertebral column; #carapace; #sinew; flesh..ledger plate; marrow vein; ichor; sphincter door; hook rail..grafting cradle; rendering drum; meat hook..herding bell; rail of goads; @husk; @hooks; marrow resin..ear tag"),
    ]),
    ("Scrap works", "press", "what the years have made of its walls, and what is printed there", &[
        ("", "~tooth-coloured tile..patched plate"), ("Numbered plate", "plate with old numbers..plate with the oldest numbers"), ("", "~umber plaster..worn tread plate, greasy"), ("Grimed slabs", "grimed slabs..grimed slabs over ribs, stained"), ("Black slabs", "black slabs..black slabs, stained"),
        ("Slag", "slag; slag that has not gone out"), ("Burnt brick", "burnt brick; brick that has run"), ("Backbone", "backbone..black backbone, wet"), ("Pipe rail", "pipe rail; black pipe rail"), ("", "rusted wire mesh; bandaged pipe; worn hazard plate"),
        ("Painted with a broom", "plate painted with a broom; plate painted red with a broom"), ("Bulbs in enamel", "bulbs in enamel; red bulbs in enamel"), ("Black rubber", "black rubber strips; black rubber strips, worn; curtain of black rubber"), ("Sooty panes", "sooty panes; sooty panes with fire behind them"),
        ("Letters in enamel", "enamel plate: I..enamel plate: R"), ("Letters in light", "tubes: I..tubes: R"), ("", "station desk; frame of pegs; shelf of belongings; list of prices"), ("Slips", "half of a ticket..slip off a desk; @worksslip"),
    ]),
    ("Great works", "hand", "what has been made of somebody. In some of it they are awake", &[("", "%goods")]),
    ("Strange", "stare", "nobody remembers buying these", &[
        ("", "!odd; nest of black glass..bier of black stone; plague doctor's coat; candle on a skull; eye stalk; bone flower"), ("To hurt somebody", "iron maiden; pillory; scold's bridle; @torture; @torturetop"),
    ]),
];

/// Whatever there is no having: nothing at all, and the light of a lamp.
fn is_nothing(id: u16) -> bool {
    matches!(id, block::AIR | block::LAMPLIGHT | block::LIMELIGHT)
}
/// What a name says of the thing itself, before it says what has become of it: "bile-green tile", of all six of them.
fn stem(name: &str) -> &str {
    name.split([',', ':']).next().unwrap_or(name).trim_end()
}
/// Where something goes that nobody has thought of here: which page, and which place on it, if not one of its own.
fn stray(id: u16) -> (&'static str, &'static str) {
    use block::Kind as K;
    if let Some(k) = item::prop_of(id) {
        return (match props::DEFS[k as usize].what {
            Use::Sit(_) | Use::Sleep(_) | Use::Table | Use::Store(_) | Use::Rock | Use::Hide => "Furniture",
            Use::Eat(_) | Use::Drink(..) => "Food & drink",
            Use::Cook(_) | Use::Brew | Use::Wash(_) | Use::Relieve | Use::Warm(_) | Use::Cool(_) | Use::Pail | Use::Dish | Use::Groom(_) | Use::Launder => "Kitchen & bath",
            Use::Light => "Light",
            Use::Read(_) | Use::Write | Use::Play(_) | Use::Music(_) | Use::Train(_) | Use::Smoke(_) => "Books & play",
            Use::Tend => "Medicine",
            Use::Tool | Use::Weigh => "Tools",
            Use::Bench(_) | Use::Chore(_) => "Workbenches",
            Use::Dread(_) => "Strange",
            Use::Vend | Use::Post | Use::Bin | Use::Spout | Use::Ring | Use::Phone | Use::Kick | Use::Latch => "Street & shop",
            _ => "Decor",
        }, "");
    }
    match item::def(id).kind {
        What::Block => {
            let b = &BLOCKS[id as usize];
            let has = |v: u32| b.flags & v != 0;
            (match b.kind {
                K::Door => "Doors & windows",
                K::Model => "Workbenches",
                K::Leaves | K::Plant | K::Crop | K::Vine | K::Flat => "Plants",
                K::Torch | K::Lantern => "Light",
                K::Ladder | K::Chain | K::Rail => "Metal",
                K::Liquid | K::Layer => "Ground",
                _ if has(f::BIO) => "Husbandry",
                _ if has(f::GLOW) => "Light",
                _ if has(f::ROOF) => "Roofs",
                K::Glass if !has(f::METAL | f::WOOD | f::ROCK) => "Doors & windows",
                _ if has(f::NATURAL | f::SOIL | f::SAND) => "Ground",
                _ if has(f::FLOOR) => "Walls & floors",
                _ if has(f::METAL) => "Metal",
                _ if has(f::WOOD) => "Timber",
                _ if has(f::ROCK) => "Masonry",
                _ => "Walls & floors",
            }, "")
        }
        What::Wear => ("Clothing", match wardrobe::DEFS[(id - WEAR0) as usize].slot {
            Slot::Hat => "Hats", Slot::Face => "Glasses", Slot::Neck => "Round the neck", Slot::Back => "On the back", Slot::Jacket => "Coats", Slot::OuterTop => "Shirts", Slot::InnerTop => "Undershirts", Slot::Hands => "Gloves",
            Slot::OuterBottom => "Trousers", Slot::InnerBottom => "Underwear", Slot::Waist => "Belts", Slot::FeetInner => "Socks", Slot::FeetOuter => "Shoes",
        }),
        What::Food { .. } => ("Food & drink", ""),
        What::Use(_) => ("Tools", ""),
        What::Weapon(_) | What::Ammo => ("Weapons", ""),
        What::Heal(_) => ("Medicine", ""),
        What::Seed(_) => ("Plants", ""),
        What::Part => ("Androids", ""),
        What::Material | What::Coin | What::Goods => ("Materials", ""),
    }
}

/// All the pages, and what is wrong with the table: names of nothing, and whatever is named in two places.
fn sorted() -> (Vec<Sort>, Vec<String>) {
    let mut wrong = vec![];
    let mut had: FxHashMap<u16, &'static str> = FxHashMap::default();
    // (a block is only meant where nothing else has that name, or where it says so)
    let mut called = |n: &str| {
        let id = match n.strip_prefix('#') { Some(b) => block::by_name(b), None => item::by_name(n) };
        if id.is_none() {
            wrong.push(format!("there is no \"{n}\""));
        }
        id
    };
    // what is named, first; each with whether it shares a place with the one before it
    type Place = (&'static str, Vec<u16>, Vec<&'static str>, bool);
    let mut pages: Vec<Vec<Place>> = vec![];
    for (_, _, _, rows) in SORTED {
        let mut page = vec![];
        for (name, words) in *rows {
            let (mut ids, mut tags, mut share) = (vec![], vec![], false);
            for w in words.split(';').map(str::trim) {
                share |= w.starts_with('~');
                let w = w.trim_start_matches('~');
                if w == "%arms" {
                    ids.extend(Class::ALL.iter().map(|c| id_of(*c)));
                } else if w == "%goods" {
                    ids.extend(WARES.iter().filter(|w| matches!(w.goes, Goes::Thing(_) | Goes::Worn(_))).flat_map(|w| w.items()));
                } else if w == "%parts" {
                    ids.extend([DROID_HEAD, DROID_TORSO, DROID_ARM, DROID_LEG]);
                } else if let Some(t) = w.strip_prefix('!') {
                    ids.extend(props::known_as(t).iter().map(|k| goods(*k)));
                } else if let Some(t) = w.strip_prefix('@') {
                    tags.push(t);
                } else if let Some((a, b)) = w.split_once("..") {
                    if let (Some(a), Some(b)) = (called(a), called(b)) {
                        ids.extend(a..=b);
                    }
                } else {
                    ids.extend(called(w));
                }
            }
            page.push((*name, ids, tags, share));
        }
        pages.push(page);
    }
    for (page, said) in pages.iter().zip(SORTED) {
        for i in page.iter().flat_map(|p| &p.1) {
            if let Some(o) = had.insert(*i, said.0) {
                wrong.push(format!("\"{}\" is under {o} and under {}", item::def(*i).name, said.0));
            }
        }
    }
    // then whatever has a tag that is asked for; the first who asks has it
    for (page, said) in pages.iter_mut().zip(SORTED) {
        for (_, ids, tags, _) in page {
            for k in tags.iter().flat_map(|t| props::known_as(t)) {
                if let std::collections::hash_map::Entry::Vacant(e) = had.entry(goods(*k)) {
                    e.insert(said.0);
                    ids.push(goods(*k));
                }
            }
        }
    }
    let mut out: Vec<Sort> = SORTED.iter().zip(pages).map(|((name, sign, says, _), page)| {
        let mut rows: Vec<Row> = vec![];
        for (called, ids, _, share) in page {
            if called.is_empty() {
                for i in ids {
                    put(&mut rows, i, if share { stem(item::def(i).name) } else { "" });
                }
            } else if !ids.is_empty() {
                rows.push(Row { name: called.into(), of: Of::Kinds(ids) });
            }
        }
        if words_of(name).contains(&"%goods") {
            // (weapons have the number of any weapon of their kind, and are among those as well; and whoever goes about by themselves has none)
            rows.extend(WARES.iter().filter(|w| matches!(w.goes, Goes::Arm(_)) || super::wrought::given::goes_by_itself(w) && super::wrought::given::can_be_had(w)).map(|w| Row { name: w.name.into(), of: Of::Good(w.id) }));
        }
        Sort { name, sign, says, rows }
    }).collect();
    // and all the rest by what it is
    for i in item::all().filter(|i| !is_nothing(*i) && !had.contains_key(i)) {
        let (page, place) = stray(i);
        let q = out.iter_mut().find(|s| s.name == page).expect("a page of that name");
        put(&mut q.rows, i, if place.is_empty() { stem(item::def(i).name) } else { place });
    }
    (out, wrong)
}
/// All that is named on a page.
fn words_of(page: &str) -> Vec<&'static str> {
    SORTED.iter().filter(|s| s.0 == page).flat_map(|s| s.3).flat_map(|r| r.1.split(';').map(str::trim)).collect()
}
/// A place of its own for that, or a share in the one that is called so.
fn put(rows: &mut Vec<Row>, id: u16, place: &str) {
    if let Some(w) = wares::of_item(id).filter(|w| matches!(w.goes, Goes::Thing(_) | Goes::Worn(_))) {
        // (four sorts of helve are one thing, and so are three pieces of one back)
        if rows.iter().all(|r| r.of != Of::Good(w.id)) { rows.push(Row { name: w.name.into(), of: Of::Good(w.id) }) }
        return;
    }
    if let Some(c) = class_of(id) {
        rows.push(Row { name: c.plural().into(), of: Of::Arm(c) });
        return;
    }
    if item::seat_of(id).is_some() {
        // (the sides of somebody are two things, though both are called an arm)
        let v: &[Seat] = match id { DROID_HEAD => &[Seat::Head], DROID_TORSO => &[Seat::Torso], DROID_ARM => &[Seat::ArmL, Seat::ArmR], _ => &[Seat::LegL, Seat::LegR] };
        rows.extend(v.iter().map(|s| Row { name: format!("{}s", s.name()), of: Of::Part(*s) }));
        return;
    }
    match rows.iter_mut().find(|r| !place.is_empty() && r.name == place) {
        Some(Row { of: Of::Kinds(v), .. }) => v.push(id),
        _ => rows.push(Row { name: if place.is_empty() { item::def(id).name } else { place }.into(), of: Of::Kinds(vec![id]) }),
    }
}
/// All the pages there are.
pub fn sorts() -> &'static [Sort] {
    static S: OnceLock<Vec<Sort>> = OnceLock::new();
    S.get_or_init(|| sorted().0)
}

// ------------------------------------------------------------------ what there is of one thing

/// As a purse of a certain size would have it (`props::Def::tier`); and how a garment looks that has been worn so long.
const FINE: [&str; 5] = ["makeshift", "plain", "decent", "fine", "splendid"];
const WORN: [&str; 5] = ["pristine", "worn", "shabby", "torn", "ragged"];
/// What stands in a list of how good something is, as long as nobody wants it any other way.
const NEW: &str = "Pristine";
/// And of a tree, as long as it is not to be a cross of two.
const OWN: &str = "Its own leaves";
/// So many lie there to choose from, if there are so many ways for them to be; and never more than that.
const LAID: usize = 14;
const MOST: usize = 126;

/// Does a piece of furniture look any different when somebody else has made it, for a better house, or a second time?
fn vary(k: u16) -> [bool; 3] {
    use std::hash::Hasher;
    static C: OnceLock<Vec<OnceLock<[bool; 3]>>> = OnceLock::new();
    *C.get_or_init(|| (0..props::COUNT_P).map(|_| OnceLock::new()).collect())[k as usize].get_or_init(|| {
        let d = &props::DEFS[k as usize];
        let print = |c: u8, t: u8, n: u32| {
            let mut h = rustc_hash::FxHasher::default();
            for q in props::posed(k, c, t, n, 1.0) {
                h.write_u32(q.layer as u32 ^ u32::from_be_bytes([0, q.tint[0], q.tint[1], q.tint[2]]) << 8);
                q.p.iter().flat_map(|v| v.to_array()).for_each(|v| h.write_u32(v.to_bits()));
            }
            h.finish()
        };
        let (c, t) = props::proper(k, 0, 3);
        let first = print(c, t, 3);
        let same = is_one_like_another(k);
        [
            (0..10).any(|o| d.who >> o & 1 == 1 && print(o, t.clamp(d.tier.0, d.tier.1), 3) != first),
            (d.tier.0..=d.tier.1).any(|t| print(c, t, 3) != first),
            // (a second book is another book, however much it looks like the first)
            !same && (matches!(d.what, Use::Read(_)) || (1..6).any(|n| print(c, t, n * 7919) != first)),
        ]
    })
}
/// Whose work a piece of furniture is, and how fine, as far as it can be seen on it: "Ossuun, splendid".
pub fn work(s: &Stack) -> Option<String> {
    let ([c, t, _], [by, fine, _]) = (s.made()?, vary(item::prop_of(s.id)?));
    let said: Vec<&str> = [(by, PEOPLES.get(c as usize)), (fine, FINE.get(t as usize))].into_iter().filter_map(|(seen, w)| w.copied().filter(|_| seen)).collect();
    (!said.is_empty()).then(|| said.join(", "))
}
/// One apple is as good as another, and a clean plate as another plate.
fn is_one_like_another(k: u16) -> bool {
    matches!(item::def(goods(k)).kind, What::Food { .. }) || matches!(props::DEFS[k as usize].what, Use::Dish)
}
/// Such a weapon as is wanted: of any kind, by anybody, of any grade (5 is one of those that are told of) and loaded with anything, as far as
/// nobody has said. Nothing, if there is none like that.
pub fn armed(class: Option<Class>, maker: Option<Maker>, grade: Option<u8>, load: Option<Load>, d: &mut Dice) -> Option<Piece> {
    let mut p = if grade == Some(5) {
        // those that are told of exist already
        let v: Vec<usize> = STORIES.iter().enumerate().filter(|(_, s)| s.grade == 5 && class.is_none_or(|c| s.class == c) && maker.is_none_or(|m| s.maker == m)).map(|s| s.0).collect();
        (!v.is_empty()).then(|| Piece::storied(v[d.below(v.len())], d))?
    } else {
        // (what a workshop makes much of turns up more often)
        let v: Vec<(Maker, Class, f32)> = Maker::ALL.iter().filter(|m| maker.is_none_or(|q| q == **m)).flat_map(|m| m.makes().iter().filter(|k| class.is_none_or(|c| c == k.0)).map(|k| (*m, k.0, k.1.sqrt()))).collect();
        if v.is_empty() {
            return None;
        }
        let w: Vec<f32> = v.iter().map(|q| q.2).collect();
        let (m, c, _) = v[d.weighted(&w)];
        Piece::forge(m, c, grade.unwrap_or_else(|| [0, 1, 1, 2, 2, 2, 3, 3, 4][d.below(9)]), d)
    };
    if let Some(l) = load {
        p.load = l;
    }
    Some(p)
}
/// Which models of a class have such a part to give.
fn models(c: droid::Class, s: Seat) -> impl Iterator<Item = (usize, &'static book::Model)> {
    book::models(c).iter().take(book::anywhere(c)).enumerate().filter(move |m| (!s.arm() || m.1.arms) && (!s.leg() || m.1.gear.legs()))
}

/// The models that such a thing can be made of: they have whatever it takes.
fn makings(w: &wares::Ware, c: droid::Class) -> impl Iterator<Item = (usize, &'static book::Model)> + use<> {
    let (arms, legs) = (w.arm || w.takes.iter().any(|f| matches!(f, 9 | 10)), w.takes.contains(&11));
    // (two arms that do not match do for a pair of wheels)
    let any = w.id == "roadster";
    book::sold(c).map(|(i, m)| (i as usize, m)).filter(move |(_, m)| (!arms || any || m.arms) && (!legs || m.gear.legs()))
}
/// The shapes that one of them comes in, by name.
fn shapes(w: &wares::Ware) -> Vec<(u32, String)> {
    match w.goes { Goes::Thing(v) if v.len() > 1 => v.iter().enumerate().map(|(i, k)| (i as u32 + 1, item::def(*k).name.to_string())).collect(), _ => vec![] }
}

impl Row {
    /// What can be asked for, now that so much has been. (Where there is only one answer, nobody is asked.)
    pub fn choices(&self, a: &Ask) -> Vec<Choice> {
        let mut out: Vec<Choice> = vec![];
        let mut list = |at: usize, any: &'static str, of: Vec<(u32, String)>| if of.len() > 1 { out.push(Choice { at, any, usual: any == NEW || any == OWN, of }) };
        let words = |v: &[&str]| v.iter().enumerate().map(|(i, w)| (i as u32 + 1, w.to_string())).collect::<Vec<_>>();
        match &self.of {
            Of::Kinds(v) => {
                list(0, "Any kind", v.iter().map(|i| (*i as u32, item::def(*i).name.to_string())).collect());
                let among: Vec<u16> = v.iter().copied().filter(|i| a.which == 0 || *i as u32 == a.which).collect();
                let made: Vec<u16> = among.iter().filter_map(|i| item::prop_of(*i)).collect();
                let def = |k: &u16| &props::DEFS[*k as usize];
                list(1, "Any people", (0..10u8).filter(|c| made.iter().any(|k| vary(*k)[0] && def(k).who >> c & 1 == 1)).map(|c| (c as u32 + 1, PEOPLES[c as usize].to_string())).collect());
                list(2, "Any quality", (0..5u8).filter(|t| made.iter().any(|k| vary(*k)[1] && (def(k).tier.0..=def(k).tier.1).contains(t) && (a.by == 0 || def(k).who >> (a.by - 1) & 1 == 1))).map(|t| (t as u32 + 1, FINE[t as usize].to_string())).collect());
                if bred(v) {
                    list(1, "Any colour", plant::colours().iter().enumerate().map(|(i, c)| (i as u32 + 1, c.0.clone())).collect());
                    list(2, "Any shape", words(&plant::BUILDS));
                    list(3, "Any petals", words(&plant::PETALS));
                }
                if v[..] == [SAPLING] {
                    list(1, "Any tree", words(&Kin::TREES));
                    // (a great oak has the leaves of an oak)
                    list(3, OWN, words(&Kin::TREES[..6]));
                }
                if among.iter().any(|i| *i >= WEAR0) {
                    list(2, NEW, (1..5).map(|q| (q as u32 + 1, WORN[q].to_string())).collect());
                }
            }
            Of::Arm(c) => {
                list(1, "Any maker", Maker::ALL.iter().enumerate().filter(|m| m.1.can_make(*c)).map(|(i, m)| (i as u32 + 1, m.name().to_string())).collect());
                let told = STORIES.iter().any(|s| s.grade == 5 && s.class == *c && (a.by == 0 || s.maker as u32 + 1 == a.by));
                list(2, "Any grade", piece::GRADES.iter().enumerate().filter(|g| g.0 < 5 || told).map(|(i, g)| (i as u32 + 1, g.to_string())).collect());
                list(3, "Any load", Load::ALL.iter().enumerate().map(|(i, l)| (i as u32 + 1, l.name().to_string())).collect());
            }
            Of::Part(s) => {
                list(0, "Any class", droid::Class::ALL.into_iter().filter(|c| models(*c, *s).next().is_some()).map(|c| (c as u32 + 1, c.name().to_string())).collect());
                if let Some(c) = droid::Class::ALL.into_iter().find(|c| *c as u32 + 1 == a.which) {
                    list(1, "Any model", models(c, *s).map(|(i, m)| (i as u32 + 1, m.name.to_string())).collect());
                }
                list(2, NEW, (0..5).rev().map(|g| (g as u32 + 1, droid::GRADES[g].to_string())).collect());
                list(3, "As it came", book::SPRAYS.iter().enumerate().map(|(i, c)| (i as u32 + 1, c.0.to_string())).collect());
            }
            Of::Good(k) => {
                let w = wares::ware(k).expect("it stands among them");
                list(0, "Any class", droid::Class::ALL.into_iter().filter(|c| makings(w, *c).next().is_some()).map(|c| (c as u32 + 1, c.name().to_string())).collect());
                if let Some(c) = droid::Class::ALL.into_iter().find(|c| *c as u32 + 1 == a.which) {
                    list(1, "Any model", makings(w, c).map(|(i, m)| (i as u32 + 1, m.name.to_string())).collect());
                }
                list(2, NEW, (1..=5u32).rev().map(|g| (g, WORN[5 - g as usize].to_string())).collect());
                list(3, "Any kind", shapes(w));
            }
        }
        out
    }
    /// Is all there is of it laid out at once, so that nobody has to be asked which of them it is to be?
    pub fn plain(&self) -> bool {
        matches!(&self.of, Of::Kinds(v) if v.iter().all(|i| !self.deep(&Ask { which: *i as u32, ..Ask::default() })))
    }
    /// Only what can still be asked for: whoever has gone on to another maker may have wanted something there that this one does not make.
    pub fn settle(&self, a: &Ask) -> Ask {
        (0..4).fold(*a, |a, k| if a.get(k) == 0 || self.choices(&a).iter().any(|c| c.at == k && c.of.iter().any(|o| o.0 == a.get(k))) { a } else { a.with(k, 0) })
    }
    /// Is there anything behind it, now that so much has been asked for: or is it only this one thing?
    pub fn deep(&self, a: &Ask) -> bool {
        let one = match &self.of { Of::Kinds(v) if v.len() == 1 => Some(v[0]), Of::Kinds(_) => (a.which != 0).then_some(a.which as u16), _ => return true };
        one.is_none_or(|i| i >= WEAR0 || bred(&[i]) || item::prop_of(i).is_some_and(|k| vary(k)[2]) || self.choices(a).iter().any(|c| a.get(c.at) == 0 && c.any != OWN))
    }
    /// What there is behind it, in a few words.
    pub fn says(&self) -> String {
        match &self.of {
            Of::Kinds(v) if v.len() > 1 => format!("{} kinds", v.len()),
            Of::Kinds(v) if bred(v) => format!("in {} colours", plant::colours().len()),
            Of::Kinds(v) if v[0] == SAPLING => format!("{} kinds of tree", Kin::TREES.len()),
            Of::Kinds(v) => match item::prop_of(v[0]).map(|k| (vary(k), &props::DEFS[k as usize])) {
                Some(([true, ..], d)) => format!("by {} peoples", d.who.count_ones()),
                Some(([_, true, _], d)) => format!("in {} qualities", d.tier.1 - d.tier.0 + 1),
                _ => "no two alike".into(),
            },
            Of::Arm(c) => format!("from {} makers", Maker::ALL.iter().filter(|m| m.can_make(*c)).count()),
            Of::Part(s) => format!("of {} models", droid::Class::ALL.into_iter().map(|c| models(c, *s).count()).sum::<usize>()),
            Of::Good(k) => wares::ware(k).map_or(String::new(), |w| w.card.trim_end_matches('.').to_string()),
        }
    }
    /// What it is called, with whatever has been asked for: "rifles, Cinderlock".
    pub fn called(&self, a: &Ask) -> String {
        let name = if a.which != 0 && matches!(self.of, Of::Kinds(_)) { item::def(a.which as u16).name } else { &self.name };
        let said: Vec<String> = self.choices(a).into_iter().filter(|c| c.at != 0 || !matches!(self.of, Of::Kinds(_))).filter_map(|c| c.of.into_iter().find(|o| o.0 == a.get(c.at)).map(|o| o.1)).collect();
        [name.to_string()].into_iter().chain(said).collect::<Vec<_>>().join(", ")
    }
    /// One as it was asked for, and all the rest of it left to chance: nothing, if there is no such thing. Furniture is of the make of
    /// those at `home`, if nobody has asked for anybody's; or, with `far`, of whoever has such things.
    pub fn one(&self, a: &Ask, home: u8, far: bool, seed: u64) -> Option<Stack> {
        let mut r = Rng::new(seed);
        match &self.of {
            Of::Kinds(v) => {
                let id = if a.which == 0 { *r.pick(v) } else { v.iter().copied().find(|i| *i as u32 == a.which)? };
                if id >= WEAR0 {
                    return Some(Stack::garment(Garment::make(id - WEAR0, a.good.clamp(1, 5) as u8, &mut r)));
                }
                if id == SAPLING {
                    let form = (a.by as usize).checked_sub(1).unwrap_or_else(|| r.below(Kin::TREES.len())).min(6) as u8;
                    let kin = Kin { form, leaf: (a.like as u8).checked_sub(1).unwrap_or(form).min(6), vigour: 9 };
                    return Some(Stack { data: kin.pack(), text: Some(kin.name()), ..Stack::new(id, 1) });
                }
                if bred(&[id]) {
                    let mut said = |v: u32, n: usize| if v == 0 { r.below(n) as u32 + 1 } else { v };
                    let (colour, build) = (said(a.by, plant::colours().len()), said(a.good, plant::BUILDS.len()));
                    // (most of them are plain, and hardly any shine)
                    let petals = if a.like == 0 { r.weighted(&[6.0, 2.0, 2.0, 2.0, 1.0]) as u32 + 1 } else { a.like };
                    let dice = r.next_u64();
                    return Some(plant::ordered(id, [colour | build << 8 | petals << 16, dice as u32, (dice >> 32) as u32]));
                }
                let Some(k) = item::prop_of(id) else { return Some(Stack::new(id, 1)) };
                let d = &props::DEFS[k as usize];
                let by = match a.by {
                    0 if far => *r.pick(&(0..10).filter(|c| d.who >> c & 1 == 1).collect::<Vec<u8>>()),
                    0 => props::proper(k, home, 3).0,
                    c => c as u8 - 1,
                };
                let fine = if a.good == 0 { props::proper(k, by, 3).1 } else { a.good as u8 - 1 };
                if !props::fits(k, by, fine) {
                    return None;
                }
                let s = Stack::new(id, 1);
                // (as it would remember it if somebody had taken it off a table: `Stage::bagged`)
                let n = if is_one_like_another(k) { 0 } else { r.next_u64() as u32 | 1 };
                let data = if n == 0 { s.data } else if matches!(d.what, Use::Dress) { 1 } else { n };
                Some(Stack { make: Some([by as u32, fine as u32, n]), data, ..s })
            }
            Of::Arm(c) => {
                let nth = |v: u32| (v as usize).checked_sub(1);
                let p = armed(Some(*c), nth(a.by).map(|i| Maker::ALL[i.min(Maker::ALL.len() - 1)]), nth(a.good).map(|g| g.min(5) as u8), nth(a.like).map(|i| Load::ALL[i.min(Load::ALL.len() - 1)]), &mut Dice::new(seed))?;
                Some(Stack::armed(p))
            }
            Of::Part(s) => {
                let of: Vec<droid::Class> = droid::Class::ALL.into_iter().filter(|c| (a.which == 0 || *c as u32 + 1 == a.which) && models(*c, *s).next().is_some()).collect();
                let c = *(!of.is_empty()).then(|| r.pick(&of))?;
                let of: Vec<usize> = models(c, *s).map(|m| m.0).filter(|m| a.by == 0 || *m as u32 + 1 == a.by).collect();
                let m = *(!of.is_empty()).then(|| r.pick(&of))?;
                let mut l = Limb::new(c, m as u8, *s, r.next_u64() as u32);
                (l.grade, l.coat) = (if a.good == 0 { 5 } else { (a.good - 1).min(5) as u8 }, a.like.min(book::SPRAYS.len() as u32) as u8);
                Some(Stack::part(Lump::from(l)))
            }
            Of::Good(k) => {
                let w = wares::ware(k)?;
                let of: Vec<droid::Class> = droid::Class::ALL.into_iter().filter(|c| (a.which == 0 || *c as u32 + 1 == a.which) && makings(w, *c).next().is_some()).collect();
                let c = *(!of.is_empty()).then(|| r.pick(&of))?;
                let of: Vec<usize> = makings(w, c).map(|m| m.0).filter(|m| a.by == 0 || *m as u32 + 1 == a.by).collect();
                let m = *(!of.is_empty()).then(|| r.pick(&of))?;
                let print = super::wrought::print_of(&Limb::new(c, m as u8, Seat::ArmR, r.next_u64() as u32 & 0x1F_FFFF));
                let grade = if a.good == 0 { 5 } else { a.good.min(5) as u8 };
                super::wrought::looks_like(w, print, grade, (a.like.max(1) - 1) as u8)
            }
        }
    }
    /// The one that stands on the page for all of them.
    pub fn sample(&self, home: u8) -> Stack {
        let a = match &self.of {
            // (an oak, and a red rose)
            Of::Kinds(v) if v[..] == [SAPLING] => Ask { by: 1, ..Ask::default() },
            Of::Kinds(v) if bred(v) => Ask { by: plant::colours().iter().position(|c| c.0 == "crimson").map_or(1, |i| i as u32 + 1), good: 1, like: 1, ..Ask::default() },
            Of::Kinds(v) => Ask { which: v[0] as u32, ..Ask::default() },
            Of::Arm(c) => {
                // (out of the workshop that makes most of them, and a good one)
                let most = |m: &Maker| m.makes().iter().find(|q| q.0 == *c).map_or(0.0, |q| q.1);
                let m = Maker::ALL.iter().enumerate().max_by(|x, y| most(x.1).total_cmp(&most(y.1))).map_or(0, |m| m.0);
                Ask { by: m as u32 + 1, good: 4, ..Ask::default() }
            }
            Of::Part(_) => Ask { which: droid::Class::Basic as u32 + 1, by: 1, ..Ask::default() },
            // (in yellow, as they stand in every catalogue)
            Of::Good(_) => Ask { which: droid::Class::Basic as u32 + 1, by: 4, like: 1, ..Ask::default() },
        };
        self.one(&a, home, false, self.dice(&a)).expect("there is one of everything")
    }
    /// Dice of its own for each of them, so that whatever stands for it is the same one whenever one looks.
    pub fn dice(&self, a: &Ask) -> u64 {
        hash(0x1E27, &[match &self.of { Of::Kinds(v) => v[0] as i64, Of::Arm(c) => 9000 + *c as i64, Of::Part(s) => 9500 + *s as i64, Of::Good(k) => crate::rng::hash_str(9800, k) as i64 }, a.which as i64, a.by as i64, a.good as i64, a.like as i64])
    }
    /// What it is, if it is something that somebody has been made into.
    pub fn good(&self) -> Option<&'static wares::Ware> {
        if let Of::Good(k) = self.of { wares::ware(k) } else { None }
    }
    /// Many at once, to choose from. The first question that is still open is answered in every way there is: one out of every workshop, or
    /// one of every grade; and if there are few answers, there are several to each. With none open they are all alike in what was
    /// asked, and differ in everything else.
    pub fn rack(&self, a: &Ask, home: u8, seed: u64) -> Vec<Stack> {
        let a = self.settle(a);
        let open = self.choices(&a).into_iter().find(|c| a.get(c.at) == 0 && !c.usual);
        let mut out: Vec<Stack> = vec![];
        let mut lay = |s: Option<Stack>| if let Some(s) = s.filter(|s| out.len() < MOST && !out.contains(s)) { out.push(s) };
        let worn = match &self.of { Of::Kinds(v) => (if v.len() == 1 { v[0] } else { a.which as u16 }).checked_sub(WEAR0), _ => None };
        if let Some(g) = worn {
            // in every colour it is cut from, and every pattern
            let d = &wardrobe::DEFS[g as usize];
            for (n, pat) in d.pats.iter().enumerate() {
                for (m, c) in d.a.iter().enumerate() {
                    let g = Garment::make(g, a.good.clamp(1, 5) as u8, &mut Rng::new(hash(seed, &[n as i64, m as i64])));
                    lay(Some(Stack::garment(Garment { a: Rgb::hex(*c), pat: *pat, ..g })));
                }
            }
            return out;
        }
        if matches!(&self.of, Of::Kinds(v) if v[..] == [SAPLING]) {
            // every tree with its own leaves; and of one of them, a cross with every other
            let (at, n) = if a.by == 0 { (1, 7) } else { (3, 6) };
            lay(self.one(&a, home, false, seed).filter(|_| a.by != 0));
            (1..=n).filter(|_| a.by == 0 || a.like == 0).for_each(|i| lay(self.one(&a.with(at, i), home, false, seed)));
            return out;
        }
        let rounds = open.as_ref().map_or(LAID, |c| LAID.div_ceil(c.of.len()).clamp(1, 4));
        for n in 0..rounds {
            // first as they are made at home, and after that as others make them
            let far = n > 0 && open.is_some();
            if n == 0 && matches!((&self.of, &open), (Of::Part(_), Some(Choice { at: 3, .. }))) {
                // (in the paint it came in, before all others)
                lay(self.one(&a, home, far, hash(seed, &[0])));
            }
            match &open {
                Some(c) => c.of.iter().for_each(|o| lay(self.one(&a.with(c.at, o.0), home, far, hash(seed, &[n as i64, o.0 as i64])))),
                None => lay(self.one(&a, home, far, hash(seed, &[n as i64]))),
            }
        }
        out
    }
}

/// Is it a flower: something that is bred, and not made?
fn bred(v: &[u16]) -> bool {
    matches!(v, [FLOWER_SEED | CUT_FLOWER])
}
/// Flowers that somebody in this world has raised, or that grow wild in it, as far as they are what was asked for: whatever is rarest first, and no more
/// than there is room for beside those out of the catalogue ([`Row::rack`]).
pub fn strains(soc: &Society, id: u16, a: &Ask) -> Vec<Stack> {
    let fits = |b: &Bloom| plant::asked_as(b).into_iter().zip([a.by, a.good, a.like]).all(|(is, wanted)| wanted == 0 || is == wanted);
    let mut v: Vec<(u32, f32)> = (1..=soc.strains.len() as u32).filter_map(|n| soc.strain(n).map(|s| (n, Bloom::of(&s.genes)))).filter(|s| fits(&s.1)).map(|(n, b)| (n, plant::rarity(&b))).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    v.into_iter().take(LAID).map(|(n, _)| Stack { id, ..soc.seed_packet(n, 1) }).collect()
}
/// What a flower out of the catalogue looks like, for whoever draws it: nought, if it is none.
pub fn bloom(s: &Stack) -> u32 {
    s.make.filter(|_| bred(&[s.id])).map_or(0, |m| plant::encode(&Bloom::of(&plant::to_order(m))))
}

// ------------------------------------------------------------------ by its name

/// Something that somebody may have meant.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub sort: usize,
    pub row: usize,
    pub ask: Ask,
}
/// What some people call it, and what it is called here.
const ALSO: &[(&str, &str)] = &[
    ("ammo", "ammunition"), ("bullet", "cartridge"), ("couch", "settee"), ("closet", "wardrobe"), ("fridge", "refrigerator"), ("tv", "television"), ("telly", "television"), ("phone", "telephone"), ("pants", "trousers"), ("sweater", "jumper"), ("robot", "android"), ("candy", "sweet"),
    ("trash", "rubbish"), ("garbage", "rubbish"), ("lumber", "timber"), ("wood", "timber"), ("curb", "kerbstone"), ("sidewalk", "paving"), ("gem", "gems"), ("drug", "medicine"), ("meds", "medicine"), ("stove", "stoves"), ("booze", "strong drink"), ("alcohol", "strong drink"),
    ("cop", "uniforms"), ("police", "uniforms"), ("cement", "concrete"), ("gun", "weapon"), ("electric", "neon"), ("closestool", "privies"), ("bathroom", "bath"), ("cupboard", "cupboards"), ("pillow", "cushion"), ("corn", "maize"), ("skull", "bone"), ("tree", "sapling"), ("red", "crimson"), ("purple", "violet"),
];
/// Whatever goes by these words, the likeliest first. Every word has to say something: what the thing is called, what stands on its place
/// or on its page, or what one could ask of it. So "oak" is a tree and all that is made of it, "cinderlock rifle" is a rifle out of that
/// workshop, "yukimori chair" a chair as they make them there, "porcelain nandroid arm" an arm, and "rifle ammo" what goes into a rifle.
pub fn find(words: &str) -> Vec<Found> {
    let low = words.to_lowercase();
    let words: Vec<&str> = low.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-').filter(|w| !w.is_empty()).take(8).collect();
    if words.is_empty() {
        return vec![];
    }
    let whole = words.join(" ");
    // (one of them, or several; and by the name it has elsewhere)
    let has = |hay: &str, w: &str| hay.contains(w) || w.len() > 3 && w.strip_suffix('s').is_some_and(|w| hay.contains(w));
    let says = |hay: &str, w: &str| has(hay, w) || ALSO.iter().any(|a| (a.0 == w || w.strip_suffix('s') == Some(a.0)) && hay.contains(a.1));
    // how well a name goes with the words, or with what they are called here: nought is best
    let here: Vec<&str> = words.iter().map(|w| ALSO.iter().find(|a| a.0 == *w || w.strip_suffix('s') == Some(a.0)).map_or(*w, |a| a.1)).collect();
    let ours = here.join(" ");
    let near = |name: &str, whole: &str, first: &str| {
        let mut n = name.split([' ', '-']);
        if name == whole { 0 } else if name.starts_with(whole) { 1 } else if n.clone().any(|n| n == first) { 2 } else if n.any(|n| n.starts_with(first)) { 3 } else { 4 }
    };
    let fit = |name: &str| near(name, &whole, words[0]).min(near(name, &ours, here[0]));
    let mut out: Vec<(u8, Found)> = vec![];
    for (s, sort) in sorts().iter().enumerate() {
        let page = sort.name.to_lowercase();
        for (r, row) in sort.rows.iter().enumerate() {
            let place = row.name.to_lowercase();
            let mut hit = |score: u8, ask: Ask| out.push((score, Found { sort: s, row: r, ask }));
            let left = |hays: &[&str]| words.iter().copied().filter(|w| !hays.iter().any(|h| says(h, w))).collect::<Vec<&str>>();
            match &row.of {
                Of::Kinds(v) => {
                    if v.len() > 1 && left(&[&place]).is_empty() {
                        hit(fit(&place), Ask::default());
                    } else if words.len() == 1 || bred(v) {
                        // (only whose it is to be: then it is everything they make. And nobody asks for the flower seed of a crimson rose)
                        let mut ask = Ask::default();
                        if answer(row, &mut ask, &words) && ask.by != 0 {
                            hit(if bred(v) { 6 } else { 8 }, ask);
                        }
                    }
                    for id in v {
                        let name = item::def(*id).name.to_lowercase();
                        let mut ask = Ask { which: if v.len() > 1 { *id as u32 } else { 0 }, ..Ask::default() };
                        let rest = left(&[&name]);
                        // what goes into a gun is known by the gun
                        let feeds = if matches!(item::def(*id).kind, What::Ammo) { Class::ALL.iter().filter(|c| feed(**c) == *id).map(|c| c.name()).collect::<Vec<_>>().join(" ") } else { String::new() };
                        if rest.len() < words.len() && answer(row, &mut ask, &rest) {
                            hit(1 + fit(&name), ask);
                        } else if left(&[&name, &place, &page, &feeds]).is_empty() {
                            hit(if rest.len() < words.len() { 5 } else { 7 }, Ask { which: ask.which, ..Ask::default() });
                        }
                    }
                }
                Of::Arm(c) => {
                    let mut ask = Ask::default();
                    let rest = left(&[c.name(), &place]);
                    if answer(row, &mut ask, &rest) {
                        hit(if rest.len() == words.len() { 6 } else { fit(c.name()) }, ask);
                    } else if left(&[c.name(), &page]).is_empty() {
                        hit(7, Ask::default());
                    }
                }
                Of::Part(_) | Of::Good(_) => {
                    let (name, sort) = match &row.of { Of::Part(seat) => (seat.name(), "android parts"), _ => (row.name.as_str(), "great works") };
                    let rest = left(&[name, &place, sort]);
                    let score = if rest.len() == words.len() { 6 } else { fit(name) };
                    // (a model is one of a class, and nobody says of which)
                    let mut ask = Ask::default();
                    if answer(row, &mut ask, &rest) {
                        hit(score, ask);
                    } else {
                        for c in droid::Class::ALL {
                            let mut ask = Ask { which: c as u32 + 1, ..Ask::default() };
                            let rest: Vec<&str> = rest.iter().copied().filter(|w| !has(c.name(), w)).collect();
                            if answer(row, &mut ask, &rest) {
                                hit(score, ask);
                            }
                        }
                    }
                }
            }
        }
    }
    out.sort_by_key(|f| f.0);
    let mut had: Vec<Found> = vec![];
    for (_, f) in out {
        if had.len() < MOST && !had.contains(&f) {
            had.push(f);
        }
    }
    had
}
/// Do the words that are left over answer anything one could be asked about it? Then they have.
fn answer(row: &Row, ask: &mut Ask, words: &[&str]) -> bool {
    // (four letters of a name are enough to know it by)
    let goes = |n: &str, w: &str| n == w || w.len() > 3 && n.starts_with(w);
    let means = |n: &str, w: &str| goes(n, w) || ALSO.iter().any(|a| a.0 == w && goes(n, a.1));
    words.iter().all(|w| {
        let hit = row.choices(ask).into_iter().filter(|c| c.at != 0 || !matches!(row.of, Of::Kinds(_))).filter(|c| ask.get(c.at) == 0).find_map(|c| c.of.iter().find(|o| o.1.to_lowercase().split([' ', '-']).any(|n| means(n, w))).map(|o| (c.at, o.0)));
        hit.map(|(k, v)| *ask = ask.with(k, v)).is_some()
    })
}

// ------------------------------------------------------------------ having it

/// What somebody is told who has no room left.
const FULL: &str = "Your bag is full.";
impl Stage {
    /// The player helps themselves to `n` of something; to a whole stack of it, with 0. It goes to a certain place in the bag, and whatever is
    /// there moves over; or onto a pile of its like, or wherever there is room. Says where it is, or why it is not (coins go into the purse, and
    /// are nowhere). Only in creative mode, and nobody has here what is not for their age.
    pub fn help_yourself(&mut self, s: &Stack, n: u16, to: Option<usize>) -> Result<Option<usize>, &'static str> {
        if !self.creative {
            return Err("There is only plenty of everything in creative mode.");
        }
        if !self.may_have(PLAYER, s.id) {
            return Err("That is not for somebody your age.");
        }
        if s.id == COIN {
            self.me().coins += if n == 0 { 100.0 } else { n as f32 };
            return Ok(None);
        }
        // ---- whatever goes about by itself does not go into any bag: it stands there
        if let Some((w, print, grade)) = super::wrought::given::on_the_slip(s) {
            return self.has_one_made(w, print, grade).map(|_| None);
        }
        // ---- somebody has to have been made into it, and there has to be a page about that
        let mut more: Vec<Stack> = vec![];
        let own = match super::wrought::what_it_is(s).filter(|_| s.no() == 0) {
            None => None,
            Some((w, shape, pieces, grade)) => {
                let of = super::wrought::of_print(super::wrought::print_on(s)).unwrap_or((droid::Class::Basic, 3, 7));
                let taken = self.me().bag.slots.iter().flatten().count();
                if taken + pieces > BAG { return Err(FULL) }
                let mut v = self.soc.is_had_for_nothing(w.id, of, grade, shape, PLAYER)?;
                more = v.split_off(1.min(v.len()));
                v.pop()
            }
        };
        let s = own.as_ref().unwrap_or(s);
        let max = s.def().stack.max(1);
        let s = Stack { n: if n == 0 { max } else { n.min(max) }, owner: 0, ..self.soc.raised(s) };
        let bag = &mut self.me().bag;
        if bag.slots.len() < BAG {
            bag.slots.resize(BAG, None);
        }
        let free = bag.slots.iter().position(|t| t.is_none());
        let at = match to.filter(|i| *i < bag.slots.len()) {
            // a pile that is not full yet is made full before another is begun
            None => bag.slots.iter().position(|t| t.as_ref().is_some_and(|t| t.joins(&s) && t.n < max)).or(free).ok_or(FULL)?,
            Some(i) => {
                if bag.slots[i].as_ref().is_some_and(|t| !t.joins(&s)) {
                    bag.slots.swap(i, free.ok_or(FULL)?);
                }
                i
            }
        };
        let (id, n) = (s.id, s.n);
        match &mut bag.slots[at] {
            Some(t) => t.n = t.n.saturating_add(n).min(max),
            t => *t = Some(s),
        }
        more.into_iter().for_each(|s| { bag.add(s); });
        // (and something to feed it with, as whoever hands out weapons sees to: into the bag and not onto the belt, if there is room)
        let feed = class_of(id).map_or(0, feed);
        if feed != 0 && bag.count(feed) < 12 {
            let s = Stack::new(feed, item::def(feed).stack.min(24));
            let pile = |t: &Option<Stack>| t.as_ref().is_some_and(|t| t.joins(&s) && t.n + s.n <= s.def().stack);
            if let Some(i) = bag.slots.iter().position(pile).or_else(|| (super::hands::BELT..bag.slots.len()).chain(0..super::hands::BELT).find(|i| bag.slots[*i].is_none())) {
                match &mut bag.slots[i] {
                    Some(t) => t.n += s.n,
                    t => *t = Some(s),
                }
            }
        }
        Ok(Some(at))
    }
    /// Put back where it came from, and gone. A collar that is round somebody's neck, and a head with somebody in it, are not to be got rid
    /// of like that.
    pub fn be_rid_of(&mut self, at: usize, n: u16) -> bool {
        if !self.creative {
            return false;
        }
        let Some(q) = self.me().bag.slots.get_mut(at) else { return false };
        let Some(s) = q.as_mut().filter(|s| !s.locked()) else { return false };
        s.n = s.n.saturating_sub(if n == 0 { u16::MAX } else { n });
        if s.n == 0 {
            *q = None;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::handle::tests::room;
    use super::*;

    fn kinds(r: &Row) -> Vec<u16> {
        match &r.of { Of::Kinds(v) => v.clone(), Of::Arm(c) => vec![id_of(*c)], Of::Part(Seat::Head) => vec![DROID_HEAD], Of::Good(k) => wares::ware(k).map_or(vec![], |w| match w.goes { Goes::Arm(v) => v.iter().map(|c| id_of(*c)).collect(), _ => w.items() }), Of::Part(Seat::Torso) => vec![DROID_TORSO], Of::Part(s) => vec![if s.arm() { DROID_ARM } else { DROID_LEG }] }
    }
    fn open(name: &str) -> &'static Row {
        sorts().iter().flat_map(|s| &s.rows).find(|r| r.name == name).unwrap_or_else(|| panic!("a place for {name}"))
    }

    /// Everything that can be had is on some page, and on no two; and the table speaks of nothing that is not there.
    #[test]
    fn everything_has_its_place() {
        let (pages, wrong) = sorted();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        let mut n: FxHashMap<u16, Vec<String>> = FxHashMap::default();
        for s in &pages {
            assert!(!s.rows.is_empty() && !s.says.is_empty(), "{} is empty", s.name);
            for r in &s.rows {
                assert!(!kinds(r).is_empty() && !r.name.is_empty(), "an empty place under {}", s.name);
                // (both arms are called an arm)
                // (nor is a weapon out of the great works a kind of its own)
                kinds(r).into_iter().filter(|_| !matches!(r.of, Of::Part(Seat::ArmL | Seat::LegL)) && r.good().is_none_or(|w| !matches!(w.goes, Goes::Arm(_)))).for_each(|i| n.entry(i).or_default().push(format!("{}: {}", s.name, r.name)));
            }
        }
        for i in item::all() {
            let at = n.get(&i).map_or(0, Vec::len);
            assert_eq!(at, !is_nothing(i) as usize, "{} is in {at} places: {:?}", item::def(i).name, n.get(&i));
        }
        assert!(pages.iter().map(|s| s.rows.len()).sum::<usize>() < 1000, "that is no longer sorted, that is a heap");
    }

    /// A thing that nobody has thought of here would be put where one looks for it.
    #[test]
    fn a_new_thing_sorts_itself() {
        for i in item::all().filter(|i| !is_nothing(*i)) {
            let (page, place) = stray(i);
            let s = SORTED.iter().find(|s| s.0 == page).unwrap_or_else(|| panic!("no page is called {page}"));
            assert!(place.is_empty() || s.3.iter().any(|r| r.0 == place), "{page} has no place that is called {place}");
        }
        for (name, page) in [("oak door", "Doors & windows"), ("forge", "Workbenches"), ("fern", "Plants"), ("torch", "Light"), ("flesh", "Husbandry"), ("thatch", "Roofs"), ("oak planks", "Walls & floors"), ("oak log", "Ground"), ("steel plate", "Metal"), ("red brick", "Masonry"), ("chair", "Furniture"), ("kimono", "Clothing"), ("morphine", "Medicine"), ("axe", "Tools"), ("rifle", "Weapons"), ("piano", "Books & play")] {
            assert_eq!(stray(item::by_name(name).expect(name)).0, page, "{name}");
        }
    }

    /// Whatever can be asked for can be had, and is what was asked for.
    #[test]
    fn one_gets_what_one_asks_for() {
        for r in sorts().iter().flat_map(|s| &s.rows) {
            let (mine, any) = (kinds(r), Ask::default());
            let s = r.sample(0);
            assert!(mine.contains(&s.id) && s == r.sample(0), "{}: {s:?}", r.name);
            let lists = r.choices(&any);
            assert!(r.deep(&any) || lists.is_empty() && mine.len() == 1, "{}", r.name);
            let mut asks = vec![any];
            for c in &lists {
                assert!(c.of.len() > 1 && c.of.iter().all(|o| o.0 != 0), "{}: {c:?}", r.name);
                asks.extend([0, c.of.len() / 2, c.of.len() - 1].map(|i| any.with(c.at, c.of[i].0)));
            }
            if let Some(c) = lists.first() {
                // and one thing after the other, as far as it goes
                let mut a = any.with(c.at, c.of[0].0);
                while let Some(c) = r.choices(&a).into_iter().find(|c| a.get(c.at) == 0) {
                    a = a.with(c.at, c.of[c.of.len() - 1].0);
                    asks.push(a);
                }
            }
            for a in asks {
                assert_eq!(r.settle(&a), a, "{}", r.name);
                let v = r.rack(&a, 5, 77);
                assert!(!v.is_empty() && v.len() <= MOST, "{}: {} for {a:?}", r.name, v.len());
                for s in &v {
                    assert!(mine.contains(&s.id) && s.n == 1 && s.owner == 0, "{}: {s:?}", r.name);
                    assert!(!matches!(r.of, Of::Kinds(_)) || a.which == 0 || s.id as u32 == a.which);
                    if let Of::Arm(c) = r.of {
                        let p = s.piece.expect("one in particular");
                        assert!(p.class == c && (a.by == 0 || p.maker as u32 + 1 == a.by) && (a.good == 0 || p.grade as u32 + 1 == a.good) && (a.like == 0 || p.load as u32 + 1 == a.like), "{}: {a:?} is not {p:?}", r.name);
                    }
                    if let Of::Part(seat) = r.of {
                        let l = s.lump.as_ref().expect("one in particular").limb;
                        assert!(l.seat == seat && l.soul == 0 && (a.which == 0 || l.class as u32 + 1 == a.which) && (a.by == 0 || l.model as u32 + 1 == a.by) && l.grade as u32 + 1 == if a.good == 0 { 6 } else { a.good } && l.coat as u32 == a.like || a.like == 0, "{}: {a:?} is not {l:?}", r.name);
                    }
                    if let Some(k) = item::prop_of(s.id) {
                        let [c, t, _] = s.make.expect("whose make it is");
                        assert!(props::fits(k, c as u8, t as u8) && (a.by == 0 || c + 1 == a.by) && (a.good == 0 || t + 1 == a.good), "{}: {a:?} is not {s:?}", r.name);
                        // (and that is said of it, wherever it can be seen)
                        let (said, seen) = (work(s).unwrap_or_default(), vary(k));
                        assert!(said.contains(PEOPLES[c as usize]) == seen[0] && said.contains(FINE[t as usize]) == seen[1], "{}: {s:?} is said to be \"{said}\"", r.name);
                    }
                    if s.id == SAPLING {
                        let k = Kin::unpack(s.data);
                        // (of one tree, crosses with all the others are laid out as well)
                        let own = k.leaf == k.form;
                        assert!((a.by == 0 || k.form as u32 + 1 == a.by) && (if a.like == 0 { own || a.by != 0 } else { k.leaf as u32 + 1 == a.like }) && s.text.as_deref() == Some(&k.name()), "{a:?} is not {k:?}");
                        assert!(r.one(&a, 5, false, 9).is_some_and(|s| Kin::unpack(s.data).leaf == if a.like == 0 { Kin::unpack(s.data).form } else { a.like as u8 - 1 }), "{a:?}");
                    }
                    if bred(&[s.id]) {
                        let b = Bloom::of(&plant::to_order(s.make.expect("how it was ordered")));
                        assert!(plant::asked_as(&b).into_iter().zip([a.by, a.good, a.like]).all(|(is, wanted)| wanted == 0 || is == wanted) && bloom(s) == plant::encode(&b), "{a:?} is not {b:?}");
                    }
                    if let Some(w) = r.good() {
                        // (as good as was asked for, and of that model; and there is nobody in it yet)
                        let (k, _, _, g) = super::super::wrought::what_it_is(s).expect("one of them");
                        let of = super::super::wrought::of_print(super::super::wrought::print_on(s)).expect("it was somebody's");
                        assert!(k.id == w.id && s.no() == 0 && (a.good == 0 && g == 5 || g as u32 == a.good) && (a.which == 0 || of.0 as u32 + 1 == a.which) && (a.by == 0 || of.1 as u32 + 1 == a.by), "{}: {a:?} is not {s:?}", r.name);
                    } else if let Some(g) = &s.wear {
                        assert!(g.quality as u32 == a.good.max(1) && g.def == s.id - WEAR0 && g.def().a.iter().any(|c| Rgb::hex(*c) == g.a), "{}: {a:?} is not {g:?}", r.name);
                    } else {
                        assert!(s.id < WEAR0, "{} is only the name of one, and nobody can put that on", r.name);
                    }
                }
            }
        }
    }

    /// One out of every workshop, and one of every grade when it is to be one of theirs, as the gardener has them; and there is more to choose from
    /// where there is more behind it.
    #[test]
    fn a_drawer_shows_what_there_is() {
        let pistols = open("pistols");
        let by = pistols.choices(&Ask::default())[0].of.clone();
        let v = pistols.rack(&Ask::default(), 0, 3);
        assert!(by.iter().all(|m| v.iter().any(|s| s.piece.is_some_and(|p| p.maker as u32 + 1 == m.0))));
        let v = pistols.rack(&Ask { by: by[0].0, ..Ask::default() }, 0, 3);
        assert!((0..5).all(|g| v.iter().any(|s| s.piece.is_some_and(|p| p.grade == g))));
        // a chair as everybody makes them, and every sort of chair as they make them at home
        let chair = item::by_name("chair").expect("a chair") as u32;
        let v = open("Chairs").rack(&Ask { which: chair, ..Ask::default() }, 0, 3);
        let mut by: Vec<u32> = v.iter().filter_map(|s| s.make.map(|m| m[0])).collect();
        by.dedup();
        assert!(by.len() >= 9, "{by:?}");
        let v = open("Chairs").rack(&Ask::default(), 0, 3);
        assert!(v[0].id as u32 == chair && v[0].make.is_some_and(|m| m[0] == 0), "{:?}", v[0]);
        // a hat in every colour it comes in
        let cap = item::by_name("cap").expect("a cap");
        let v = open("Hats").rack(&Ask { which: cap as u32, ..Ask::default() }, 0, 3);
        assert!(wardrobe::DEFS[(cap - WEAR0) as usize].a.iter().all(|c| v.iter().any(|s| s.wear.as_ref().is_some_and(|g| g.a == Rgb::hex(*c)))));
        // and somebody's arm in every paint there is
        let v = open("left arms").rack(&Ask { which: 1, by: 1, ..Ask::default() }, 0, 3);
        assert_eq!(v.len(), book::SPRAYS.len() + 1);
        // other dice, other things; the same dice, the same ones
        assert!(pistols.rack(&Ask::default(), 0, 3) == pistols.rack(&Ask::default(), 0, 3) && pistols.rack(&Ask::default(), 0, 3) != pistols.rack(&Ask::default(), 0, 4));
    }

    /// Flowers and trees are bred, and not made: there is one of every colour, and it is a flower like any other as soon as somebody has it.
    #[test]
    fn what_is_bred_can_be_ordered() {
        let (seed, sapling) = (open("flower seed"), open("sapling"));
        let colours = seed.choices(&Ask::default())[0].of.clone();
        for c in ["white", "crimson", "yellow", "blue", "violet"] {
            assert!(colours.iter().any(|o| o.1 == c), "no {c} flowers: {colours:?}");
        }
        let v = seed.rack(&Ask::default(), 0, 5);
        assert!(v.len() == colours.len() && v.iter().zip(&colours).all(|(s, c)| s.text.as_ref().is_some_and(|t| t.contains(&c.1))), "{:?}", v.iter().map(|s| s.text.clone()).collect::<Vec<_>>());
        // every one of them can be had, and is written down once, however often one has it
        let mut st = room();
        st.creative = true;
        let shining = seed.rack(&Ask { by: colours[0].0, like: 5, ..Ask::default() }, 0, 5)[0].clone();
        let had = st.soc.strains.len();
        let at = st.help_yourself(&shining, 1, None).expect("there is room").expect("a place for it");
        assert_eq!(st.help_yourself(&shining, 0, None), Ok(Some(at)));
        let s = st.soc.p(PLAYER).bag.slots[at].clone().expect("a packet");
        let x = st.soc.strain(s.data).expect("it is in the register").clone();
        assert!(st.soc.strains.len() == had + 1 && s.make.is_none() && s.n == s.def().stack && x.look == bloom(&shining) && Some(&x.name) == shining.text.as_ref() && x.name.starts_with("shining"), "{s:?} {x:?}");
        // it breeds true, and is among those that this world has from now on
        let n = st.soc.cross(s.data, s.data, PLAYER).expect("two of them");
        assert!(st.soc.strain(n).is_some_and(|y| y.look == x.look || Bloom::of(&y.genes).name == Bloom::of(&x.genes).name));
        let own = |a: Ask| strains(&st.soc, CUT_FLOWER, &a).into_iter().filter(|q| q.id == CUT_FLOWER && q.data == s.data).count();
        assert_eq!([own(Ask::default()), own(Ask { like: 5, ..Ask::default() }), own(Ask { like: 1, ..Ask::default() })], [1, 1, 0]);
        // and an oak is an oak, whosever leaves it has
        let v = sapling.rack(&Ask::default(), 0, 5);
        assert_eq!(v.iter().map(|s| s.text.clone().unwrap_or_default()).collect::<Vec<_>>(), Kin::TREES.map(|t| format!("{t} sapling")));
        let v = sapling.rack(&Ask { by: 1, ..Ask::default() }, 0, 5);
        assert!(v.len() == 6 && v[0] == sapling.sample(3) && v.iter().any(|s| s.text.as_deref() == Some("cherry-leaved oak sapling")), "{v:?}");
        assert_eq!(st.help_yourself(&v[3], 1, None).map(|i| i.is_some()), Ok(true));
        assert!(st.soc.p(PLAYER).bag.iter().any(|s| s.id == SAPLING && s.data == v[3].data));
    }

    /// In creative mode there is something to be made at every bench, and it turns out as it would for a master. Otherwise nothing is made at a till.
    #[test]
    fn no_bench_asks_for_a_trade() {
        let mut st = room();
        let benches: Vec<u16> = (1..BLOCKS.len() as u16).filter(|i| BLOCKS[*i as usize].kind == block::Kind::Model && *i != block::ST_SEWING).collect();
        let bare: Vec<u16> = benches.iter().copied().filter(|b| st.recipes(*b).is_empty()).collect();
        assert!(bare.contains(&block::ST_REGISTER) && bare.contains(&block::ST_ALTAR), "{bare:?}");
        let own = st.recipes(block::ST_ANVIL);
        st.creative = true;
        for b in &benches {
            let v = st.recipes(*b);
            assert!(!v.is_empty() && v.iter().all(|(i, _)| RECIPES[*i].station != 0), "nothing is made at a {}", BLOCKS[*b as usize].name);
        }
        assert_eq!(st.recipes(block::ST_ANVIL), own, "it has work of its own");
        // a tool, made at a till
        let i = st.recipes(block::ST_REGISTER).into_iter().map(|r| r.0).find(|i| { let d = item::def(RECIPES[*i].make.0); d.stack == 1 && matches!(d.kind, What::Use(_)) }).expect("a tool");
        for _ in 0..12 {
            st.me().bag = Bag::sized(BAG);
            for (id, n) in RECIPES[i].take {
                st.give(Stack::new(*id, *n));
            }
            assert!(st.make(i));
            assert!(st.me().bag.iter().any(|s| s.id == RECIPES[i].make.0 && s.q <= 2), "a master would have done better");
        }
    }

    /// Everything is found by its own name, and by what else somebody might call it.
    #[test]
    fn it_is_found_by_its_name() {
        for (s, sort) in sorts().iter().enumerate() {
            for (r, row) in sort.rows.iter().enumerate() {
                if let Of::Kinds(v) = &row.of {
                    for i in v {
                        let name = item::def(*i).name;
                        let v = find(name);
                        assert!(v.iter().take(12).any(|f| f.sort == s && f.row == r && (f.ask.which == *i as u32 || f.ask.which == 0)), "{name}: {:?}", v.first());
                    }
                }
            }
        }
        let first = |w: &str| { let f = find(w).into_iter().next().unwrap_or_else(|| panic!("nothing goes by \"{w}\"")); let r = &sorts()[f.sort].rows[f.row]; (r.name.clone(), r.one(&f.ask, 0, false, 1).expect("one of them")) };
        assert_eq!(first("oak door").1.id, block::DOOR_OAK);
        assert!(first("cinderlock rifle").1.piece.is_some_and(|p| p.maker == Maker::Cinderlock && p.class == Class::Rifle));
        assert!(first("Porcelain Nandroid Left Arm").1.lump.is_some_and(|l| l.limb.class == droid::Class::Nandroid && l.limb.seat == Seat::ArmL && l.limb.coat == 1));
        assert!(first("clementine head").1.lump.is_some_and(|l| l.limb.model().name == "Clementine"));
        assert!(first("yukimori chair").1.make.is_some_and(|m| m[0] == 5));
        assert_eq!(first("ragged kimono").1.wear.map(|g| g.quality), Some(5));
        assert_eq!(first("rifle ammo").1.id, HEAVY_ROUND);
        assert_eq!((first("couch").0.as_str(), first("pants").0.as_str(), first("fridge").0.as_str()), ("Settees", "Trousers", "refrigerator"));
        assert!(find("hearthvale").len() > 40, "everything they make");
        assert!(first("crimson campion").1.text.is_some_and(|t| t.contains("crimson") && t.ends_with("campion")));
        assert!(first("red rose").1.text.is_some_and(|t| t.contains("crimson") && t.ends_with("rose")));
        // (bluebells are blue flowers as well)
        assert!(find("blue flower").iter().take(6).any(|f| sorts()[f.sort].rows[f.row].name == "flower seed" && f.ask.by != 0));
        assert_eq!((first("cherry sapling").1.text.as_deref(), first("cherry tree").1.text.as_deref()), (Some("cherry sapling"), Some("cherry sapling")));
        assert!(find("").is_empty() && find("  ").is_empty() && find("no such thing").is_empty());
    }

    /// One helps oneself in creative mode and at no other time; and it is in the bag, where one wanted it.
    #[test]
    fn helping_oneself() {
        let mut st = room();
        let (oak, axe) = (Stack::new(block::OAK, 1), Stack::new(AXE, 1));
        assert!(st.help_yourself(&oak, 0, None).is_err() && st.me().bag.is_empty(), "there is nothing for nothing");
        st.creative = true;
        // a whole stack; one; and what is not full is made full before there is another
        assert_eq!(st.help_yourself(&oak, 1, None), Ok(Some(0)));
        assert_eq!(st.help_yourself(&oak, 1, None), Ok(Some(0)));
        assert_eq!(st.me().bag.count(block::OAK), 2);
        assert_eq!(st.help_yourself(&oak, 0, None), Ok(Some(0)));
        assert_eq!(st.me().bag.count(block::OAK), 64);
        assert_eq!(st.help_yourself(&oak, 0, None), Ok(Some(1)));
        // into a certain place, and what was there moves over
        assert_eq!(st.help_yourself(&axe, 0, Some(1)), Ok(Some(1)));
        let bag = &st.me().bag;
        assert!(bag.slots[1].as_ref().is_some_and(|s| s.id == AXE && s.n == 1) && bag.count(block::OAK) == 128, "{:?}", bag.slots);
        // a weapon comes with something to feed it with, once
        let gun = open("pistols").sample(0);
        assert_eq!(st.help_yourself(&gun, 0, Some(5)), Ok(Some(5)));
        let n = st.me().bag.count(ROUND);
        assert!(n >= 12 && st.me().bag.slots[5].as_ref().is_some_and(|s| s.piece == gun.piece && s.data > 0), "{n}");
        assert!(st.help_yourself(&gun, 0, None).is_ok() && st.me().bag.count(ROUND) == n);
        // coins are for the purse
        let had = st.me().coins;
        assert!(st.help_yourself(&Stack::new(COIN, 1), 0, None) == Ok(None) && st.me().coins == had + 100.0 && st.me().bag.count(COIN) == 0);
        // a full bag is full, but a pile in it has room all the same
        while st.help_yourself(&axe, 0, None).is_ok() {}
        assert!(st.me().bag.slots.iter().all(|s| s.is_some()) && st.help_yourself(&axe, 0, Some(0)) == Err(FULL));
        assert!(st.be_rid_of(0, 60) && st.me().bag.slots[0].as_ref().is_some_and(|s| s.n == 4));
        assert_eq!(st.help_yourself(&oak, 0, None), Ok(Some(0)));
        // and it is as easily got rid of; but not a collar that somebody has on
        assert!(st.be_rid_of(0, 0) && st.me().bag.slots[0].is_none() && !st.be_rid_of(0, 0) && !st.be_rid_of(99, 0));
        st.me().bag.slots[0] = Some(Stack { data: 7, ..Stack::new(COLLAR, 1) });
        assert!(!st.be_rid_of(0, 0) && st.me().bag.slots[0].is_some());
        st.creative = false;
        assert!(!st.be_rid_of(1, 0), "nor is anything got rid of so easily when it counts");
    }

    /// Whoever is not grown has no drink there, and no guns.
    #[test]
    fn not_for_somebody_that_age() {
        let mut st = room();
        st.creative = true;
        let t = st.soc.clock.t;
        st.me().born = t - 12.0 * 48.0 * 1440.0;
        assert!(st.help_yourself(&open("pistols").sample(0), 0, None).is_err() && st.help_yourself(&Stack::new(ROUND, 1), 0, None).is_err());
        assert!(st.help_yourself(&open("Strong drink").sample(0), 1, None).is_err() && st.me().bag.is_empty());
        assert!(st.help_yourself(&open("Toys").sample(0), 1, None).is_ok());
    }
}
