import subprocess,sys,time,os
def rss(p):
    kids={};r={}
    for d in os.listdir('/proc'):
        if d.isdigit():
            try: q=open(f'/proc/{d}/stat').read(); q=q[q.rindex(')')+2:].split()
            except OSError: continue
            kids.setdefault(int(q[1]),[]).append(int(d)); r[int(d)]=int(q[21])*4096//1048576
    todo,n=[p],0
    while todo: x=todo.pop(); n+=r.get(x,0); todo+=kids.get(x,[])
    return n
p=subprocess.Popen(sys.argv[1:]); m=0
while p.poll() is None: m=max(m,rss(p.pid)); time.sleep(0.1)
print('peak',m,'MB',file=sys.stderr); sys.exit(p.returncode)
