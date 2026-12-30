#!/usr/bin/env python3
"""The ear for the music of the great works: it says what is wrong with a piece without anybody listening.
  great.py table <wav ..>                          a line for each: how loud, how wide it swings, what it is made of, how rough, how much begins and on the beat, what clips, room for a voice
  great.py sheet out.png <piece.wav> [notes=x.csv] [beat=1.165]   a picture: what is in it, how loud each voice is, what is written, how rough, how dense, every bar against every other
  great.py read <notes.csv ..>                     what is wrong on paper: mud, clashes, whoever sings out of their range, what is the same twice, how full each phrase is
  great.py same <notes.csv>                        which phrases are alike, and how much
Files of the single voices (piece.ground.wav ..) are found beside the piece if `band play each=1` has written them."""
import sys, os, re, csv, wave
import numpy as np
sys.path.insert(0, '/tmp/claude-0/s/988394540130/scratchpad/mill/sound/tools')
from ear import kgain, cmap
from PIL import Image, ImageDraw, ImageFont
NAMES = ['ground', 'heart', 'iron', 'points', 'pipes', 'choir', 'bow', 'box', 'horn', 'drums', 'mouths']
COL = {'ground': (120, 120, 150), 'heart': (200, 60, 60), 'iron': (180, 170, 150), 'points': (110, 200, 200), 'pipes': (90, 160, 240), 'choir': (250, 170, 210), 'bow': (190, 130, 240), 'box': (250, 220, 90), 'horn': (250, 150, 50), 'drums': (220, 100, 70), 'mouths': (250, 120, 190)}
def load(p):
    w = wave.open(p); r = w.getframerate(); v = np.frombuffer(w.readframes(w.getnframes()), dtype='<i2').astype(np.float32).reshape(-1, w.getnchannels())/32768; return (np.repeat(v, 2, 1) if v.shape[1] == 1 else v), r
def kf(v, r):
    n = len(v); m = 1 << int(np.ceil(np.log2(n+r))); F = np.fft.rfft(v, m, axis=0); return np.fft.irfft(F*np.sqrt(kgain(np.fft.rfftfreq(m, 1/r)))[:, None], m, axis=0)[:n]
db = lambda x: 10*np.log10(np.maximum(x, 1e-12))-0.691
def loud(v, r):
    e = (kf(v, r)**2).sum(1); c = np.concatenate([[0], np.cumsum(e)])
    def win(long, hop): w, h = int(long*r), int(hop*r); i = np.arange(0, max(1, len(e)-w), h); return (c[np.minimum(i+w, len(e))]-c[i])/w
    m, s = win(.4, .1), win(3.0, .5); g = m[db(m) > -70]; g = g[db(g) > db(g.mean())-10] if len(g) else m
    gs = s[(db(s) > -70)]; gs = gs[db(gs) > db(gs.mean())-20] if len(gs) else s
    return dict(all=db(g.mean()), m=db(m), s=db(s), lra=np.percentile(db(gs), 95)-np.percentile(db(gs), 10), most=db(m.max()), least=np.percentile(db(m), 3), peak=20*np.log10(np.abs(v).max()+1e-9))
