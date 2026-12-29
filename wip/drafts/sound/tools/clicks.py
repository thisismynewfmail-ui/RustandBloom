# where a tape jumps: the second difference against what is usual around it. Says when, and how far out of the ordinary; and how wide it is (left against right)
import sys, wave, numpy as np
for p in sys.argv[1:]:
    w = wave.open(p); r = w.getframerate(); c = w.getnchannels(); d = w.readframes(w.getnframes())
    v = np.frombuffer(d, '<i4').astype(float)/2**31 if w.getsampwidth() == 4 else np.frombuffer(d, '<i2').astype(float)/2**15
    v = v.reshape(-1, c); m = v.mean(1); x = np.abs(np.diff(m, 2)); k = int(r*0.02)
    e = np.sqrt(np.convolve(x*x, np.ones(k)/k, 'same'))+1e-5
    q = np.where((x > 14*e) & (x > 0.01))[0]; out = []
    for i in q:
        if not out or i-out[-1][0] > r*0.03: out.append([i, x[i]/e[i], x[i]])
    wide = np.sqrt(((v[:, 0]-v[:, -1])**2).mean()/(v**2).mean()+1e-12)
    print('%-26s %5.1f s, loudest %.2f, %d jumps, width %.2f' % (p.split('/')[-1], len(m)/r, np.abs(v).max(), len(out), wide), ' '.join('%.2fs(%.0f, %.3f)' % (i/r, a, b) for i, a, b in out[:14]))
