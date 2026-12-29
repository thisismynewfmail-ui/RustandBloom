#!/usr/bin/env python3
"""An ear made of numbers. ear.py table <dir> [names..] | sheet <dir> out.png [names..] | like <dir> [names..] | loops <dir> [names..]
Files are <name>~<take>.wav."""
import sys, os, glob, wave
import numpy as np
from PIL import Image, ImageDraw

def load(p):
    w = wave.open(p); r = w.getframerate(); n = w.getnframes(); c = w.getnchannels()
    d = w.readframes(n)
    v = np.frombuffer(d, dtype='<i4').astype(np.float64) / 2147483648.0 if w.getsampwidth() == 4 else np.frombuffer(d, dtype='<i2').astype(np.float64) / 32768.0
    if c > 1: v = v.reshape(-1, c).mean(1)
    return v, r

def biquad(b, a, x):
    y = np.empty_like(x); x1 = x2 = y1 = y2 = 0.0
    b0, b1, b2 = b[0]/a[0], b[1]/a[0], b[2]/a[0]; a1, a2 = a[1]/a[0], a[2]/a[0]
    for i in range(len(x)):
        x0 = x[i]; y0 = b0*x0 + b1*x1 + b2*x2 - a1*y1 - a2*y2
        y[i] = y0; x2, x1, y2, y1 = x1, x0, y1, y0
    return y
def kgain(f):
    """how much the ear makes of each frequency (as broadcasters count it), as power"""
    f = np.maximum(f, 1.0)
    def H(b, a, f, r=96000.0):
        z = np.exp(-2j*np.pi*f/r); return (b[0]+b[1]*z+b[2]*z*z)/(a[0]+a[1]*z+a[2]*z*z)
    r = 96000.0
    A = 10**(3.99984385397/40); w = 2*np.pi*1681.9744509555319/r; al = np.sin(w)/(2*0.7071752369554193); c = np.cos(w); q = 2*np.sqrt(A)*al
    b = [A*((A+1)+(A-1)*c+q), -2*A*((A-1)+(A+1)*c), A*((A+1)+(A-1)*c-q)]; a = [(A+1)-(A-1)*c+q, 2*((A-1)-(A+1)*c), (A+1)-(A-1)*c-q]
    h = H(b, a, f)
    w = 2*np.pi*38.13547087613982/r; al = np.sin(w)/(2*0.5003270373238773); c = np.cos(w)
    h2 = H([(1+c)/2, -(1+c), (1+c)/2], [1+al, -2*c, 1-al], f)
    return np.abs(h*h2)**2

