# one id for a script or a shader that has none yet: python3 uid.py <file>...
import random, sys, os
C = "abcdefghijklmnopqrstuvwxy012345678"  # as the engine writes them: base 34
for p in sys.argv[1:]:
    if os.path.exists(p + ".uid"): continue
    n = random.SystemRandom().getrandbits(62)
    s = ""
    while n: s = C[n % 34] + s; n //= 34
    open(p + ".uid", "w").write("uid://" + s + "\n")
    print(p, s)
