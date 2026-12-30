#!/usr/bin/env python3
"""How loud each instrument is as it is made, and whether it is in tune: out of what `band hands <folder>` writes (four notes of four seconds each: at home, half as hard, an octave higher, a fifth lower).
  hands.py <folder> <log of band hands> [target=-15]"""
import sys, os, re, wave
import numpy as np
sys.path.insert(0, '/tmp/claude-0/s/988394540130/scratchpad/mill/sound/tools')
from ear import kgain
def load(p):
    w = wave.open(p); r = w.getframerate(); v = np.frombuffer(w.readframes(w.getnframes()), dtype='<i2').astype(np.float64).reshape(-1, w.getnchannels())/32768; return v, r
def kf(v, r):
    n = len(v); F = np.fft.rfft(v, 2*n, axis=0); return np.fft.irfft(F*np.sqrt(kgain(np.fft.rfftfreq(2*n, 1/r)))[:, None], axis=0)[:n]
def loud(v, r, win=0.2):
    e = (kf(v, r)**2).sum(1); c = np.concatenate([[0], np.cumsum(e)]); w = int(win*r); return 10*np.log10((c[w:]-c[:-w]).max()/w+1e-12)-0.691
folder, log = sys.argv[1], sys.argv[2]; target = float(next((a.split('=')[1] for a in sys.argv if a.startswith('target=')), -15))
home = {}
K = {l.split()[0]: float(l.split()[1]) for l in open(log) if len(l.split()) == 2 and l.split()[1].replace('.', '').isdigit()}
HOME = {**{h: 36 for h in 'Comb Celesta Glass Till Bone Anvil'.split()}, **{h: 42 for h in 'Tic Clap Link'.split()}, **{h: 0 for h in 'Gong Boiler Felt Hide Conch Brass Hum Heart Knock Iron'.split()}, 'Rail': 35, 'Snare': 14}
out = []
for h, k in K.items():
    v, r = load(f'{folder}/{h}.wav'); q = 4*r; L = [loud(v[i*q:(i+1)*q], r)-20*np.log10(k) for i in range(4)]
    f0 = 94.4*2**(HOME.get(h, 14)/12)
    # where its strongest notes lie, against the one that was asked for (cents)
    x = v[int(0.10*r):int(1.35*r)].sum(1); n = 1 << 17; P = np.abs(np.fft.rfft(x*np.hanning(len(x)), n))**2; f = np.fft.rfftfreq(n, 1/r); m = (f > f0*0.94) & (f < f0*1.06); near = f[m][P[m].argmax()] if P[m].sum() > 0 else f0
    share = P[m].sum()/P[(f > 30)].sum(); cents = 1200*np.log2(near/f0)
    env = np.sqrt((v[:q]**2).sum(1)); e = np.convolve(env, np.ones(320)/320, 'same'); top = e.max(); t = np.arange(len(e))/r; at = t[e.argmax()]; fall = t[(e > top*0.1)].max()
    peak = np.abs(v[:q]).max()/k
    # (what is over at once is not made louder than the tape is wide)
    out.append((h, min(10**((target-L[0])/20), 0.85/peak)))
    print(f'{h:8} {L[0]:6.1f} LUFS  half {L[1]-L[0]:+5.1f}  octave up {L[2]-L[0]:+5.1f}  fifth down {L[3]-L[0]:+5.1f}  | its note {cents:+5.0f} cents, {100*share:3.0f}% of it | loudest at {at:4.2f} s, 20 dB down after {fall:4.2f} s | peak {peak:4.2f}')
was = dict(re.findall(r'\((\w+), ([0-9.]+)\)', open('/tmp/claude-0/s/988394540130/scratchpad/music/dev/great/hands.rs').read().split('const LEVELS')[1]))
out = [(h, k*float(was.get(h, 0.2))) for h, k in out]
print('const LEVELS: &[(Hand, f32)] = &[\n    '+' '.join(f'({h}, {k:.4g}),' for h, k in out)+'\n];')
