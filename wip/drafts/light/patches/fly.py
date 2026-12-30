P=[
("Smoke, Flame, Ember, Oil, Coolant, Water, Shard, Dust, Bolt, Pool, Murk }\npub const STUFFS: usize = Stuff::Murk as usize + 1;",
 "Smoke, Flame, Ember, Oil, Coolant, Water, Shard, Dust, Bolt, Pool, Murk, /** a tongue as high as somebody */ Blaze }\npub const STUFFS: usize = Stuff::Blaze as usize + 1;\n/// A fire of which there is so much ([`Emit::much`]) is no fire in a grate any more: it stands in a door through which one could walk, and its tongues are large and few.\npub const BLAZES: f32 = 4.0;"),
("Stuff::Pool, Stuff::Murk];", "Stuff::Pool, Stuff::Murk, Stuff::Blaze];"),
("            Stuff::Ember => Flight { fast: [0.3, 1.5]",
 "            Stuff::Blaze => Flight { sort: Sort::Flame, fast: [1.3, 3.0], wide: 0.20, fall: -4.4, drag: 1.25, life: [0.42, 0.95], size: [0.20, 0.055], hot: [1.03, 0.30], solid: 0.60, streak: 0.0, stray: 0.55, ..F },\n            Stuff::Ember => Flight { fast: [0.3, 1.5]"),
("    for (m, (what, rate)) in e.what.made_of().iter().enumerate() {\n        let (f, own) = (what.flight(), n.wrapping_mul(31) ^ (m as u64) << 40);",
 "    for (m, (what, rate)) in e.what.made_of().iter().enumerate() {\n        // (a quarter as many tongues, and each of them much larger)\n        let (what, rate) = if *what == Stuff::Flame && much >= BLAZES { (&Stuff::Blaze, rate * 0.12) } else { (what, *rate) };\n        let (f, own) = (what.flight(), n.wrapping_mul(31) ^ (m as u64) << 40);"),
]
