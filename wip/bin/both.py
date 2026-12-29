# both.py: helpers to settle conflicts; each conflict of a file is settled by a function of (ours, theirs), in order
import re
R='/home/user/RustandBloom/'
P=re.compile(r'<<<<<<< [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',re.S)
both=lambda a,b:a+b
ours=lambda a,b:a
theirs=lambda a,b:b
def settle(f,*how):
    s=open(R+f).read(); n=len(P.findall(s)); how=list(how) if len(how)>1 else [how[0]]*n
    assert len(how)==n,(f,n,len(how))
    it=iter(how); s=P.sub(lambda m: next(it)(m.group(1),m.group(2)),s)
    assert '<<<<<<<' not in s and '>>>>>>>' not in s; open(R+f,'w').write(s); print(f,n,'settled')