def stft(v, r, n, hop):
    v = np.pad(v, (n//2, n//2)); w = np.hanning(n); k = max(1, 1 + (len(v)-n)//hop)
    idx = np.arange(n)[None, :] + hop*np.arange(k)[:, None]
    s = np.fft.rfft(v[idx]*w, axis=1)
    return (np.abs(s)**2) / (w**2).sum(), np.fft.rfftfreq(n, 1/r)

EDGE = np.geomspace(40, 15000, 41)   # 40 bands, a fifth of an octave each
MID = np.sqrt(EDGE[1:]*EDGE[:-1])
def cochlea(v, r, hop_s=0.008):
    """power in 40 bands, every 8 ms; long windows for the low ones and short ones for the high"""
    hop = int(r*hop_s); out = None
    for n, lo, hi in [(4096, 0, 180), (1024, 180, 1100), (256, 1100, 1e9)]:
        n = int(n*r/32000); n += n % 2
        P, f = stft(v, r, n, hop)
        if out is None: out = np.zeros((P.shape[0], 40))
        for b in range(40):
            if not (lo <= MID[b] < hi): continue
            m = (f >= EDGE[b]) & (f < EDGE[b+1])
            if m.any(): out[:P.shape[0], b] = P[:out.shape[0], m].sum(1)*(1.0/1)
            else:
                i = np.argmin(abs(f-MID[b])); out[:P.shape[0], b] = P[:out.shape[0], i]*(EDGE[b+1]-EDGE[b])/(f[1]-f[0])
    return out * hop / 1.0 / hop
K40 = kgain(MID)
def loud(v, r, win=0.2):
    """how loud its loudest 0.2 s are (dB, as broadcasters count), and all of it"""
    n = len(v); F = np.fft.rfft(v, 2*n); f = np.fft.rfftfreq(2*n, 1/r); k = np.fft.irfft(F*np.sqrt(kgain(f)))[:n]
    e = np.concatenate([[0], np.cumsum(k*k)]); w = min(n, int(win*r))
    m = (e[w:]-e[:-w]).max()/int(win*r) if n > w else e[-1]/int(win*r)
    return 10*np.log10(m+1e-12)-0.691, 10*np.log10(e[-1]/n+1e-12)-0.691

def facts(v, r):
    n = len(v); d = {}
    d['secs'] = n/r; d['peak'] = 20*np.log10(abs(v).max()+1e-9)
    d['mom'], d['all'] = loud(v, r)
    env = np.sqrt(np.convolve(v*v, np.ones(int(r*0.004))/int(r*0.004), 'same'))
    d['hit'] = 1000*np.argmax(env > env.max()*0.5)/r; d['top'] = 1000*np.argmax(env)/r
    P, f = stft(v, r, 2048, 512); p = P.sum(0); pk = p*kgain(f); s = p.sum()+1e-18; sk = pk.sum()+1e-18
    lf = np.log2(np.maximum(f, 20)); c = (pk*lf).sum()/sk; d['mid'] = 2**c; d['wide'] = np.sqrt((pk*(lf-c)**2).sum()/sk)
    for nme, a, b in [('sub', 0, 45), ('low', 45, 180), ('body', 180, 700), ('talk', 700, 4000), ('edge', 4000, 1e9)]:
        d[nme] = 100*p[(f >= a) & (f < b)].sum()/s; d['k'+nme] = 100*pk[(f >= a) & (f < b)].sum()/sk
    d['flat'] = np.exp(np.mean(np.log(p[3:900]+1e-15)))/np.mean(p[3:900]+1e-15)
    # loudness along the way, in ten parts, dB under its loudest
    q = np.array_split(v, 10); m = np.array([np.sqrt((x*x).mean()+1e-14) for x in q]); d['way'] = 20*np.log10(m/m.max())
    # beats: how its loudness repeats itself, 0.7 to 30 a second
    e = np.log10(np.maximum(env[::int(r/200)], env.max()*1e-3)); e = e-e.mean(); m2 = len(e)
    if m2 > 30 and e.std() > 0:
        ac = np.correlate(e, e, 'full')[m2-1:]; ac = ac/ac[0]/np.maximum(1-np.arange(m2)/m2, 0.2); lo, hi = int(200/30), min(int(200/0.7), m2-2)
        if hi > lo+3:
            i0 = lo
            while i0 < hi and ac[i0] > 0.2 and ac[i0+1] <= ac[i0]: i0 += 1
            z = ac[i0:hi]; i = i0+int(np.argmax(z)) if len(z) else i0; d['beat'] = 200/i; d['firm'] = float(ac[i])
    d.setdefault('beat', 0); d.setdefault('firm', 0)
    # how rough: what shakes 25 to 140 times a second
    E = abs(np.fft.rfft((env[::int(r/800)]-env[::int(r/800)].mean())*np.hanning(len(env[::int(r/800)])))); fe = np.fft.rfftfreq(len(env[::int(r/800)]), 1/800)
    d['rough'] = np.sqrt((E[(fe > 25) & (fe < 140)]**2).sum())/ (abs(env[::int(r/800)]).sum()/2+1e-9)
    # the low end: how long it stays (from its loudest to 20 dB under it), under 90 Hz
    L = np.fft.irfft(np.fft.rfft(v, 2*n)*(np.fft.rfftfreq(2*n, 1/r) < 90))[:n]; le = np.sqrt(np.convolve(L*L, np.ones(int(r*0.03))/int(r*0.03), 'same')); i = int(le.argmax()); j = np.argmax(le[i:] < le[i]*0.1) if (le[i:] < le[i]*0.1).any() else n-i
    d['boom'] = j/r; d['lowpk'] = 20*np.log10(le.max()+1e-9)
    d['end'] = 20*np.log10(abs(v[-32:]).max()+1e-9)
    j = abs(np.diff(v)); d['jump'] = j.max()
    return d

def names(dirn, want):
    fs = sorted(glob.glob(os.path.join(dirn, '*.wav'))); o = {}
    for p in fs:
        n, t = os.path.basename(p)[:-4].rsplit('~', 1); o.setdefault(n, []).append(p)
    if want: o = {n: q for n, q in o.items() if any(n == w or n.split('.')[-1] == w or (w.endswith('*') and n.startswith(w[:-1])) for w in want)}
    if want and not any(w.endswith('*') for w in want):
        order = {w: i for i, w in enumerate(want)}; o = dict(sorted(o.items(), key=lambda q: order.get(q[0], order.get(q[0].split('.')[-1], 99))))
    return o

def table(dirn, want):
    print('%-24s %5s %5s %6s %6s %4s %4s %6s %4s | %4s %4s %4s %4s %4s | %5s %5s %4s %5s %5s | %s' % ('', 'secs', 'peak', 'loud', 'all', 'hit', 'top', 'mid', 'wide', 'sub', 'low', 'body', 'talk', 'edge', 'beat', 'firm', 'rgh', 'boom', 'end', 'along the way'))
    for n, ps in names(dirn, want).items():
        for p in ps:
            v, r = load(p); d = facts(v, r)
            print('%-24s %5.2f %5.1f %6.1f %6.1f %4.0f %4.0f %6.0f %4.1f | %4.0f %4.0f %4.0f %4.0f %4.0f | %5.1f %5.2f %4.2f %5.2f %5.0f | %s' % (n.replace('arm.', '')+'~'+p[-5], d['secs'], d['peak'], d['mom'], d['all'], d['hit'], d['top'], d['mid'], d['wide'], d['sub'], d['low'], d['kbody'], d['ktalk'], d['kedge'], d['beat'], d['firm'], d['rough'], d['boom'], d['end'], ' '.join('%3.0f' % x for x in d['way'])))

# ---- pictures
def cmap(x):
    pts = np.array([[0, 0, 4], [30, 12, 60], [90, 20, 110], [150, 40, 100], [205, 70, 60], [240, 130, 30], [250, 200, 70], [252, 255, 200]], float)
    x = np.clip(x, 0, 1)*(len(pts)-1); i = np.minimum(x.astype(int), len(pts)-2); u = (x-i)[..., None]
    return (pts[i]*(1-u)+pts[i+1]*u).astype(np.uint8)
FLO, FHI = 32.0, 15500.0
def picture(v, r, H=150, pps=170, title='', least=150):
    W = max(least, int(len(v)/r*pps)); fr = np.geomspace(FHI, FLO, H); t = np.linspace(0, len(v)/r, W)
    img = np.zeros((H, W))
    for n, lo, hi in [(8192, 0, 110), (3072, 110, 420), (1024, 420, 2200), (320, 2200, 1e9)]:
        n = int(n*r/32000); n += n % 2; hop = max(16, int(r/pps/2))
        P, f = stft(v, r, n, hop); rows = np.where((fr >= lo) & (fr < hi))[0]
        if not len(rows): continue
        ti = np.clip((t*r/hop).astype(int), 0, P.shape[0]-1)
        for y in rows:
            w = fr[y]*0.03; m = (f >= fr[y]-w) & (f <= fr[y]+w)
            if m.sum() >= 1: q = P[:, m].mean(1)
            else:
                i = np.searchsorted(f, fr[y]); i = min(max(i, 1), len(f)-1); u = (fr[y]-f[i-1])/(f[i]-f[i-1]); q = P[:, i-1]*(1-u)+P[:, i]*u
            img[y] = np.maximum(q[ti], 0)*fr[y]**0.5 if fr[y] < r*0.49 else 0
    db = 10*np.log10(img+1e-13); top = np.percentile(db, 99.8); im = cmap((db-top+62)/62)
    # lines at 100, 1000 and where talk is
    for f0, c in [(100, (70, 110, 150)), (1000, (70, 110, 150)), (700, (40, 140, 90)), (4000, (40, 140, 90))]:
        y = int(np.log(FHI/f0)/np.log(FHI/FLO)*(H-1)); im[y, ::3] = c
    # loudness under it: 48 dB high
    h2 = 44; low = np.zeros((h2, W, 3), np.uint8); low[:] = (14, 14, 18)
    e = np.sqrt(np.convolve(v*v, np.ones(int(r*0.006))/int(r*0.006), 'same')); q = 20*np.log10(e[np.clip((t*r).astype(int), 0, len(e)-1)]+1e-9)
    pk = np.array([abs(v[int(a*r):int(a*r)+max(1, int(r/pps))]).max() if int(a*r) < len(v) else 0 for a in t])
    for x in range(W):
        a = int(np.clip((q[x]+54)/54, 0, 1)*(h2-1)); low[h2-1-a:, x] = (90, 150, 190) if a else (14, 14, 18)
        b = int(pk[x]*(h2/2-1)); low[h2//2-b:h2//2+b+1, x] = np.minimum(low[h2//2-b:h2//2+b+1, x].astype(int)+45, 255)
    for s in np.arange(0, len(v)/r, 0.5): low[:4 if s % 1 else 9, min(W-1, int(s*pps) if W > least else int(s/(len(v)/r)*W))] = (230, 230, 230)
    o = Image.new('RGB', (W, H+h2+13), (24, 24, 28)); o.paste(Image.fromarray(im), (0, 13)); o.paste(Image.fromarray(low), (0, 13+H)); ImageDraw.Draw(o).text((2, 0), title, fill=(235, 235, 220))
    return o
def sheet(dirn, out, want, wide=1500, takes=1, pps=170, high=150):
    ims = []
    for n, ps in names(dirn, want).items():
        for p in ps[:takes]:
            v, r = load(p); d = facts(v, r); ims.append(picture(v, r, H=high, pps=pps, title='%s~%s %.2fs %.0fdB' % (n.replace('arm.mill.', '').replace('arm.on.mill.', 'on '), p[-5], len(v)/r, d['mom'])))
    rows, x, y, rh, place = [], 0, 0, 0, []
    for im in ims:
        if x and x+im.width > wide: x = 0; y += rh+6; rh = 0
        place.append((x, y)); x += im.width+8; rh = max(rh, im.height)
    o = Image.new('RGB', (max(p[0]+i.width for p, i in zip(place, ims)), y+rh), (24, 24, 28))
    for p, i in zip(place, ims): o.paste(i, p)
    o.save(out); print(out, o.size, len(ims))

# ---- how alike
def print_of(v, r, pad=None):
    C = cochlea(v, r)*K40; C = np.array([np.convolve(C[:, b], [0.25, 0.5, 0.25], 'same') for b in range(40)]).T
    L = 10*np.log10(C+1e-14); L = L-np.percentile(L, 99.9); return np.clip((L+48)/48, 0, 1.1)
def apart(a, b):
    n = max(len(a), len(b)); A = np.zeros((n, 40)); B = np.zeros((n, 40)); A[:len(a)] = a; B[:len(b)] = b
    # (what comes first counts most)
    w = 1.0/(0.10+np.arange(n)*0.008)**0.5
    return (abs(A-B).sum(1)*w).sum()/((np.maximum(A, B)).sum(1)*w).sum()
def like(dirn, want):
    N = names(dirn, want); G = {n: [print_of(*load(p)) for p in ps] for n, ps in N.items()}; ks = list(G)
    own = {n: max([apart(a, b) for i, a in enumerate(g) for b in g[i+1:]] or [0]) for n, g in G.items()}
    rows = []
    for i, a in enumerate(ks):
        for b in ks[i+1:]:
            rows.append((min(apart(x, y) for x in G[a] for y in G[b]), a, b))
    rows.sort(); print('nearest pairs (0 the same, 1 nothing in common); own: how far their own takes are apart')
    s = lambda n: n.replace('arm.mill.', '').replace('arm.on.mill.', 'on ')
    for d, a, b in rows[:40]: print('  %.2f  %-14s %-14s own %.2f %.2f %s' % (d, s(a), s(b), own[a], own[b], 'TOO NEAR' if d < 1.12*max(own[a], own[b]) else ''))
    bad = [q for q in rows if q[0] < 1.12*max(own[q[1]], own[q[2]])]; print(len(bad), 'pairs too near of', len(rows)); 
    print('widest apart among their own takes:', ', '.join('%s %.2f' % (s(n), d) for n, d in sorted(own.items(), key=lambda q: -q[1])[:12]))
def tune_of(v, r):
    """for what goes round: its spectrum, and how fast each part of it comes and goes"""
    C = cochlea(np.concatenate([v, v, v[:r]]) if len(v)/r < 5 else v, r)*K40; m = 10*np.log10(C.mean(0)+1e-14); m = np.clip((m-m.max()+48)/48, 0, 1.1)
    mods = []
    for a, b in [(0, 12), (12, 22), (22, 31), (31, 40)]:
        e = np.log10(C[:, a:b].sum(1)+1e-12); e = np.maximum(e, e.max()-4); e = e-e.mean(); F = abs(np.fft.rfft(e*np.hanning(len(e))))**2/len(e); f = np.fft.rfftfreq(len(e), 0.008)
        mods += [np.sqrt(F[(f >= x) & (f < x*2)].sum()) for x in (0.5, 1, 2, 4, 8, 16, 32)]
    return np.concatenate([m*1.0, np.clip(np.array(mods)*0.55, 0, 1.2)])
def loops(dirn, want):
    N = names(dirn, want); G = {n: tune_of(*load(ps[0])) for n, ps in N.items()}; ks = list(G); rows = []
    for i, a in enumerate(ks):
        for b in ks[i+1:]: rows.append((abs(G[a][:40]-G[b][:40]).mean()+0.5*abs(G[a][40:]-G[b][40:]).mean(), a, b))
    rows.sort(); print('nearest pairs of what goes on')
    for d, a, b in rows[:36]: print('  %.3f  %-14s %-14s' % (d, a.replace('arm.on.mill.', ''), b.replace('arm.on.mill.', '')))
if __name__ == '__main__':
    k = sys.argv[1]
    if k == 'table': table(sys.argv[2], sys.argv[3:])
    if k == 'sheet':
        a = sys.argv[4:]; t = 1; pps = 170
        if a and a[0].startswith('takes='): t = int(a.pop(0)[6:])
        if a and a[0].startswith('pps='): pps = int(a.pop(0)[4:])
        hh = 150
        if a and a[0].startswith('high='): hh = int(a.pop(0)[5:])
        sheet(sys.argv[2], sys.argv[3], a, takes=t, pps=pps, high=hh)
    if k == 'like': like(sys.argv[2], sys.argv[3:])
    if k == 'loops': loops(sys.argv[2], sys.argv[3:])