def spec(x, r, n, hop):
    x = np.pad(x, (n//2, n//2)); w = np.hanning(n).astype(np.float32); k = 1+(len(x)-n)//hop; out = np.empty((k, n//2+1), np.float32)
    for a in range(0, k, 256):
        i = np.arange(a, min(k, a+256)); out[a:a+len(i)] = np.abs(np.fft.rfft(x[(i[:, None]*hop)+np.arange(n)]*w, axis=1))**2/(w**2).sum()
    return out, np.fft.rfftfreq(n, 1/r)
def onsets(x, r, hop=.01):
    """how much louder it gets, in 24 bands, every hundredth of a second"""
    P, f = spec(x, r, 1024, int(hop*r)); E = np.geomspace(60, 14000, 25); B = np.stack([P[:, (f >= a) & (f < b)].sum(1) for a, b in zip(E, E[1:])], 1); L = np.log10(B+1e-9); L = np.maximum(L, L.max()-5.5)
    d = np.maximum(L[2:]-L[:-2], 0).sum(1); d = np.concatenate([[0], d, [0]]); w = int(1.0/hop); m = np.array([np.median(d[max(0, i-w):i+w]) for i in range(0, len(d), w//4)]); m = np.interp(np.arange(len(d)), np.arange(len(m))*(w//4), m)
    return np.maximum(d-1.8*m-.25, 0), hop
def rough(x, r, step=.25):
    """how much its loudest notes rub against one another (Plomp and Levelt, as Sethares reckons it), a number for each quarter of a second: a fifth .1, a semitone in the middle 1"""
    P, f = spec(x, r, 8192, int(step*r)); out = []
    for p in P:
        i = np.where((p[1:-1] > p[:-2]) & (p[1:-1] >= p[2:]) & (f[1:-1] > 50) & (f[1:-1] < 5000))[0]+1
        if len(i) < 2: out.append(0.); continue
        i = i[np.argsort(-p[i])[:18]]; a = np.sqrt(p[i]); g = f[i]; A, B = np.meshgrid(a, a); F, G = np.meshgrid(g, g); lo = np.minimum(F, G); s = .24/(.0207*lo+18.96); d = np.abs(F-G)*s
        out.append(float((A*B*(np.exp(-3.51*d)-np.exp(-5.75*d))).sum()/2/((a*a).sum()+1e-12)))
    return np.array(out)
def facts(p, beat):
    v, r = load(p); x = v.mean(1); d = loud(v, r); d['secs'] = len(x)/r
    P, f = spec(x, r, 4096, 4096); q = P.mean(0)*kgain(f); T = q.sum()+1e-12
    d['bands'] = [100*q[(f >= a) & (f < b)].sum()/T for a, b in [(0, 60), (60, 180), (180, 700), (700, 3000), (3000, 16000)]]
    o, h = onsets(x, r); t = np.arange(len(o))*h; k = o > .35; pk = np.where(k & (o >= np.roll(o, 1)) & (o > np.roll(o, -1)))[0]
    u = (t[pk]/(beat/12)); on = np.abs(u-np.round(u))*beat/12 < .02; d['often'] = len(pk)/d['secs']; w = o[pk]
    at = np.abs(((t[pk]/beat+.5) % 1)-.5)*beat < .03; d['on'] = 100*w[at].sum()/(w.sum()+1e-9)
    R = rough(x, r); d['rough'] = R.mean(); d['roughest'] = np.percentile(R, 95)
    d['clip'] = 100*(np.abs(v) > .98).any(1).mean(); d['side'] = 10*np.log10(((v[:, 0]-v[:, 1])**2).mean()/(((v[:, 0]+v[:, 1])**2).mean()+1e-12)+1e-12)
    m = (f > 800) & (f < 3900); d['talk'] = db(np.percentile((P[:, m]*kgain(f[m])).sum(1)*2/4096*2, 90))-(-26.0); d['dc'] = abs(x.mean())
    return v, r, x, d, R, (o, h)
def table(ps, beat):
    print(f"{'':30} {'secs':>5} | {'LUFS':>5} {'most':>5} {'least':>5} {'range':>5} {'peak':>5} | under 60, 180, 700, 3000, over  | rough (95%) | begins/s on beat | L-R  | voice")
    for p in ps:
        *_, d, R, o = facts(p, beat)
        print(f"{os.path.basename(p)[:-4]:30} {d['secs']:5.0f} | {d['all']:5.1f} {d['most']:5.1f} {d['least']:5.1f} {d['lra']:5.1f} {d['peak']:5.1f} | {' '.join('%4.0f' % b for b in d['bands'])}          | {d['rough']:.3f} {d['roughest']:.3f} | {d['often']:5.1f}  {d['on']:4.0f}% | {d['side']:5.1f} | {d['talk']:+4.0f}{'  CLIPS %.2f%%' % d['clip'] if d['clip'] > 0 else ''}{'  DC' if d['dc'] > .003 else ''}")
def notes(p):
    v = list(csv.DictReader(open(p)))
    for q in v:
        for k in ('phrase', 'at', 'long', 'high', 'to', 'loud', 'side', 'root', 'bass'): q[k] = float(q[k])
        q['t'] = q['phrase']*16+q['at']
    return v
FONT = ImageFont.load_default()
def sheet(out, p, beat, csvp, wide=0):
    v, r, x, d, R, (o, h) = facts(p, beat); secs = d['secs']; W = wide or int(np.clip(secs*9, 900, 1700)); L = 46; pps = W/secs; rows = []
    bar = 2*beat; X = lambda t: L+int(t*pps)
    def lines(g, H):
        for i in range(int(secs/bar)+1):
            c = (255, 255, 255) if i % 64 == 0 else (150, 150, 170) if i % 8 == 0 else None
            if c: g.line([(X(i*bar), 0), (X(i*bar), H)], fill=c)
    # what is in it
    H = 250; fr = np.geomspace(14000, 30, H); img = np.zeros((H, W)); T = (np.arange(W)+.5)/pps
    for n, lo, hi in [(8192, 0, 160), (4096, 160, 600), (2048, 600, 2500), (512, 2500, 1e9)]:
        hop = max(128, int(r/pps/2)); P, f = spec(x, r, n, hop); ti = np.clip((T*r/hop).astype(int), 0, len(P)-1)
        for y in np.where((fr >= lo) & (fr < hi))[0]:
            m = (f >= fr[y]*.985) & (f <= fr[y]*1.015); q = P[:, m].max(1) if m.any() else P[:, np.argmin(np.abs(f-fr[y]))]; img[y] = q[ti]*fr[y]**.6
    q = 10*np.log10(img+1e-13); top = np.percentile(q, 99.8); im = Image.new('RGB', (W+L+4, H), (18, 18, 22)); im.paste(Image.fromarray(cmap((q-top+66)/66)), (L, 0)); g = ImageDraw.Draw(im)
    for k in (50, 100, 200, 400, 800, 1600, 3200, 6400, 12800): y = int(np.log(14000/k)/np.log(14000/30)*(H-1)); g.text((2, y-5), str(k), fill=(170, 170, 180), font=FONT); g.line([(L-4, y), (L, y)], fill=(170, 170, 180))
    lines(g, 6); rows.append(im)
    # how loud
    H = 70; im = Image.new('RGB', (W+L+4, H), (18, 18, 22)); g = ImageDraw.Draw(im)
    Y = lambda l: int(np.clip((-6-l)/(54), 0, 1)*(H-1))
    for l in (-10, -20, -30, -40, -50): g.line([(L, Y(l)), (W+L, Y(l))], fill=(50, 50, 60)); g.text((2, Y(l)-5), str(l), fill=(170, 170, 180), font=FONT)
    lines(g, H)
    for k, c, hop, w in [('m', (90, 140, 180), .1, .2), ('s', (250, 220, 120), .5, 1.5)]: pts = [(X(i*hop+w), Y(a)) for i, a in enumerate(d[k])]; g.line(pts, fill=c)
    g.text((L+4, 2), f"{os.path.basename(p)}   {secs:.0f} s   {d['all']:.1f} LUFS, range {d['lra']:.1f}, peak {d['peak']:.1f} dB, voice {d['talk']:+.0f}", fill=(255, 255, 255), font=FONT); rows.append(im)
    # each of the ten
    each = [(n, p[:-4]+f'.{n}.wav') for n in NAMES]; each = [(n, q) for n, q in each if os.path.exists(q)]
    if each:
        H = 13; im = Image.new('RGB', (W+L+4, H*len(each)), (18, 18, 22)); g = ImageDraw.Draw(im)
        for i, (n, q) in enumerate(each):
            u, _ = load(q); m = db((kf(u, r)**2).sum(1)); w = int(r/pps); k = len(u)//w; e = 10**((m+.691)/10); e = db(e[:k*w].reshape(k, w).mean(1)); c = np.array(COL[n])
            for j in range(min(k, W)):
                a = np.clip((e[j]+58)/40, 0, 1)
                if a > 0: g.line([(L+j, H*i+1), (L+j, H*i+H-2)], fill=tuple((c*a).astype(int)))
            g.text((1, H*i), n, fill=tuple(c), font=FONT)
        lines(g, 4); rows.append(im)
    # what is written
    if csvp:
        v = notes(csvp); first = min(q['phrase'] for q in v); lo, hi = -15, 50; k = 4; H = (hi-lo)*k; im = Image.new('RGB', (W+L+4, H), (12, 12, 15)); g = ImageDraw.Draw(im)
        for o_ in range(-12, 49, 12): y = (hi-o_)*k; g.line([(L, y), (W+L, y)], fill=(45, 45, 55)); g.text((2, y-5), f'do{o_//12:+d}', fill=(150, 150, 160), font=FONT)
        for q in sorted(v, key=lambda q: -q['long']):
            if q['hand'] in ('Heart', 'Tick', 'Vent', 'Breath', 'Brush', 'Switch', 'Knock', 'Edge', 'Hum'): continue
            t = (q['t']-first*16)*beat; c = np.array(COL[q['on']]); a = .35+.65*min(1, q['loud']/.6); y0, y1 = (hi-q['high'])*k, (hi-q['to'])*k; x0, x1 = X(t), max(X(t+q['long']*beat), X(t)+2)
            g.line([(x0, y0), (x1, y1)], fill=tuple((c*a).astype(int)), width=3 if q['loud'] > .3 else 2)
        lines(g, H); rows.append(im)
    # how rough, how dense
    H = 46; im = Image.new('RGB', (W+L+4, H), (18, 18, 22)); g = ImageDraw.Draw(im); g.text((1, 2), 'rough', fill=(240, 110, 90), font=FONT); g.text((1, 26), 'begins', fill=(110, 200, 200), font=FONT)
    k = max(1, int(1/.25)); RR = np.convolve(R, np.ones(k)/k, 'same'); g.line([(X(i*.25), 22-int(min(1, a/.35)*21)) for i, a in enumerate(RR)], fill=(240, 110, 90)); c = np.convolve((o > .35) & (o >= np.roll(o, 1)) & (o > np.roll(o, -1)), np.ones(100)/8, 'same')
    for j in range(W): a = c[min(len(c)-1, int(j/pps/h))]; g.line([(L+j, H-1), (L+j, H-1-int(min(1, a)*20))], fill=(110, 200, 200))
    lines(g, H); rows.append(im)
    # every bar against every other
    P, f = spec(x, r, 2048, 1024); E = np.geomspace(45, 13000, 37); B = np.stack([P[:, (f >= a) & (f < max(b, a+16))].mean(1) for a, b in zip(E, E[1:])], 1)*1.; Q = 10*np.log10(B+1e-11); Q = np.clip((Q-np.percentile(Q, 99.5)+55)/55, 0, 1); hb = bar*r/1024; n = int(len(Q)/hb); V = np.array([np.concatenate([z.mean(0) for z in np.array_split(Q[int(i*hb):int((i+1)*hb)], 8)]) for i in range(n)]); S = np.array([1-np.abs(V-V[i]).sum(1)/np.maximum(np.maximum(V, V[i]).sum(1), 1e-6) for i in range(n)]) if n > 1 else np.ones((1, 1))
    z = min(4, max(2, 260//max(n, 1))); s = Image.fromarray(cmap(np.clip((S-.45)/.55, 0, 1))).resize((n*z, n*z), Image.NEAREST); off = S-np.eye(n)*2
    im = Image.new('RGB', (W+L+4, max(s.height, 60)+2), (18, 18, 22)); im.paste(s, (L, 0)); g = ImageDraw.Draw(im); tx = [f"bars alike at best {off.max(1).mean():.2f} on the average; {100*(off.max(1) > .93).mean():.0f}% of them have been heard before", f"rough {d['rough']:.3f}, one second in twenty over {d['roughest']:.3f}", f"begins {d['often']:.1f} a second, {d['on']:.0f}% of it on the beat", "loudness under 60 / 180 / 700 / 3000 / over: "+' '.join('%.0f%%' % b for b in d['bands']), f"left against right {d['side']:.1f} dB"]
    for i, l in enumerate(tx): g.text((L+n*z+14, 6+i*14), l, fill=(230, 230, 230), font=FONT)
    rows.append(im)
    H = sum(i.height+3 for i in rows); o = Image.new('RGB', (rows[0].width, H), (60, 60, 70)); y = 0
    for i in rows: o.paste(i, (0, y)); y += i.height+3
    o.save(out); print(out, o.size)
HOLD = set('Pipe Stopped Steam Reed Barrel Brass Flute Conch Paper Bow Lone Rail Gurdy Rim Hum Hooter Upright Fork Chime Bell'.split()); PITCH = HOLD | set('Comb Celesta Bone Glass Wire Neck Pizz Iron'.split())
RANGE = dict(Pipe=(-12, 48), Stopped=(-5, 43), Steam=(-7, 36), Reed=(-12, 41), Barrel=(0, 43), Brass=(-19, 29), Flute=(5, 43), Conch=(-19, 24), Paper=(0, 31), Bow=(-14, 43), Lone=(-5, 50), Gurdy=(-5, 38), Rim=(-5, 50), Comb=(17, 60), Celesta=(12, 60), Bone=(12, 55), Glass=(12, 60), Wire=(-14, 50), Neck=(-10, 43), Pizz=(-14, 43), Upright=(-14, 50), Fork=(0, 50))
def read(ps):
    for p in ps:
        v = notes(p); print('\n'+os.path.basename(p)); phr = sorted(set(q['phrase'] for q in v)); seen = {}
        for n in phr:
            w = [q for q in v if q['phrase'] == n]; pw = [q for q in w if q['hand'] in PITCH]; bad = []
            # whoever plays what they have not got
            for q in pw:
                a, b = RANGE.get(q['hand'], (-24, 60))
                if not a <= q['high'] <= b: bad.append(f"{q['hand']} at {q['high']:.0f}")
            # low notes too close together, and what grinds: held notes a semitone apart that are not meant to be
            hold = [q for q in pw if q['hand'] in HOLD and q['hand'] not in ('Hum', 'Hooter') and q['long'] >= .9 and q['loud'] > .12]; mud = rub = 0
            for i, a in enumerate(hold):
                for b in hold[i+1:]:
                    o = min(a['at']+a['long'], b['at']+b['long'])-max(a['at'], b['at']); s = abs(a['high']-b['high'])
                    if o > .4:
                        if 0 < s <= 4 and max(a['high'], b['high']) < 5: mud += o
                        if s in (1, 13) and a['on'] != 'ground' and b['on'] != 'ground': rub += o
            # tunes against their chords, on the beat
            tune = [q for q in pw if q['on'] in ('box', 'horn', 'pipes', 'bow') and q['long'] >= .3 and abs(q['at']-round(q['at'])) < .02]; off = [q for q in tune if (round(q['high'])-int(q['root'])) % 12 not in [int(c) % 12 for c in q['chord'].split()]]
            key = tuple(sorted((round(q['at']*24), q['hand'], round(q['high'])) for q in w if q['on'] not in ('ground', 'heart'))); same = seen.get(key); seen[key] = n
            by = {}
            for q in w: by[q['on']] = by.get(q['on'], 0)+1
            print(f"  {int(n):3} {len(w):4} notes  {' '.join(f'{k}{by[k]}' for k in NAMES if k in by):90} beside the chord {len(off)}/{len(tune)}  low and close {mud:.0f}  rubs {rub:.0f}{'  THE SAME AS %d' % same if same is not None else ''}{'  OUT OF RANGE '+', '.join(sorted(set(bad))[:5]) if bad else ''}")
def same(p):
    v = notes(p); phr = sorted(set(q['phrase'] for q in v)); K = {n: set((round(q['at']*12), q['on'], round(q['high'])) for q in v if q['phrase'] == n and q['on'] not in ('ground', 'heart')) for n in phr}; worst = []
    for i, a in enumerate(phr):
        for b in phr[i+1:]: u = len(K[a] | K[b]); worst.append((len(K[a] & K[b])/max(1, u), int(a), int(b)))
    worst.sort(reverse=True); print(os.path.basename(p), 'most alike:', ', '.join(f'{a}={b} {s:.2f}' for s, a, b in worst[:8]))
if __name__ == '__main__':
    a = sys.argv[1:]; opt = {x.split('=')[0]: x.split('=')[1] for x in a if '=' in x}; a = [x for x in a if '=' not in x]; beat = float(opt.get('beat', 1.165))
    if a[0] == 'table': table(a[1:], beat)
    if a[0] == 'sheet': sheet(a[1], a[2], beat, opt.get('notes'), int(opt.get('wide', 0)))
    if a[0] == 'read': read(a[1:])
    if a[0] == 'same': [same(p) for p in a[1:]]
