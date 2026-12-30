# Holds whoever mixes at the moment at which it begins to copy the word about one player, lets only the main thread go on for some pictures, and then lets go.
import gdb, os, re
S='/tmp/claude-0/s/988394540130/scratchpad'
G=S+'/godot_bin/Godot_v4.8-stable_linux.x86_64'
HOW=os.environ.get('HOW','0'); PICTURES=int(os.environ.get('PICTURES','4')); TIMES=int(os.environ.get('TIMES','6'))
def X(c):
    return gdb.execute(c, to_string=True)
def say(*a):
    print(*a, flush=True)
for c in ['set pagination off','set confirm off','set disable-randomization on','set print thread-events off','set startup-with-shell off','handle SIGCONT nostop noprint pass','handle SIGSTOP nostop noprint pass']: X(c)
X('file '+G); X('cd '+S+'/music/crash')
X('set env XDG_DATA_HOME '+S+'/music/crash/data')
X('set args --headless --path . -s %s -- how=%s secs=600 many=7'%('two.gd' if HOW in '34' else 'one.gd',HOW))
X('starti')
base=int([l for l in X('info proc mappings').splitlines() if 'Godot_v4.8' in l][0].split()[0],16)
def bt(n=6):
    return '\n'.join(re.sub(r'0x0*555([0-9a-f]{9})',lambda k: '+'+hex(int('0x555'+k.group(1),16)-base),l)[:110] for l in X('bt %d'%n).splitlines())
# ---- which thread mixes
b=gdb.Breakpoint('*%d'%(base+0x4465de2))
for i in range(150): X('continue')          # (until the players are playing)
mix=gdb.selected_thread().num
b.delete()
say('whoever mixes is thread',mix)
X('set scheduler-locking off')
b=gdb.Breakpoint('*%d'%(base+0x539cb70)); b.thread=mix
fell=0
for t in range(TIMES):
    X('continue')
    f=gdb.selected_frame(); th=gdb.selected_thread()
    if th.num!=mix: say('stopped elsewhere', th.num, bt(3)); break
    src=int(f.read_register('rsi')); q=gdb.selected_inferior().read_memory(src,8).tobytes()
    # (of the six places for a bus only the first has a name in it)
    while q==b'\0'*8:
        X('continue'); f=gdb.selected_frame(); src=int(f.read_register('rsi')); q=gdb.selected_inferior().read_memory(src,8).tobytes()
    if t==0: say('it is held here:\n'+bt(5))
    pictures=PICTURES if PICTURES else 1+t%4
    b.enabled=False
    # ---- only the main thread goes on, for so many pictures (it sleeps once in each)
    X('thread 1'); X('set scheduler-locking on')
    n=gdb.Breakpoint('clock_nanosleep'); n.thread=1
    # (if the main thread has to wait for whoever mixes it gets no farther: after three seconds it is asked where it is)
    pid=gdb.selected_inferior().pid
    os.system('(sleep 3; kill -INT %d) >/dev/null 2>&1 &'%pid) if HOW in '24' else None
    try:
        for i in range(pictures):
            r=X('continue')
            if 'SIGINT' in r: say('after %d pictures the main thread waits:\n'%i+bt(6)); break
        ok=True
    except gdb.error as e: say('the main thread:',e); ok=False
    n.delete()
    now=gdb.selected_inferior().read_memory(src,8).tobytes()
    say('time %d: the name was at %s, and after %d pictures there is %s in its place'%(t,q[::-1].hex(),pictures,now[::-1].hex()))
    # ---- and now it is let go
    X('thread %d'%mix)
    fin=gdb.Breakpoint('*%d'%(base+0x539cba2)); fin.thread=mix
    try: r=X('continue')
    except gdb.error as e: r=str(e)
    if 'SIGSEGV' in r or 'SIGBUS' in r or 'SIGABRT' in r:
        fell+=1
        say('IT FALLS: '+[l for l in r.splitlines() if 'SIG' in l][0]); say('pc +%s'%hex(gdb.selected_frame().pc()-base)); say(bt(5)); break
    fin.delete()
    X('set scheduler-locking off')
    b.enabled=True
say('fell' if fell else 'did not fall')
X('kill')
