# bloom_mill/src/ways.rs
P=[("""            Kind::Rail | Kind::Drop => y.rail(*t),""","""            Kind::Rail => y.rail(*t),
            // (a rail would go through the middle of whoever goes down it: one girder, over them on the way out and behind their back on the way down)
            Kind::Drop => y.mast(*t),""")]
