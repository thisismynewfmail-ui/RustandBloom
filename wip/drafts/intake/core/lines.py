R='/tmp/claude-0/s/988394540130/scratchpad/copy/intake/rust/crates/bloom_mill/src/station/'
bad=0
def sub(f,a,b):
    global bad
    s=open(R+f).read()
    if s.count('"'+a+'"')!=1: print('COUNT',s.count('"'+a+'"'),f,a); bad+=1; return
    open(R+f,'w').write(s.replace('"'+a+'"','"'+b+'"'))
P='porter.rs'
sub(P,'Small. Bright. One {thing}.','Small. Bright. {thing}.')
sub(P,'One {thing}. Used.','{thing}. Used.')
sub(P,'Please, not the {thing}. Anything else.','Please, not {thing}. Anything else.')
sub(P,"It's still warm.","Somebody has darned it. More than once.")
sub(P,'There. Hold it tight.',"There. I've kept it dry for you.")
M='magpie.rs'
sub(M,'Not the {thing}!','Not {thing}!')
sub(M,"Give that back. That's not just any {thing}.","Give that back. That isn't just anything. That's {thing}.")
sub(M,'Please. Not the {thing}. Anything else.','Please. Not {thing}. Anything else.')
sub(M,"It's an ordinary {thing}. There are thousands. You can see it's ordinary.","There's nothing about {thing}. There are thousands. You can see that it's ordinary.")
sub(M,"That's my {thing}.","That's {thing}. That's mine.")
sub(M,"It's only a {thing}. People have them. It's perfectly usual.","It's only {thing}. People have such things. It's perfectly usual.")
sub(M,"It's moving. It's moving in my pocket.","My keys are moving. I'm not touching them, and they're moving.")
sub(M,"It's standing up by itself!","They're climbing out by themselves!")
Q='rattle.rs'
sub(Q,"Not so tight. I'm not going anywhere. Where would I go?","You needn't hold on to me. I'm not going anywhere. Where would I go?")
sub(Q,'Mm.','Like rain on a roof.')
sub(Q,'Why did it stop?',"It's stopped. What is it waiting for?")
sub(Q,"That was the best bit of the whole day. No. No, I didn't say that.","I'd nearly dropped off. No. No, I didn't say that.")
sub(Q,"K-keep your t-tongue in, wh-when it's you. K-keep it in.","M-mind your t-teeth, wh-when it's you. K-keep them t-together.")
sub(Q,"Here, take mine. You've had yours already. It won't look twice. Take it!","Here, hold this for me. You've been through already. It won't look twice. Go on!")
L='locks.rs'
sub(L,"If it's cold, that's only the brass.","That click is only the brass. Brass does that.")
sub(L,'Good evening. Nothing will be forced. Only opened.',"Good evening. No door is ever forced here. We have the keys.")
sub(L,"She said that there wasn't one. She said it to its face.","{name} said that there wasn't one. Said it to its face.")
sub(L,'All that, and she used to say that she travelled light.',"All that, and nothing to be seen from outside. One would have said: somebody who travels light.")
B='broker.rs'
for a,b in [
 ('Every one of them warm. She has held on to those till the last.','Every one of them polished by a thumb. {they} held on to those till the last.'),
 ("Look how that's worn. One can see that she was left-handed.","Look how that's worn. One can see that {they} was left-handed."),
 ("She'll have wondered whether she'd still need it.","{they}'ll have wondered whether {they}'d still need it."),
 ('{thing}. It will not keep, and neither will she.','{thing}. It will not keep, and neither will {they}.'),
 ("She's brought her dinner. She thought that she'd be home late.","{they}'d packed a dinner. {they} thought that {they}'d be home late."),
 ("Somebody made that for her. One can always tell. The stitches don't match.","Somebody made that for {them}. One can always tell. The stitches don't match."),
 ("A book. She'd got as far as there.","A book. {they}'d got as far as there."),
 ("Oh, I know this one. I shouldn't have told her how it ends.","Oh, I know this one. I shouldn't have told {them} how it ends."),
 ("It isn't finished. She hadn't finished it.","It isn't finished. {they} hadn't finished it."),
 ("She's carried that about with her. Whose were you, then?","{they}'s carried that about for a long time. Whose were you, then?"),
 ("Two and a quarter. She'd have said more. They always would.","Two and a quarter. {they}'d have said more. They always would."),
 ("Perhaps she'll have a friend who sees it in the window.","Perhaps {they}'ll have a friend who sees it in the window."),
 ("I shall remember it for her. That's something. That's better than paper.","I shall remember it for {them}. That's something. That's better than paper."),
 ('That one goes in the straw. She may be fetched. Some are.','That one goes in the straw. {they} may be fetched. Some are.'),
 ('I do beg her pardon. One ought to look at each.','I do beg {their} pardon. One ought to look at each.'),
 ("She'll want to keep the end for herself.","The end of it I leave to {them}."),
 ('Here she has turned the corner down. And here. And here she has smoothed it out again.','Here {they} has turned the corner down. And here. And here {they} has smoothed it out again.'),
 ("She's got out. She's up there, and she's asked for it. All of it, by name.","{they}'s got out. {they}'s up there, and has asked for it. All of it, by name."),
 ("Give her my regards. She won't know from whom.","Give {them} my regards. {they} won't know from whom."),
]: sub(B,a,b)
print('bad',bad)
