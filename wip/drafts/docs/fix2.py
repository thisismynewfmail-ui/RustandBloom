P='/tmp/claude-0/s/988394540130/scratchpad/mill/docs/pages/'
def sub(f, pairs):
    t=open(P+f,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1, (f, t.count(a), a[:70])
        t=t.replace(a,b)
    open(P+f,'w',encoding='utf-8').write(t)
sub('heads.md',[("and it's used in the same way by everybody.","and it is used in the same way by everybody.")])
sub('heads_b.md',[
("It is the same whether it's the player who asks,","It is the same whether the player asks,"),
("Within twelve metres it's worked out for every picture,","Within twelve metres it is worked out for every picture,"),
("There's no line for that on the form.","There is no line for that on the form."),
])
