# how far a voice at arm's length stands out of what a station does, in each of the bands that carry words: dB, for how much of the time
import sys, glob, numpy as np
sys.path.insert(0, '/tmp/claude-0/s/988394540130/scratchpad/mill/sound/tools')
from ear import load, stft
rng = np.random.default_rng(3); S = [load(p)[0] for p in sorted(glob.glob('/tmp/claude-0/s/988394540130/scratchpad/mill/sound/wav/syl/*.wav'))]
r = 32000; talk = np.zeros(r*40); q = 0.2
while q < 39: 
    v = S[rng.integers(len(S))]*0.8*0.7; a = int(q*r); talk[a:a+len(v)] += v[:len(talk)-a]; q += 0.6 if rng.random() < 0.11 else 0.135
B = [(400, 800), (800, 1600), (1600, 3200)]
def bands(v):
    P, f = stft(v, r, 4096, 2048); return np.array([10*np.log10(P[:, (f >= a) & (f < b)].sum(1)+1e-13) for a, b in B]).T
T = bands(talk); T = np.percentile(T, 60, axis=0); print('a voice lies at', T.round(1))
for p in sys.argv[1:]:
    v, _ = load(p); M = bands(v); d = T-M; good = (np.clip((d+12)/24, 0, 1)).mean(1)
    print('%-28s over it by %s (median), under it %s of the time; one understands %.0f%% on average, %.0f%% at the worst tenth' % (p.split('/')[-1], np.median(d, axis=0).round(0), (d < 0).mean(0).round(2), 100*good.mean(), 100*np.percentile(good, 10)))
