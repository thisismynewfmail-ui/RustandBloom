
import sys, numpy as np
from PIL import Image
# widths.py mine.png ref.png : runs of figure per row, both brought to one height
def load(p, box=None):
    im = Image.open(p).convert("RGB")
    if box: im = im.crop(box)
    a = np.asarray(im).astype(int)
    bg = a[2, 2]
    m = (np.abs(a - bg).sum(2) > 26)
    ys = np.where(m.sum(1) > 1)[0]; xs = np.where(m.sum(0) > 1)[0]
    return a, m, ys.min(), ys.max(), xs.min(), xs.max()
def runs(r):
    d = np.diff(np.concatenate([[0], r.astype(int), [0]]))
    s, e = np.where(d == 1)[0], np.where(d == -1)[0]
    return [(int(x), int(y)) for x, y in zip(s, e) if y - x > 1]
A = load(sys.argv[1]); B = load(sys.argv[2])
def at(o, t):
    a, m, y0, y1, x0, x1 = o
    H = y1 - y0
    y = int(round(y0 + t * H))
    c = (x0 + x1) / 2
    return [(round((s - c) / H * 100, 1), round((e - c) / H * 100, 1)) for s, e in runs(m[y])]
for i in range(0, 101, 2):
    f = lambda q: "  ".join(f"{s:6.1f}..{e:5.1f}({e - s:4.1f})" for s, e in q)
    print(f"{i:3d}%  mine {f(at(A, i / 100)):58s} | ref {f(at(B, i / 100))}")
