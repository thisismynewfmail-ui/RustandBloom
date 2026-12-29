fn main() { use civ::own::mill::*; for n in 0..2u8 { println!("{n}: {:?}, the lid at {}, the hall at {}", lamps::slag(n), numbers::house(n).lid, numbers::house(n).hall); } }
