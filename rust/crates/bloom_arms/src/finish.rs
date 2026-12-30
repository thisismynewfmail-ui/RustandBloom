//! Finishes: what a maker makes things of, and in what colours. This is only the list of them; how each is mixed is in the
//! maker's own file under `coats/`.

use crate::class::Class;
use crate::coats::*;
use crate::dice::Dice;
use crate::look::Look;
use crate::maker::Maker;
use crate::mods;
use crate::parts::Mods;

pub struct Finish {
    /// what it is called on a card; never changes
    pub id: &'static str,
    pub maker: Maker,
    pub weight: f32,
    /// the least grade it is found on
    pub least: u8,
    /// the materials; the dice are for whatever may differ from one to the next
    pub look: fn(&mut Dice) -> Look,
    pub mods: Mods,
}

pub fn no(id: &str) -> Option<u16> {
    FINISHES.iter().position(|f| f.id == id).map(|i| i as u16)
}
pub fn pick(maker: Maker, _class: Class, grade: u8, d: &mut Dice) -> u16 {
    let w: Vec<f32> = FINISHES.iter().map(|f| if f.maker == maker && f.least <= grade { f.weight } else { 0.0 }).collect();
    d.weighted(&w) as u16
}

macro_rules! finishes {
    ($($id:literal $m:ident $w:literal $least:literal ($($f:ident $v:literal),*) $look:expr;)*) => {
        /// (Saved by place: add at the end.)
        pub static FINISHES: &[Finish] = &[$(Finish { id: $id, maker: Maker::$m, weight: $w, least: $least, mods: mods!($($f $v),*), look: $look }),*];
    };
}
finishes! {
    "smithy grey" Hob 1.0 0 () hob::smithy_grey;
    "case and gilt" Verrier 1.0 0 () verrier::case_and_gilt;
    "khaki" Quietline 1.0 0 () quietline::khaki;
    "coil works" Raijin 1.0 0 () raijin::coil_works;
    "salt-worn" Wrackham 1.0 0 () wrackham::salt_worn;
    "red brass" Cinderlock 1.0 0 () cinderlock::red_brass;
    "soot and tallow" Cinderlock 0.9 0 () cinderlock::soot_and_tallow;
    "out of the flooded pit" Cinderlock 0.6 0 (weight 1.02) cinderlock::out_of_the_flooded_pit;
    "zinc bath" Cinderlock 0.5 0 (weight 1.02) cinderlock::zinc_bath;
    "black lead" Cinderlock 0.8 1 (cool 0.03) cinderlock::black_lead;
    "engine green" Cinderlock 0.7 1 () cinderlock::engine_green;
    "ox-blood" Cinderlock 0.6 1 () cinderlock::ox_blood;
    "scoured copper" Cinderlock 0.6 2 (cool 0.04) cinderlock::scoured_copper;
    "the foreman's own" Cinderlock 0.5 3 () cinderlock::the_foremans_own;
    "gold let into black" Cinderlock 0.6 4 (weight 1.03) cinderlock::gold_let_into_black;
    // ---- the service
    "service walnut" Union 1.0 0 () union::service_walnut;
    "parkerised" Union 0.8 0 () union::parkerised;
    "impounded" Union 0.5 0 (value 0.7, spread 1.06, cool -0.03) union::impounded;
    "black polymer" Union 0.7 1 (weight 0.93) union::black_polymer;
    "olive drab" Union 0.5 1 () union::olive_drab;
    "desert issue" Union 0.35 2 (value 1.1) union::desert_issue;
    "riot blue" Union 0.4 2 (value 1.15, cool 0.03) union::riot_blue;
    "winter issue" Union 0.3 2 (value 1.15, cool 0.03) union::winter_issue;
    "parade nickel" Union 0.3 3 (value 1.6, cool 0.07, noise 1.05) union::parade_nickel;
    "presentation" Union 0.2 4 (value 2.2, cool 0.1) union::presentation;
    // ---- for funerals
    "mourning black" Eisenbart 1.0 0 () eisenbart::mourning_black;
    "pauper's iron" Eisenbart 0.7 0 (value 0.72, cool -0.03) eisenbart::paupers_iron;
    "coffin oak" Eisenbart 0.6 0 () eisenbart::coffin_oak;
    "raven" Eisenbart 0.5 2 (value 1.2, cool 0.05) eisenbart::raven;
    "bone and jet" Eisenbart 0.4 2 (value 1.25, cool 0.05) eisenbart::bone_and_jet;
    "blood lacquer" Eisenbart 0.3 3 (value 1.6, cool 0.08) eisenbart::blood_lacquer;
    "church silver" Eisenbart 0.3 3 (value 1.7, cool 0.08, weight 1.04) eisenbart::church_silver;
    "high mass" Eisenbart 0.18 4 (value 2.4, cool 0.12) eisenbart::high_mass;
    // ---- gilt: Verrier, Hob, Wrackham. (The splendid ones weigh a good deal: `least` keeps them off poor guns, and nothing
    // else would keep the poor ones from turning up as often on the best.)
    "court black" Verrier 0.8 2 (cool 0.06) verrier::court_black;
    "for the gamekeeper" Verrier 0.8 0 (value 0.8, cool -0.05) verrier::for_the_gamekeeper;
    "plum and straw" Verrier 0.6 1 (value 1.05) verrier::plum_and_straw;
    "an hour after sunset" Verrier 0.8 2 (value 1.15, cool 0.06) verrier::an_hour_after_sunset;
    "old silver" Verrier 1.3 3 (value 1.4, cool 0.10) verrier::old_silver;
    "gilt all over" Verrier 1.4 4 (value 1.8, cool 0.14) verrier::gilt_all_over;
    "Sunday grey" Hob 0.8 1 (cool 0.05) hob::sunday_grey;
    "soot" Hob 0.8 0 (value 0.95) hob::soot;
    "left in the hedge" Hob 0.5 0 (value 0.75, cool -0.08) hob::left_in_the_hedge;
    "carter's green" Hob 0.8 2 (value 1.1, cool 0.05) hob::carters_green;
    "a wedding present" Hob 1.4 3 (value 1.4, cool 0.12) hob::a_wedding_present;
    "harbour brass" Wrackham 1.1 0 () wrackham::harbour_brass;
    "tar and twine" Wrackham 0.8 0 (value 0.9) wrackham::tar_and_twine;
    "gannet white" Wrackham 0.45 1 (cool 0.04) wrackham::gannet_white;
    "the captain's own" Wrackham 0.9 2 (value 1.4, cool 0.10) wrackham::the_captains_own;
    "from deep water" Wrackham 1.3 3 (value 1.3, cool 0.08, odd 0.01) wrackham::from_deep_water;
    "black iron" Gutter 1.0 0 () gutter::black_iron;
    "hot rust" Gutter 0.5 1 () gutter::hot_rust;
    "through the fire" Gutter 0.4 2 () gutter::through_the_fire;
    "bedstead bronze" Gutter 0.7 0 () gutter::bedstead_bronze;
    "tin and string" Gutter 0.8 0 (weight 0.94, value 0.85) gutter::tin_and_string;
    "council green" Gutter 0.6 0 () gutter::council_green;
    "road works" Gutter 0.45 1 (noise 1.05) gutter::road_works;
    "bath enamel" Gutter 0.35 2 (value 1.15) gutter::bath_enamel;
    "chrome and teeth" Gutter 0.3 3 (value 1.5, cool 0.06) gutter::chrome_and_teeth;
    "black japan" Gutter 0.35 3 (value 1.7, cool 0.08) gutter::black_japan;
    "king of the heap" Gutter 0.3 4 (value 2.4, cool 0.14) gutter::king_of_the_heap;
    // ---- Tarnish: how far it has got
    "tarnish" Tarnish 1.0 0 () tarnish::tarnish;
    "straight from the ground" Tarnish 0.8 0 (value 0.8, cool -0.05) tarnish::straight_from_the_ground;
    "gone green" Tarnish 0.6 0 (value 0.9) tarnish::gone_green;
    "wiped on a sleeve" Tarnish 0.7 1 (value 1.1, cool 0.02) tarnish::wiped_on_a_sleeve;
    "black to the bone" Tarnish 0.5 1 (cool 0.03) tarnish::black_to_the_bone;
    "inside out" Tarnish 0.5 1 (cool 0.03) tarnish::inside_out;
    "peacock" Tarnish 0.45 2 (value 1.25, cool 0.08) tarnish::peacock;
    "off a church roof" Tarnish 0.4 2 (value 1.2, cool 0.06) tarnish::off_a_church_roof;
    "rubbed up and gilded" Tarnish 0.5 3 (value 1.6, cool 0.10) tarnish::rubbed_up_and_gilded;
    "enamelled" Tarnish 0.4 4 (value 2.4, cool 0.16) tarnish::enamelled;
    "drab" Quietline 1.0 0 () quietline::drab;
    "faded drab" Quietline 0.7 0 (value 0.85, cool -0.04) quietline::faded_drab;
    "office grey" Quietline 0.7 0 () quietline::office_grey;
    "duck-egg" Quietline 0.5 1 (value 1.1, cool 0.05) quietline::duck_egg;
    "handbag" Quietline 0.5 1 (value 1.15, cool 0.06) quietline::handbag;
    "evening black" Quietline 0.4 2 (value 1.3, cool 0.10) quietline::evening_black;
    "rose gold" Quietline 0.3 3 (value 1.6, cool 0.14) quietline::rose_gold;
    "mother-of-pearl" Quietline 0.25 4 (value 2.2, cool 0.2) quietline::mother_of_pearl;
    "coil and drab" Raijin 1.0 0 () raijin::coil_and_drab;
    "site yellow" Raijin 0.6 0 (value 0.85, cool -0.03) raijin::site_yellow;
    "vending machine white" Raijin 0.5 1 (value 1.1, cool 0.04) raijin::vending_machine_white;
    "pink sign" Raijin 0.5 1 (value 1.15, cool 0.08) raijin::pink_sign;
    "green sign" Raijin 0.45 1 (value 1.15, cool 0.08) raijin::green_sign;
    "night arcade" Raijin 0.35 2 (value 1.3, cool 0.12) raijin::night_arcade;
    "thunder gate" Raijin 0.3 3 (value 1.7, cool 0.16) raijin::thunder_gate;
    "white thunder" Raijin 0.2 4 (value 2.4, cool 0.24) raijin::white_thunder;
    // ---- what fell with the star
    "red shell" Visitor 1.0 0 () visitor::red_shell;
    "shed skin" Visitor 0.8 0 () visitor::shed_skin;
    "wine shell" Visitor 0.8 0 () visitor::wine_shell;
    "sunned shell" Visitor 0.5 0 (value 0.7, cool -0.12) visitor::sunned_shell;
    "burnt shell" Visitor 0.5 0 (value 0.75, cool -0.06) visitor::burnt_shell;
    "orange rind" Visitor 0.55 0 (cool 0.03) visitor::orange_rind;
    "black and cyan" Visitor 0.55 1 (cool 0.07, value 1.15) visitor::black_and_cyan;
    "beetle" Visitor 0.5 1 (cool 0.06, value 1.15) visitor::beetle;
    "pearl" Visitor 0.5 2 (cool 0.12, value 1.5) visitor::pearl;
    "strange gold" Visitor 0.35 3 (cool 0.16, value 2.0) visitor::strange_gold;
    "a piece of the night" Visitor 0.3 4 (cool 0.24, value 2.6) visitor::a_piece_of_the_night;
    // ---- what the Husbandry paints things with, or does not
    "green bronze" Husbandry 1.0 0 () husbandry::green_bronze;
    "rusted yard" Husbandry 0.6 0 (value 0.7, cool -0.10) husbandry::rusted_yard;
    "chipped enamel" Husbandry 0.7 0 () husbandry::chipped_enamel;
    "yard yellow" Husbandry 0.6 0 () husbandry::yard_yellow;
    "raw hide" Husbandry 0.6 1 (weight 0.94) husbandry::raw_hide;
    "living" Husbandry 0.45 2 (cool 0.05, odd 0.03) husbandry::living;
    "dairy copper" Husbandry 0.45 2 (cool 0.05, value 1.3) husbandry::dairy_copper;
    "best in show" Husbandry 0.35 4 (cool 0.16, value 2.2) husbandry::best_in_show;
    // ---- the stones the ones before had
    "black stone" Elder 1.0 0 () elder::black_stone;
    "basalt" Elder 0.8 0 (value 0.8, cool -0.06) elder::basalt;
    "red granite" Elder 0.6 0 () elder::red_granite;
    "serpentine" Elder 0.6 1 (cool 0.03) elder::serpentine;
    "alabaster" Elder 0.5 2 (cool 0.08, value 1.3) elder::alabaster;
    "veined" Elder 0.5 2 (cool 0.10, value 1.3) elder::veined;
    "star iron" Elder 0.4 3 (cool 0.14, value 1.7, weight 1.05) elder::star_iron;
    "lapis and gold" Elder 0.35 3 (cool 0.18, value 2.0) elder::lapis_and_gold;
    "all of gold" Elder 0.25 4 (cool 0.26, value 3.0, weight 1.12) elder::all_of_gold;
    // ---- nobody in particular (the first of these takes the place of the line that stood in for it)
    "as found" Nobody 1.0 0 () nobody::as_found;
    "painted fence" Nobody 0.8 0 () nobody::painted_fence;
    "driftwood" Nobody 0.6 0 () nobody::driftwood;
    "wrapped in tape" Nobody 0.6 0 () nobody::wrapped_in_tape;
    "bloodied" Nobody 0.35 0 (value 0.8, cool -0.05) nobody::bloodied;
    "kitchen drawer" Nobody 0.4 1 () nobody::kitchen_drawer;
    "scorched" Nobody 0.3 1 (weight 0.95) nobody::scorched;
    "whittled" Nobody 0.25 2 (value 1.6, cool 0.12) nobody::whittled;
    "painted by hand" Nobody 0.15 3 (value 2.2, cool 0.22) nobody::painted_by_hand;
    // ---- Shirakawa: from the lacquer of a farmhouse to the lacquer of a shrine
    "rubbed lacquer" Shirakawa 1.0 0 (value 0.8) shirakawa::rubbed_lacquer;
    "red lacquer" Shirakawa 1.0 1 () shirakawa::red_lacquer;
    "black lacquer" Shirakawa 0.9 1 () shirakawa::black_lacquer;
    "hearth smoke" Shirakawa 0.8 0 (weight 0.95) shirakawa::hearth_smoke;
    "indigo and silver" Shirakawa 0.5 2 (value 1.2, cool 0.04) shirakawa::indigo_and_silver;
    "pine and gold" Shirakawa 0.5 2 (value 1.2, cool 0.04) shirakawa::pine_and_gold;
    "first snow" Shirakawa 0.35 3 (value 1.4, cool 0.08) shirakawa::first_snow;
    "gold in lacquer" Shirakawa 0.4 4 (value 1.8, cool 0.14) shirakawa::gold_in_lacquer;
    // ---- the House of Sethar: whatever the sun falls on
    "desert bronze" Sethar 1.0 0 (value 0.8) sethar::desert_bronze;
    "sun gold" Sethar 1.0 1 () sethar::sun_gold;
    "reed and clay" Sethar 0.7 0 (value 0.7, weight 0.92) sethar::reed_and_clay;
    "blue glaze" Sethar 0.6 2 (value 1.2, cool 0.05) sethar::blue_glaze;
    "ebony and gold" Sethar 0.6 2 (value 1.25, cool 0.05) sethar::ebony_and_gold;
    "blue stone" Sethar 0.4 3 (value 1.5, cool 0.09) sethar::blue_stone;
    "temple alabaster" Sethar 0.4 4 (value 1.8, cool 0.14) sethar::temple_alabaster;
    "eclipse" Sethar 0.18 4 (value 1.7, cool 0.16) sethar::eclipse;
    // ---- more of everybody's, each maker's own together; whoever adds after these adds below the last line
    // ---- Cinderlock, more
    "engine blue" Cinderlock 0.6 2 (value 1.1, cool 0.04) cinderlock::engine_blue;
    "first class" Cinderlock 0.4 3 (value 1.4, cool 0.07) cinderlock::first_class;
    "look out below" Cinderlock 0.6 0 (value 0.95) cinderlock::look_out_below;
    "boiler plate" Cinderlock 0.8 0 (weight 1.03) cinderlock::boiler_plate;
    "not yet cold" Cinderlock 0.4 2 (cool 0.05) cinderlock::not_yet_cold;
    "mother lode" Cinderlock 0.35 4 (value 1.8, cool 0.14) cinderlock::mother_lode;
    "limewashed" Cinderlock 0.7 0 (value 0.8) cinderlock::whitewashed;
    "only the first coat" Cinderlock 0.7 0 (value 0.85) cinderlock::only_the_first_coat;
    "canteen mug" Cinderlock 0.6 1 (value 1.05) cinderlock::canteen_mug;
    "chalked up" Cinderlock 0.6 1 () cinderlock::chalked_up;
    "signal at danger" Cinderlock 0.55 2 (value 1.15, cool 0.04) cinderlock::signal_at_danger;
    "burning blue" Cinderlock 0.5 3 (value 1.5, cool 0.09) cinderlock::burning_blue;
    "salamander" Cinderlock 0.5 3 (value 1.45, cool 0.1) cinderlock::salamander;
    "gala day" Cinderlock 0.5 4 (value 2.0, cool 0.12) cinderlock::gala_day;
    "malachite and brass" Cinderlock 0.45 4 (value 2.1, cool 0.12) cinderlock::malachite;
    // ---- Hob, more
    "cart blue" Hob 0.8 1 (value 1.05, cool 0.03) hob::cart_blue;
    "barn red" Hob 0.8 0 () hob::barn_red;
    "the second-best china" Hob 0.7 3 (value 1.5, cool 0.08) hob::the_second_best_china;
    "picnic cloth" Hob 0.5 1 (value 1.05, cool -0.02) hob::picnic_cloth;
    "dower chest" Hob 0.7 2 (value 1.2, cool 0.05) hob::dower_chest;
    "harvest home" Hob 0.7 1 (value 1.1, cool 0.03) hob::harvest_home;
    "bramble" Hob 0.6 1 (value 1.05, cool 0.04) hob::bramble;
    "first frost" Hob 0.6 2 (value 1.15, cool 0.06) hob::first_frost;
    "milk churn" Hob 0.7 0 (weight 1.02) hob::milk_churn;
    "grandfather's" Hob 0.8 2 (value 1.3, cool 0.07) hob::grandfathers;
    "hips and haws" Hob 0.5 1 (value 1.05) hob::hips_and_haws;
    "whitewashed" Hob 0.6 0 (value 0.9) hob::whitewashed;
    "whatever was in the shed" Hob 0.7 0 (value 0.75, cool -0.04) hob::whatever_was_in_the_shed;
    "heifer" Hob 0.45 1 (value 1.1, cool 0.02) hob::heifer;
    "duck egg" Hob 0.6 1 () hob::duck_egg;
    "the good waistcoat" Hob 0.5 2 (value 1.15, cool 0.04) hob::the_good_waistcoat;
    "first prize" Hob 0.7 4 (value 1.9, cool 0.14, weight 1.03) hob::first_prize;
    "what the eldest made" Hob 0.8 4 (value 2.3, cool 0.16) hob::what_the_eldest_made;
    // ---- (so much for Hob)
    // ---- Verrier, more
    "hired for the evening" Verrier 0.7 0 (value 0.85, cool -0.03) verrier::hired_for_the_evening;
    "the understudy" Verrier 0.7 0 (value 0.9, weight 0.97) verrier::the_understudy;
    "the widow's second best" Verrier 0.6 1 (value 1.05, noise 0.98) verrier::the_widows_second_best;
    "powder and dove" Verrier 0.55 1 (value 1.1, cool 0.02) verrier::powder_and_dove;
    "duck-egg and walnut" Verrier 0.6 1 (value 1.05) verrier::duck_egg;
    "a tortoise, formerly" Verrier 0.6 2 (value 1.25, cool 0.04) verrier::tortoiseshell;
    "a scene in blue" Verrier 0.5 2 (value 1.3, cool 0.05) verrier::a_scene_in_blue;
    "the last of the champagne" Verrier 0.55 2 (value 1.2, cool 0.05) verrier::the_last_of_the_champagne;
    "black roses on black" Verrier 0.55 2 (value 1.2, cool 0.06) verrier::black_on_black;
    "the green hour" Verrier 0.5 2 (value 1.15, cool 0.04) verrier::the_green_hour;
    "sugared violets" Verrier 0.5 2 (value 1.2, cool 0.03) verrier::sugared_violets;
    "first night" Verrier 0.6 2 (value 1.2, cool 0.05) verrier::first_night;
    "midnight, with stars" Verrier 0.9 3 (value 1.5, cool 0.10) verrier::midnight_with_stars;
    "ivory and rose" Verrier 0.8 3 (value 1.5, cool 0.08) verrier::ivory_and_rose;
    "harlequin's coat" Verrier 0.8 3 (value 1.45, cool 0.08) verrier::harlequin;
    "all eyes" Verrier 0.8 3 (value 1.6, cool 0.10) verrier::all_eyes;
    "the malachite room" Verrier 1.1 4 (value 2.0, cool 0.14, weight 1.04) verrier::malachite;
    // ---- (so much for Verrier)
    // ---- Union, more
    "woodland issue" Union 0.6 0 (value 0.95) union::woodland_issue;
    "city issue" Union 0.5 1 () union::city_issue;
    "the other desert" Union 0.35 1 (value 1.05) union::the_other_desert;
    "traffic cone" Union 0.3 0 (value 0.85) union::traffic_cone;
    "fire brigade" Union 0.35 2 (value 1.2, cool 0.05) union::fire_brigade;
    "motorway" Union 0.4 1 (value 1.1, cool 0.03) union::motorway;
    "for hire" Union 0.3 1 (value 1.05, cool 0.03) union::for_hire;
    "provost" Union 0.35 2 (value 1.2, cool 0.05) union::provost;
    "harbour watch" Union 0.4 1 (value 1.1) union::harbour_watch;
    "auction lot" Union 0.45 0 (value 0.8, spread 1.03) union::auction_lot;
    "hard labour" Union 0.4 0 (value 0.8) union::hard_labour;
    "decommissioned" Union 0.35 0 (value 0.75, spread 1.03) union::decommissioned;
    "drill purpose" Union 0.4 0 (value 0.85) union::drill_purpose;
    "jam sandwich" Union 0.4 2 (value 1.2, cool 0.04) union::jam_sandwich;
    "battenburg" Union 0.3 2 (value 1.2, cool 0.05) union::battenburg;
    "first coat" Union 0.45 0 (value 0.8) union::first_coat;
    "canteen enamel" Union 0.3 3 (value 1.4, cool 0.06) union::canteen_enamel;
    "mess silver" Union 0.25 4 (value 2.1, cool 0.13) union::mess_silver;
    "guard of honour" Union 0.25 4 (value 2.2, cool 0.14) union::guard_of_honour;
    // ---- (so much for Union)
    // ---- Quietline, more
    "mint and cream" Quietline 0.6 1 (value 1.1, cool 0.05) quietline::mint_and_cream;
    "coral lipstick" Quietline 0.5 1 (value 1.15, cool 0.06) quietline::coral_lipstick;
    "lilac dusk" Quietline 0.45 2 (value 1.2, cool 0.08) quietline::lilac_dusk;
    "powder blue" Quietline 0.6 0 (value 1.05, cool 0.03) quietline::powder_blue;
    "checkmate" Quietline 0.4 2 (value 1.25, cool 0.09) quietline::checkmate;
    "pinstripe" Quietline 0.45 1 (value 1.2, cool 0.06) quietline::pinstripe;
    "polka dots" Quietline 0.45 1 (value 1.1, cool 0.06) quietline::polka_dots;
    "quilted" Quietline 0.35 3 (value 1.6, cool 0.13) quietline::quilted;
    "possibly genuine" Quietline 0.3 3 (value 1.7, cool 0.13) quietline::monogram;
    "airport grey" Quietline 0.7 0 () quietline::airport_grey;
    "swimming pool" Quietline 0.35 2 (value 1.2, cool 0.08) quietline::swimming_pool;
    "matcha" Quietline 0.6 0 (value 1.05, cool 0.02) quietline::matcha;
    "blush and burgundy" Quietline 0.4 2 (value 1.3, cool 0.10) quietline::blush_and_burgundy;
    "his mother's cardigan" Quietline 0.5 0 (value 0.85, cool -0.02) quietline::mustard_cardigan;
    "hire car" Quietline 0.6 0 (value 0.9) quietline::hire_car;
    "last cab home" Quietline 0.45 1 (cool 0.04) quietline::last_cab_home;
    "telephone red" Quietline 0.45 1 (value 1.1, cool 0.05) quietline::telephone_red;
    "after-dinner mint" Quietline 0.4 2 (value 1.25, cool 0.08) quietline::after_dinner_mint;
    "tortoiseshell" Quietline 0.35 3 (value 1.6, cool 0.12) quietline::tortoiseshell;
    "the good china" Quietline 0.3 4 (value 2.2, cool 0.18) quietline::the_good_china;
    "a box at the opera" Quietline 0.25 4 (value 2.3, cool 0.19) quietline::a_box_at_the_opera;
    // ---- (so much for Quietline)
    // ---- Raijin, more
    "second-hand drab" Raijin 1.0 0 (value 0.95) raijin::second_hand_drab;
    "midnight alley" Raijin 0.4 2 (value 1.3, cool 0.13) raijin::midnight_alley;
    "corner shop" Raijin 0.6 0 (value 0.95) raijin::corner_shop;
    "substation" Raijin 0.8 0 (value 0.95) raijin::substation;
    "first express" Raijin 0.45 2 (value 1.35, cool 0.09) raijin::first_express;
    "koi" Raijin 0.35 3 (value 1.7, cool 0.15) raijin::koi;
    "storm front" Raijin 0.5 1 (value 1.15, cool 0.07) raijin::storm_front;
    "capsule hotel" Raijin 0.65 0 (value 0.85, cool -0.02) raijin::capsule_hotel;
    "maintenance green" Raijin 0.7 0 (value 0.85) raijin::maintenance_green;
    "all-night karaoke" Raijin 0.4 1 (value 1.1, cool 0.06, noise 1.04) raijin::all_night_karaoke;
    "printed circuit" Raijin 0.4 2 (value 1.3, cool 0.10) raijin::printed_circuit;
    "out of order" Raijin 0.55 0 (value 0.7, cool -0.04) raijin::out_of_order;
    "earth wire" Raijin 0.55 1 (value 1.05, cool 0.04) raijin::earth_wire;
    "blackout" Raijin 0.35 3 (value 1.5, cool 0.12) raijin::blackout;
    "gold contacts" Raijin 0.3 4 (value 2.2, cool 0.2) raijin::gold_contacts;
    // ---- (so much for Raijin)
    // ---- Eisenbart, more
    "the west window" Eisenbart 0.6 3 (value 1.7, cool 0.12) eisenbart::the_west_window;
    "all the candles" Eisenbart 0.6 1 (cool 0.03) eisenbart::all_the_candles;
    "the family vault" Eisenbart 0.6 3 (value 1.7, cool 0.10, weight 1.04) eisenbart::the_family_vault;
    "lined in crimson" Eisenbart 0.6 2 (value 1.3, cool 0.08) eisenbart::lined_in_crimson;
    "ash Wednesday" Eisenbart 0.7 0 (value 0.9) eisenbart::ash_wednesday;
    "the bishop's own" Eisenbart 0.5 3 (value 1.7, cool 0.10) eisenbart::the_bishops_own;
    "the verger's brass" Eisenbart 0.6 1 (value 1.15, cool 0.03) eisenbart::the_vergers_brass;
    "rain on slate" Eisenbart 0.7 1 (cool 0.03) eisenbart::rain_on_slate;
    "briar and rose" Eisenbart 0.55 2 (value 1.3, cool 0.08) eisenbart::briar_and_rose;
    "the bone chapel" Eisenbart 0.5 2 (value 1.25, cool 0.08) eisenbart::the_bone_chapel;
    "midwinter mass" Eisenbart 0.45 4 (value 2.0, cool 0.12) eisenbart::midwinter_mass;
    "the last carriage" Eisenbart 0.5 4 (value 2.2, cool 0.14) eisenbart::the_last_carriage;
    "dug up again" Eisenbart 0.6 0 (value 0.7, cool -0.04) eisenbart::dug_up_again;
    "plain deal" Eisenbart 0.6 0 (value 0.75, weight 0.97) eisenbart::plain_deal;
    "lead off the roof" Eisenbart 0.6 0 (value 0.8, weight 1.05) eisenbart::lead_off_the_roof;
    "half mourning" Eisenbart 0.6 2 (value 1.25, cool 0.06) eisenbart::half_mourning;
    // ---- (so much for Eisenbart)
    // ---- Shirakawa, more
    "indigo waves" Shirakawa 0.7 1 (value 1.1, cool 0.03) shirakawa::indigo_waves;
    "hemp leaf" Shirakawa 0.5 2 (value 1.25, cool 0.05) shirakawa::hemp_leaf;
    "mended with gold" Shirakawa 0.4 3 (value 1.7, cool 0.10) shirakawa::mended_with_gold;
    "fallen maples" Shirakawa 0.6 1 (value 1.1, cool 0.03) shirakawa::fallen_maples;
    "plum by night" Shirakawa 0.5 2 (value 1.2, cool 0.05) shirakawa::plum_by_night;
    "crane" Shirakawa 0.4 3 (value 1.5, cool 0.09, weight 0.98) shirakawa::crane;
    "wisteria" Shirakawa 0.5 2 (value 1.2, cool 0.04) shirakawa::wisteria;
    "tea green" Shirakawa 0.7 0 (value 0.9) shirakawa::tea_green;
    "river stone" Shirakawa 0.7 0 (value 0.85, weight 1.02) shirakawa::river_stone;
    "the fox's wedding" Shirakawa 0.4 3 (value 1.5, cool 0.09) shirakawa::the_foxs_wedding;
    "moonless" Shirakawa 0.5 2 (value 1.2, cool 0.07) shirakawa::moonless;
    "festival drum" Shirakawa 0.6 1 (weight 1.02) shirakawa::festival_drum;
    "paper lantern" Shirakawa 0.6 0 (value 0.85, weight 0.95) shirakawa::paper_lantern;
    "the temple carp" Shirakawa 0.35 3 (value 1.6, cool 0.10) shirakawa::the_temple_carp;
    "persimmon stain" Shirakawa 0.8 0 (value 0.8) shirakawa::persimmon_stain;
    "the gold screen" Shirakawa 0.3 4 (value 2.2, cool 0.17, weight 1.03) shirakawa::the_gold_screen;
    "shell in black" Shirakawa 0.35 4 (value 2.0, cool 0.15) shirakawa::shell_in_black;
    // ---- (so much for Shirakawa)
    // ---- Wrackham, more
    "waterline" Wrackham 0.8 0 () wrackham::waterline;
    "fisherman's jersey" Wrackham 0.7 0 (cool 0.02) wrackham::fishermans_jersey;
    "lighthouse" Wrackham 0.5 1 (value 1.05, cool 0.03) wrackham::lighthouse;
    "signal flags" Wrackham 0.4 2 (value 1.2, cool 0.06) wrackham::signal_flags;
    "scrimshaw" Wrackham 0.45 2 (value 1.35, cool 0.08) wrackham::scrimshaw;
    "storm petrel" Wrackham 0.6 1 (cool 0.05) wrackham::storm_petrel;
    "grown over" Wrackham 0.4 3 (value 1.35, cool 0.09, odd 0.01) wrackham::grown_over;
    "kelp" Wrackham 0.6 0 (value 0.9) wrackham::kelp;
    "herring" Wrackham 0.5 1 (value 1.1, cool 0.03) wrackham::herring;
    "ghost ship" Wrackham 0.5 4 (value 1.8, cool 0.16, weight 0.95, odd 0.02) wrackham::ghost_ship;
    "rum ration" Wrackham 0.8 0 () wrackham::rum_ration;
    "gone aground" Wrackham 0.7 0 (value 0.75, cool -0.04, weight 1.03) wrackham::gone_aground;
    "oilskin" Wrackham 0.6 0 (value 0.95) wrackham::oilskin;
    "copper-bottomed" Wrackham 0.5 2 (value 1.25, cool 0.05, weight 1.02) wrackham::copper_bottomed;
    "half boiled" Wrackham 0.4 3 (value 1.4, cool 0.08) wrackham::half_boiled;
    "sea post" Wrackham 0.4 3 (value 1.4, cool 0.10, weight 0.96) wrackham::sea_post;
    "pieces of eight" Wrackham 0.45 4 (value 2.2, cool 0.15, weight 1.04) wrackham::pieces_of_eight;
    // ---- (so much for Wrackham)
    // ---- Sethar, more
    "striped headcloth" Sethar 0.6 2 (value 1.35, cool 0.07) sethar::striped_headcloth;
    "painted coffer" Sethar 0.7 1 (value 1.15, cool 0.02) sethar::painted_coffer;
    "lotus pool" Sethar 0.5 2 (value 1.35, cool 0.06) sethar::lotus_pool;
    "out of a sandstorm" Sethar 0.7 0 (value 0.75) sethar::sandstorm;
    "scarab" Sethar 0.4 3 (value 1.7, cool 0.11) sethar::scarab;
    "the king's red" Sethar 0.4 3 (value 1.6, cool 0.10) sethar::the_kings_red;
    "papyrus and ink" Sethar 0.6 1 (value 1.1, cool 0.02, weight 0.97) sethar::papyrus_and_ink;
    "night boat" Sethar 0.35 3 (value 1.6, cool 0.12) sethar::night_boat;
    "crocodile, fed" Sethar 0.6 1 (value 1.1, cool 0.05) sethar::crocodile;
    "ibis" Sethar 0.5 2 (value 1.25, cool 0.06) sethar::ibis;
    "broken tomb" Sethar 0.22 4 (value 2.0, cool 0.15) sethar::broken_tomb;
    "hennaed" Sethar 0.6 1 (value 1.1, cool 0.03) sethar::hennaed;
    "rose granite" Sethar 0.45 3 (value 1.45, cool 0.07, weight 1.05) sethar::rose_granite;
    "village whitewash" Sethar 0.8 0 (value 0.8) sethar::village_whitewash;
    "silver, under protest" Sethar 0.4 2 (value 1.4, cool 0.08) sethar::silver_under_protest;
    "a good year" Sethar 0.6 0 (value 0.8, weight 1.02) sethar::a_good_year;
    // ---- (so much for Sethar)
    // ---- Gutter, more
    "out in the garden all winter" Gutter 0.6 0 (value 0.8) gutter::out_all_winter;
    "hospital corridor" Gutter 0.6 0 () gutter::hospital_corridor;
    "pink primer" Gutter 0.5 0 (value 0.95) gutter::pink_primer;
    "whatever was left in the tins" Gutter 0.6 0 () gutter::left_in_the_tins;
    "mostly tape" Gutter 0.55 0 (weight 1.04, value 0.85) gutter::mostly_tape;
    "double yellow lines" Gutter 0.5 1 () gutter::double_yellow_lines;
    "it said stop" Gutter 0.5 1 (value 1.05) gutter::it_said_stop;
    "chopped tomatoes" Gutter 0.5 1 (weight 0.96) gutter::chopped_tomatoes;
    "refrigerator white" Gutter 0.45 1 (cool 0.05) gutter::refrigerator_white;
    "out of the toy box" Gutter 0.45 1 (value 1.1) gutter::out_of_the_toy_box;
    "somebody's front door" Gutter 0.5 1 (weight 1.03, value 1.15) gutter::somebodys_front_door;
    "under the railway bridge" Gutter 0.45 2 (value 1.1) gutter::under_the_railway_bridge;
    "it has teeth" Gutter 0.45 2 (value 1.3) gutter::it_has_teeth;
    "flames down the side" Gutter 0.4 2 (value 1.35) gutter::flames_down_the_side;
    "all-night diner" Gutter 0.35 3 (value 1.6, cool 0.05) gutter::all_night_diner;
    "roll up, roll up" Gutter 0.35 4 (value 2.2) gutter::roll_up_roll_up;
    // ---- (so much for Gutter)
    // ---- Tarnish, more
    "a bad penny" Tarnish 0.5 0 (value 0.85) tarnish::a_bad_penny;
    "under a hedge since spring" Tarnish 0.45 0 (value 0.75, weight 1.01) tarnish::under_a_hedge_since_spring;
    "still in its paper" Tarnish 0.35 0 (value 0.9, cool 0.03) tarnish::still_in_its_paper;
    "runs in the rain" Tarnish 0.4 1 (cool 0.02) tarnish::runs_in_the_rain;
    "off the sea bed" Tarnish 0.45 1 (value 0.9, weight 1.02) tarnish::off_the_sea_bed;
    "put the kettle on" Tarnish 0.4 1 (cool 0.03) tarnish::put_the_kettle_on;
    "part of a set" Tarnish 0.35 1 (value 1.05, cool 0.04) tarnish::part_of_a_set;
    "tinned inside and out" Tarnish 0.4 1 (weight 1.01) tarnish::tinned_inside_and_out;
    "the saloon bar" Tarnish 0.35 2 (value 1.2, cool 0.05) tarnish::the_saloon_bar;
    "in its velvet case" Tarnish 0.35 2 (value 1.35, cool 0.07) tarnish::in_its_velvet_case;
    "a puddle outside a garage" Tarnish 0.35 2 (value 1.2, cool 0.08) tarnish::a_puddle_outside_a_garage;
    "off a billiard table" Tarnish 0.35 2 (value 1.25, cool 0.06) tarnish::off_a_billiard_table;
    "after the last bus" Tarnish 0.35 3 (value 1.4, cool 0.09) tarnish::after_the_last_bus;
    "rose copper and rosewood" Tarnish 0.35 3 (value 1.5, cool 0.08) tarnish::rose_copper_and_rosewood;
    "swept up in October" Tarnish 0.35 3 (value 1.35, cool 0.08) tarnish::swept_up_in_october;
    "the ivy had it first" Tarnish 0.3 3 (value 1.5, cool 0.10) tarnish::the_ivy_had_it_first;
    "too good to sell" Tarnish 0.35 4 (value 2.4, cool 0.18) tarnish::too_good_to_sell;
    // ---- (so much for Tarnish)
    // ---- Visitor, more
    "wasp" Visitor 0.55 0 (cool 0.02) visitor::wasp;
    "do not lick it" Visitor 0.5 1 (value 1.15, cool 0.06) visitor::do_not_lick_it;
    "jellyfish" Visitor 0.45 2 (value 1.3, cool 0.09, weight 0.97) visitor::jellyfish;
    "coral" Visitor 0.5 0 (cool 0.03) visitor::coral;
    "sewn shut" Visitor 0.45 2 (value 1.2, cool 0.06) visitor::sewn_shut;
    "lichen" Visitor 0.45 0 (value 0.8, cool -0.05) visitor::lichen;
    "ultraviolet" Visitor 0.45 2 (value 1.35, cool 0.1) visitor::ultraviolet;
    "lime and plum" Visitor 0.5 0 () visitor::lime_and_plum;
    "a long way down" Visitor 0.45 3 (value 1.7, cool 0.12) visitor::a_long_way_down;
    "zebra, possibly" Visitor 0.45 1 (value 1.1, cool 0.04) visitor::zebra_possibly;
    "honeycomb" Visitor 0.45 1 (value 1.2, cool 0.05) visitor::honeycomb;
    "not for eating" Visitor 0.45 0 (value 0.95, cool 0.02) visitor::not_for_eating;
    "robin's egg" Visitor 0.45 1 (value 1.1, cool 0.05) visitor::robins_egg;
    "it has not gone out" Visitor 0.45 3 (value 1.7, cool 0.13) visitor::it_has_not_gone_out;
    "mother ship" Visitor 0.4 3 (value 1.9, cool 0.14) visitor::mother_ship;
    "boiled sweet" Visitor 0.4 1 (value 1.1, cool 0.04) visitor::boiled_sweet;
    "watermelon" Visitor 0.4 1 (value 1.05, cool 0.03) visitor::watermelon;
    "moth" Visitor 0.45 0 (value 0.85, cool -0.02) visitor::moth;
    "frogspawn" Visitor 0.45 0 (value 0.8, cool -0.03) visitor::frogspawn;
    "pinned under glass" Visitor 0.4 2 (value 1.4, cool 0.09) visitor::pinned_under_glass;
    "sunrise somewhere else" Visitor 0.4 3 (value 1.8, cool 0.14) visitor::sunrise_somewhere_else;
    "no name for it" Visitor 0.5 4 (value 2.2, cool 0.18) visitor::no_name_for_it;
    "for the queen" Visitor 0.5 4 (value 2.4, cool 0.2) visitor::for_the_queen;
    // ---- (so much for Visitor)
    // ---- Husbandry, more
    "dairy white" Husbandry 0.8 0 () husbandry::dairy_white;
    "show cow" Husbandry 0.6 1 (value 1.1) husbandry::show_cow;
    "inspected pink" Husbandry 0.55 0 (value 0.95) husbandry::inspected_pink;
    "stainless" Husbandry 0.8 1 (value 1.1) husbandry::stainless;
    "butcher's awning" Husbandry 0.55 1 (value 1.1) husbandry::butchers_awning;
    "surgery green" Husbandry 0.7 0 () husbandry::surgery_green;
    "tagged and counted" Husbandry 0.7 0 () husbandry::tagged;
    "iodine" Husbandry 0.6 0 (value 0.95) husbandry::iodine;
    "cutting chart" Husbandry 0.5 1 (value 1.1, weight 0.97) husbandry::cutting_chart;
    "feed sack" Husbandry 0.6 0 (value 0.8, cool -0.05, weight 0.96) husbandry::feed_sack;
    "blue ribbon" Husbandry 0.4 3 (value 1.7, cool 0.10) husbandry::blue_ribbon;
    "milk and slate" Husbandry 0.55 1 (value 1.05, weight 1.02) husbandry::milk_and_slate;
    "sterile field" Husbandry 0.6 1 (value 1.05) husbandry::sterile_field;
    "the parlour china" Husbandry 0.35 3 (value 1.8, cool 0.10) husbandry::the_good_china;
    "golden calf" Husbandry 0.25 4 (value 2.4, cool 0.18, weight 1.06) husbandry::golden_calf;
    "brindle" Husbandry 0.55 1 (value 1.1, cool 0.03) husbandry::brindle;
    "not yet hosed" Husbandry 0.6 0 (value 0.7, cool -0.10) husbandry::not_yet_hosed;
    "it has a pulse" Husbandry 0.35 3 (value 1.5, cool 0.12, odd 0.03) husbandry::it_has_a_pulse;
    "wipes clean" Husbandry 0.5 2 (value 1.2, cool 0.04) husbandry::wipes_clean;
    "thumbed horn" Husbandry 0.4 2 (value 1.35, cool 0.06) husbandry::thumbed_horn;
    // ---- (so much for Husbandry)
    // ---- Elder, more
    "left out in the rain" Elder 0.7 0 (value 0.8, weight 1.02) elder::left_out_in_the_rain;
    "a copy, in clay" Elder 0.6 0 (value 0.7, weight 0.94) elder::a_copy_in_clay;
    "eighty years in a stable" Elder 0.6 0 (value 0.8, cool -0.06) elder::whitewashed;
    "layer on layer" Elder 0.7 0 (value 0.9) elder::layer_on_layer;
    "pillar of salt" Elder 0.5 1 (cool 0.03, value 1.1) elder::pillar_of_salt;
    "bloodstone" Elder 0.5 1 (cool 0.05, value 1.15) elder::bloodstone;
    "drowned temple" Elder 0.5 1 (cool 0.05, value 1.15) elder::drowned_temple;
    "jade, all one piece" Elder 0.5 2 (cool 0.08, value 1.35) elder::jade;
    "moonstone" Elder 0.45 2 (cool 0.08, value 1.35) elder::moonstone;
    "the other side" Elder 0.45 2 (cool 0.10, value 1.3) elder::the_other_side;
    "black mirror" Elder 0.45 2 (cool 0.10, value 1.35) elder::black_mirror;
    "turquoise" Elder 0.45 2 (cool 0.07, value 1.3) elder::turquoise;
    "the sky that night" Elder 0.35 3 (cool 0.16, value 1.7) elder::the_sky_that_night;
    "malachite" Elder 0.35 3 (cool 0.12, value 1.6) elder::malachite;
    "porphyry" Elder 0.35 3 (cool 0.14, value 1.7, weight 1.03) elder::porphyry;
    "amber, with something in it" Elder 0.3 3 (cool 0.16, value 1.8, weight 0.95) elder::amber_with_something_in_it;
    "still warm" Elder 0.35 3 (cool 0.13, value 1.5) elder::still_warm;
    "what was left of the sun" Elder 0.25 4 (cool 0.20, value 2.4) elder::what_was_left_of_the_sun;
    // ---- (so much for Elder)
    // ---- Nobody, more
    "road cone" Nobody 0.55 0 (value 0.85) nobody::road_cone;
    "barn door" Nobody 0.7 0 () nobody::barn_door;
    "new broom" Nobody 0.65 0 () nobody::new_broom;
    "the tenth pin" Nobody 0.55 1 (value 1.1, cool 0.03) nobody::tenth_pin;
    "school bus" Nobody 0.5 1 (cool 0.02) nobody::school_bus;
    "deck chair" Nobody 0.6 0 () nobody::deck_chair;
    "chalked on" Nobody 0.55 0 (value 0.9) nobody::chalked_on;
    "picnic blanket" Nobody 0.5 1 (value 1.05, cool 0.02) nobody::picnic_blanket;
    "knitted over" Nobody 0.45 1 (value 1.1, cool -0.04) nobody::knitted_over;
    "drawn on by a child" Nobody 0.4 1 (cool -0.08) nobody::drawn_on_by_a_child;
    "old jeans" Nobody 0.55 0 () nobody::old_jeans;
    "barber's pole" Nobody 0.45 2 (value 1.25, cool 0.05) nobody::barbers_pole;
    "covered in stickers" Nobody 0.45 2 (value 1.15, cool 0.06) nobody::covered_in_stickers;
    "front room wallpaper" Nobody 0.45 2 (value 1.2, cool 0.02) nobody::front_room_paper;
    "kitchen floor" Nobody 0.5 1 (value 1.05) nobody::kitchen_floor;
    "fairy lights" Nobody 0.4 3 (value 1.5, cool 0.10) nobody::fairy_lights;
    "his good cue" Nobody 0.4 3 (value 1.6, cool 0.10) nobody::his_good_cue;
    "off the merry-go-round" Nobody 0.4 4 (value 2.0, cool 0.16) nobody::off_the_merry_go_round;
    "a bit of the piano" Nobody 0.4 4 (value 2.1, cool 0.18) nobody::a_bit_of_the_piano;
    // ---- (so much for Nobody)
    // ---- the great works
    "in their own colours" Works 1.0 0 () works::their_own;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Finishes are asked for by name. Of two with the same, nobody ever sees the second.
    #[test]
    fn no_two_have_the_same_name() {
        let mut seen = std::collections::BTreeMap::new();
        let twice: Vec<String> = FINISHES.iter().filter_map(|f| seen.insert(f.id, f.maker).map(|m| format!("\"{}\", of {m:?} and of {:?}", f.id, f.maker))).collect();
        assert!(twice.is_empty(), "{}", twice.join("\n"));
        // (and all that are asked for are there)
        for s in crate::story::STORIES {
            assert!(no(s.finish).is_some(), "\"{}\" wants \"{}\", and nobody mixes that", s.name, s.finish);
        }
    }
}
