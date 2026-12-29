import re,sys
R='/home/user/RustandBloom/rust/crates/bloom_core/'
M='/tmp/claude-0/s/988394540130/scratchpad/mill/crew/tree/rust/crates/bloom_core/'
def rd(p): return open(p,encoding='utf-8').read()
def wr(p,s): open(p,'w',encoding='utf-8').write(s)
def sub(path,old,new,n=1):
    s=rd(R+path)
    assert s.count(old)==n,(path,old[:80],s.count(old))
    wr(R+path,s.replace(old,new))
# the drawings
wr(R+'src/droid/knackers.rs',rd(M+'src/droid/knackers.rs'))
sub('src/droid/mod.rs','pub mod kit;\n','pub mod kit;\npub mod knackers;\n')
sub('src/droid/form.rs','\nfn draw(k: &mut Kit) {','\npub(super) fn draw(k: &mut Kit) {')
sub('src/droid/form.rs','\nfn colour(c: &mut Canvas, q: &Coat, seat: Seat) {','\npub(super) fn colour(c: &mut Canvas, q: &Coat, seat: Seat) {')
# basic_face: the line of mine, at the same place
mine=rd(M+'src/droid/basic_face.rs').split('\n'); 
line=[l for l in mine if 'knackers::' in l]; assert len(line)==1
i=mine.index(line[0]); before=mine[i-1]
s=rd(R+'src/droid/basic_face.rs'); assert s.count(before+'\n')>=1
k=s.index(before+'\n')+len(before)+1
wr(R+'src/droid/basic_face.rs',s[:k]+line[0]+'\n'+s[k:])
# labour
m=rd(M+'src/droid/labor.rs')
sub('src/droid/labor.rs','use super::{gang, nights, relief, Seat};','use super::{gang, knackers, nights, relief, Seat};')
a=m.index('/// Bent over what is before it, for so long'); b=m.index('/// Whose streets those are seen in that the scrap works makes for itself')
c=m.index('pub static MODELS: [Model; 21] = [')
t=rd(R+'src/droid/labor.rs')
assert t.count('pub static MODELS: [Model; 20] = [')==1
# where the mould goes: before whatever stands before the list
prev=m[:a].rstrip('\n').split('\n')[-1]
j=t.index('pub static MODELS: [Model; 20] = [')
mould=m[a:b]; who=m[b:c]
# keep the text between the end of the mould and the list as it is in the tree
anchor=m[:a][-200:]
assert t.count(anchor)==1,'mould anchor'
p=t.index(anchor)+len(anchor)
t=t[:p]+mould+t[p:]
t=t.replace('pub static MODELS: [Model; 20] = [',who+'pub static MODELS: [Model; 21] = [')
e=m.index('    // ---- not for sale: the scrap works puts them together'); f=m.index('knackers::knacker, knackers::knacker_paint, knackers::knacker_face),')+len('knackers::knacker, knackers::knacker_paint, knackers::knacker_face),\n')
entry=m[e:f]; anchor=m[:e][-160:]
assert t.count(anchor)==1,'entry anchor'
p=t.index(anchor)+len(anchor)
t=t[:p]+entry+t[p:]
wr(R+'src/droid/labor.rs',t)
# basic
m=rd(M+'src/droid/basic.rs'); t=rd(R+'src/droid/basic.rs')
u='use super::knackers;\nuse super::labor::NOBODYS;\n'
k=m.index(u); anchor=m[:k][-60:]; assert t.count(anchor)==1; p=t.index(anchor)+len(anchor); t=t[:p]+u+t[p:]
a=m.index('/// A coat stand that has learnt to walk'); b=m.index('head: [10.6, 10.8, 10.2]'); b=m.index('};\n',b)+3
anchor=m[:a][-200:]; assert t.count(anchor)==1; p=t.index(anchor)+len(anchor); t=t[:p]+m[a:b]+t[p:]
assert t.count('pub static MODELS: [Model; 20] = [')==1
t=t.replace('pub static MODELS: [Model; 20] = [','pub static MODELS: [Model; 22] = [')
e=m.index('    // ---- not for sale: the scrap works puts them together'); f=m.index('knackers gleaner gleaner gleaner gleaner gleaner_paint gleaner),')+len('knackers gleaner gleaner gleaner gleaner gleaner_paint gleaner),\n')
anchor=m[:e][-160:]; assert t.count(anchor)==1; p=t.index(anchor)+len(anchor); t=t[:p]+m[e:f]+t[p:]
wr(R+'src/droid/basic.rs',t)
# the catalogue: who can be had at all
sub('src/droid/book.rs','''/// Which one somebody of these people would come by.
pub fn pick(c: Class, culture: u8, r: &mut crate::rng::Rng) -> u8 {
    let w: Vec<f32> = models(c).iter().map(|m| m.common * if m.homes.is_empty() { 0.8 } else if m.homes.contains(&culture) { 1.6 } else { 0.12 }).collect();
    r.weighted(&w) as u8
}
''','''/// Those of a class that anybody can come by, with their numbers: all but what the scrap works puts together for itself (`knackers`), which is never seen in a
/// street, nor in a window.
pub fn sold(c: Class) -> impl Iterator<Item = (u8, &'static Model)> + Clone {
    models(c).iter().enumerate().filter(|(_, m)| !m.homes.contains(&labor::NOBODYS)).map(|(i, m)| (i as u8, m))
}
/// Which one somebody of these people would come by.
pub fn pick(c: Class, culture: u8, r: &mut crate::rng::Rng) -> u8 {
    let w: Vec<f32> = sold(c).map(|(_, m)| m.common * if m.homes.is_empty() { 0.8 } else if m.homes.contains(&culture) { 1.6 } else { 0.12 }).collect();
    sold(c).nth(r.weighted(&w)).map_or(0, |v| v.0)
}
''')
s=rd(R+'src/life/made.rs')
old='''    let v = book::models(c);
    let any = v.iter().any(|m| m.jobs.contains(&role));
    if !any {
        return book::pick(c, culture, r);
    }
    let w: Vec<f32> = v.iter().map(|m| m.common'''
