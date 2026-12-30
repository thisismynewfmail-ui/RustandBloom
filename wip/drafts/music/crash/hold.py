# Holds whoever mixes in the middle of copying the words about one player, lets the others go on for some pictures, and then lets go.
import gdb, os, re
S='/tmp/claude-0/s/988394540130/scratchpad'
G=S+'/godot_bin/Godot_v4.8-stable_linux.x86_64'
HOW=os.environ.get('HOW','0')
X=lambda c: gdb.execute(c, to_string=True)
for c in ['set pagination off','set confirm off','set disable-randomization on','set print thread-events off','set startup-with-shell off']: X(c)
X('file '+G); X('cd '+S+'/music/crash')
X('set env XDG_DATA_HOME '+S+'/music/crash/data')
X('set args --headless --path . -s one.gd -- how=%s secs=600 many=7'%HOW)
X('starti')
m=[l for l in X('info proc mappings').splitlines() if 'Godot_v4.8' in l]
base=int(m[0].split()[0],16)
print('base',hex(base))
at=lambda v: base+v
for v in (0x46d8451,0x4713d38,0x4718bc5,0xfb2e14,0x4714584): X('break *%d'%at(v))
seen={}
for n in range(12):
    try: X('continue')
    except gdb.error as e: print('error',e); break
    f=gdb.selected_frame(); t=gdb.selected_thread()
    pc=f.pc()-base
    if hex(pc) not in seen:
        print('stopped at',hex(pc),'thread',t.num,t.name)
        b=X('bt 7'); print('\n'.join(re.sub(r'0x0*555([0-9a-f]+)',lambda k: hex(int('0x555'+k.group(1),16)-base),l)[:120] for l in b.splitlines()))
    seen[hex(pc)]=seen.get(hex(pc),0)+1
print(seen)
X('kill')
