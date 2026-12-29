f='/home/user/RustandBloom/rust/crates/bloom_mill/src/heard.rs'
s=open(f).read()
a='        "heap" => &[("arm.on.mill.head.wire", [0.0, 1.4, 0.0], 0.30, 1.0), ("arm.on.mill.head.whisper", [0.1, 0.5, -0.3], 0.35, 1.0)],\n'
assert s.count(a)==1
if '"till" => &[' not in s:
    s=s.replace(a,a+'''        "till" => &[("arm.on.mill.head.clockwork", [-0.17, 0.98, -0.25], 0.14, 1.15)],
        "terminal" => &[("arm.on.mill.head.lungs", [0.0, 0.45, 0.1], 0.24, 1.2), ("arm.on.mill.head.fan", [0.0, 0.45, -0.2], 0.14, 1.25)],
        "fortune" => &[("arm.on.mill.head.clockwork", [0.0, 1.38, 0.28], 0.14, 0.8)],
        "bell" => &[("arm.on.mill.head.ticker", [0.0, 0.45, 0.0], 0.20, 1.3), ("arm.on.mill.head.breath", [0.0, 0.62, 0.0], 0.16, 1.35)],
''')
    open(f,'w').write(s); print('heard.rs')
