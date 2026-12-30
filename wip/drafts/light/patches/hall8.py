P=[
("    for (h, gain) in fires.iter().take(4) {\n        let k = 1.0 - smooth(h.reach * 0.25, h.reach * 0.6, h.at.distance(w));","    for (h, gain) in fires.iter().take(FIRES) {\n        let k = 1.0 - smooth(h.reach * 0.25, h.reach * 0.6, h.at.distance(w));"),
("    for (h, gain) in fires.iter().take(4) {\n        let d = h.at - w;\n        let r = d.length();\n        let k = (1.0 - r / h.reach).max(0.0);\n        let side","    for (h, gain) in fires.iter().take(FIRES) {\n        let d = h.at - w;\n        let r = d.length();\n        let k = (1.0 - r / h.reach).max(0.0);\n        let side"),
("    for (h, gain) in fires.iter().take(4) {\n        let d = h.at - w;\n        let r = d.length();\n        let k = (1.0 - r / h.reach).max(0.0);\n        let s = back","    for (h, gain) in fires.iter().take(FIRES) {\n        let d = h.at - w;\n        let r = d.length();\n        let k = (1.0 - r / h.reach).max(0.0);\n        let s = back"),
("    for (h, gain) in fires.iter().take(4) {\n        let t0","    for (h, gain) in fires.iter().take(FIRES) {\n        let t0"),
("/// A fire that the whole hall answers to.","/// So many of them are felt at a time: four in a house of a town, and eight in a great hall.\npub const FIRES: usize = 8;\n/// A fire that the whole hall answers to."),
]
