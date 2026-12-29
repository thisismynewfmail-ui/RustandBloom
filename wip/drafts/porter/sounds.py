# puts the new sounds in: sounds.py <folder with mill.rs and mill/>
import sys
d=sys.argv[1]
p=d+'/mill/once.rs'; t=open(p).read()
new='''
        // ------------------------------------------------- those who take things off people: a porter, and a magpie
        // the flat of a glove on the button of it, once; and somebody ought to come
        "desk_bell" => { let mut a = t(2.4); a.thump(0.0, 190.0, 120.0, 0.006, 0.018, 0.35); a.tic(0.010, 0.9, 0.35); let f = 2217.0 * v(0.996, 1.004); a.struck(0.012, f, 1.0, &[(0.5, 0.22, 0.10), (1.0, 0.62, 1.0), (1.006, 0.55, 0.5), (2.41, 0.28, 0.42), (4.15, 0.13, 0.22)], 0.00005, 1.0); a.told(-19.5) }
        // cotton into cotton
        "glove" => { let mut a = t(0.35); let f = [205.0, 188.0, 226.0, 196.0][way]; a.thump(0.0, f, f * 0.64, 0.006, 0.020, 0.9); a.air(0.0, &[(0.0, 1250.0), (0.05, 620.0)], 0.6, &[(0.0, 0.0), (0.003, 0.9), (0.055, 0.0)]); a.struck(0.0, 330.0, 1.0, WOOD, 0.0012, 0.4); a.told(-20.5) }
        // one finger. It has held on for as long as it could
        "prise" => {
            let mut a = t(0.7);
            let l = [0.26, 0.20, 0.31, 0.24][way];
            a.creak(0.0, &[(0.0, 26.0), (l * 0.75, 58.0), (l, 96.0)], 540.0 * v(0.95, 1.05), 0.9, SHELL, 0.35, &[(0.0, 0.0), (0.05, 0.4), (l - 0.01, 0.9), (l + 0.002, 0.0)]);
            a.struck(l + 0.008, v(720.0, 830.0), 0.9, SHELL, 0.00015, 1.0);
            a.blob(l + 0.006, 0.020, 300.0, 620.0, 0.5);
            a.told(-20.0)
        }
        // the inside of a bag is turned out, and the dust of years comes with it
        "lining" => { let mut a = t(0.9); a.air(0.0, &[(0.0, 380.0), (0.16, 1500.0), (0.24, 900.0)], 0.55, &[(0.0, 0.0), (0.10, 0.5), (0.17, 1.0), (0.24, 0.0)]); a.thump(0.175, 150.0, 95.0, 0.010, 0.035, 0.7); a.crumble(0.18, &[(0.0, 120.0), (0.35, 20.0)], 1500.0, 4200.0, 0.0012, &[(0.0, 0.5), (0.36, 0.0)]); a.told(-20.0) }
        // two bones and a reed, thirteen to the second; and every word of it is about somebody
        "chatter" => {
            let mut a = t(1.1);
            for i in 0..[8, 6, 9, 7][way] {
                let q = i as f32 * 0.074 + if way == 2 && i > 3 { 0.085 } else { 0.0 };
                let w = [1.0, 0.7, 0.85][i % 3];
                a.struck(q, v(1080.0, 1260.0), 0.9, WOOD, 0.00012, w);
                a.tear(q, 3300.0, 1500.0, 0.55, 0.0012, 0.016, w * 1.3);
                a.creak(q, &[(0.0, 205.0), (0.030, 165.0)], 1850.0, 0.5, WOOD, 0.45, &[(0.0, 0.0), (0.004, 0.75 * w), (0.030, 0.0)]);
            }
            a.told(-17.5)
        }
        // a beak of brass, once: and it has shut on something
        "peck" => { let mut a = t(0.4); let f = [1880.0, 2060.0, 1740.0, 1960.0][way]; a.struck(0.0, f, 0.55, BRASS, 0.00005, 1.0); a.struck(0.0, 598.0, 0.9, WOOD, 0.00018, 0.7); a.struck(0.052, f * 1.26, 0.30, BRASS, 0.00005, 0.45); a.told(-21.5) }
        // something that shines is turned over in the light. Strictly speaking there is nothing to be heard of that
        "glint" => { let mut a = t(1.5); for (q, k, w) in [(0.0, 1.0, 1.0), (0.060, 1.498, 0.7), (0.118, 2.006, 0.5)] { a.struck(q, 1975.0 * k * v(0.998, 1.002), 1.0, &[(1.0, 0.34, 1.0), (2.01, 0.16, 0.25)], 0.00020, w); } a.air(0.0, &[(0.0, 5200.0), (0.3, 7600.0)], 0.4, &[(0.0, 0.0), (0.08, 0.10), (0.32, 0.0)]); a.told(-23.0) }
        // eight table knives to a wing, and it has only shrugged
        "knives" => { let mut a = t(1.0); for i in 0..16 { let q = 0.30 * (i as f32 / 15.0).powf(0.75); a.struck(q, [2310.0, 2790.0, 1980.0, 3190.0, 2560.0][i % 5] * v(0.985, 1.015), 0.42, STEEL, 0.00005, 0.35 + 0.1 * (i * 7 % 5) as f32); } a.air(0.0, &[(0.0, 5200.0), (0.30, 3300.0)], 0.45, &[(0.0, 0.0), (0.05, 0.35), (0.26, 0.30), (0.34, 0.0)]); a.told(-19.5) }
        // it has flown there, and does not come off again: it is held as one holds a cymbal
        "caught" => { let mut a = t(0.7); a.clack(0.0, 214.0, 0.0004, 1.0); a.struck(0.0, 1010.0 * v(0.95, 1.05), 0.10, STEEL, 0.00007, 0.9); for (f, w) in [(100.0, 0.5), (200.0, 0.35), (400.0, 0.16)] { a.tone(0.0, &[(0.0, f), (0.30, f)], 0.8, (0.0, 0.0), &[(0.0, w), (0.05, w * 0.7), (0.30, 0.0)]); } a.told(-17.0) }
        // both feet at once on a rail that is worn bright; and the rail has something to say about it, as far as it goes
        "perch" => { let mut a = t(1.2); for (q, w) in [(0.0, 1.0), (0.021, 0.8)] { a.struck(q, v(1320.0, 1420.0), 0.5, BRASS, 0.00008, w * 0.6); a.clack(q, 418.0, 0.0004, w * 0.5); } a.struck(0.004, 187.0, 1.1, STEEL, 0.0008, 0.9); a.told(-19.0) }
        // something in the heap has given way, and whatever lay on it comes after
        "hoard" => {
            let mut a = t(2.4);
            let mut q = 0.0;
            for i in 0..24 {
                let u = i as f32 / 23.0;
                let f = [2640.0, 3480.0, 2110.0, 4020.0, 2980.0][i % 5] * v(0.96, 1.04);
                if i % 4 == 3 { a.struck(q, f * 0.42, 0.5, STEEL, 0.00008, 0.6 - 0.36 * u); } else { a.struck(q, f, 0.7, BRASS, 0.00005, 0.55 - 0.33 * u); }
                q += v(0.012, 0.035) * (1.0 + 2.4 * u);
            }
            a.air(0.0, &[(0.0, 2600.0), (0.7, 1600.0)], 0.5, &[(0.0, 0.0), (0.08, 0.35), (0.7, 0.0)]);
            a.told(-18.5)
        }
'''
a=t.index("        // ------------------------------------------------- from a long way off: out in the street")
assert '"chatter"' not in t
t=t[:a].rstrip('\n')+'\n'+new+'\n'+t[a:]
open(p,'w').write(t)
p=d+'/mill/going.rs'; t=open(p).read()
new='''        // three watches, and no two of them agree. It has them where others have a heart
        "watches" => { let mut a = r(3.0); for (n, f, w) in [(15, 2650.0, 0.55), (12, 1900.0, 0.45), (18, 3300.0, 0.30)] { for i in 0..n { let q = 0.01 + 3.0 * i as f32 / n as f32; a.struck(q, f * if i % 2 == 0 { 1.0 } else { 0.94 }, 0.22, BRASS, 0.00006, w); a.tic(q, 0.75, w * 0.35); } } a.folded(3.0).round(-26.5) }
'''
a=t.rindex("        _ => return None,")
t=t[:a]+new+t[a:]
open(p,'w').write(t)
p=d+'/mill.rs'; t=open(p).read()
def add(t,head,line):
    a=t.index(head); b=t.index('\n];',a)
    return t[:b]+'\n    '+line+t[b:]
t=add(t,'pub const ONCE: &[&str] = &[','"desk_bell", "glove", "prise", "lining", "chatter", "peck", "glint", "knives", "caught", "perch", "hoard",')
t=add(t,'pub const ON: &[&str] = &[','"watches",')
open(p,'w').write(t)
