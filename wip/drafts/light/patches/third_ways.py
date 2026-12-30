P=[
("""    let mut groups: Vec<Vec<Tr>> = ways::groups(&net).into_iter()""","""    let mut groups: Vec<Vec<Tr>> = if great::is(n) { ways::stretches(&net) } else { ways::groups(&net) }.into_iter()"""),
("""    for (what, k) in want {
        let r = &rigs[&what];""","""    for (what, k) in want {
        let r = &rigs[&what];
        // (what travels goes from one end of the hall to the other, and the engine takes the whole of it for as near as its nearest corner: so it is made of less from the beginning)
        let less = great::is(n).then(|| bloom_mill::coarse::less(r, 0.025));
        let r = less.as_ref().unwrap_or(r);"""),
]