assert s.count(old)==1
s=s.replace(old,'''    let any = book::sold(c).any(|(_, m)| m.jobs.contains(&role));
    if !any {
        return book::pick(c, culture, r);
    }
    let w: Vec<f32> = book::sold(c).map(|(_, m)| m.common''')
i=s.index('let w: Vec<f32> = book::sold(c).map(|(_, m)| m.common'); j=s.index('r.weighted(&w) as u8\n}',i)
s=s[:j]+'book::sold(c).nth(r.weighted(&w)).map_or(0, |v| v.0)\n}'+s[j+len('r.weighted(&w) as u8\n}'):]
assert s.count('book::models(c).iter().any(|m| m.jobs.contains(&o.role))')==1 and s.count('book::models(c).iter().any(|m| m.jobs.contains(&role))')==1
s=s.replace('book::models(c).iter().any(|m| m.jobs.contains(&o.role))','book::sold(c).any(|(_, m)| m.jobs.contains(&o.role))').replace('book::models(c).iter().any(|m| m.jobs.contains(&role))','book::sold(c).any(|(_, m)| m.jobs.contains(&role))')
wr(R+'src/life/made.rs',s)
sub('src/life/clockwork.rs','art(book::models(c)[r.below(book::models(c).len())].name) }','art(book::sold(c).nth(r.below(book::sold(c).count())).map_or("android", |m| m.1.name)) }')
# what each is like to talk to
s=rd(R+'src/life/makes.rs')
assert s.count('pub static TINTS: [Tint; 100] = [')==1
s=s.replace('pub static TINTS: [Tint; 100] = [','pub static TINTS: [Tint; 103] = [')
end='''        &[]),
];

#[cfg(test)]'''
assert s.count(end)==1
s=s.replace(end,'''        &[]),
    // ------------------------------------------------------------- and those whom the scrap works has made for itself
    m(Manner::Loud, "knacker", "are loud, friendly and thorough, and call people by what they weigh", "You have asked everybody who hung before you whether they knew her, whose face it is, and nobody did.",
        &["Look at the one that looks at you. The other one's only there for the look of it.", "It came in with a lot of forty. It was the only one that still smiled. I said: that one.", "Go on, say something! They all say something! I like the ones who say something!"],
        &["No two of these came in on the same day. They've got used to each other. It took a hammer.", "^Big hands. They were a good deal bigger, on whoever had them."]),
    t("remnant", "speak very politely, from the throat, and hold the door for people, and their wrists", "You know what her name was. It is written on the inside of her, and you have told nobody.",
        &["She'd been painted smiling. It saves one a great deal of trouble.", "After you. No, I insist. After you.", "One does ask oneself what she would have said. Then one says something else."],
        &["That lamp's only so that people can see that there's nobody in there."]),
    t("gleaner", "ask what everything was for and what people were called, and go on working while they answer", "You keep one eye in a jar that you have not put in. It winks at you, and you have not told the others.",
        &["There were five of them left over, and one of me. It seemed a pity.", "What was this for? No, before. What was it for before?", "Everything's still good for something. I've never once been wrong about that. It's only that people don't like to hear for what."],
        &["^I can find you the one screw. It may take all night. I'd like it to take all night."]),
];

#[cfg(test)]''')
wr(R+'src/life/makes.rs',s)
for f,v in (('ledger/droid_labor.txt',['knacker']),('ledger/droid_basic.txt',['remnant','gleaner'])):
    s=rd(R+f)
    if not s.endswith('\n'): s+='\n'
    wr(R+f,s+''.join(x+'\n' for x in v))
print('done')
