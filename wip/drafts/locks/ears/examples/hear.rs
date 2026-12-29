// hear <out.ppm> <name> ..: what a sound looks like: height upwards (20 .. 16000), to the right the seconds; and how loud and how long it is
use ears::sound::arms;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (w, h) = (300usize, 130usize);
    let names = &a[1..];
    let cols = 5;
    let rows = names.len().div_ceil(cols);
    let mut px = vec![0u8; (w + 6) * cols * (h + 6) * rows * 3];
    let full = (w + 6) * cols;
    for (n, name) in names.iter().enumerate() {
        let (name, take) = name.split_once(':').map_or((name.as_str(), 0), |q| (q.0, q.1.parse().unwrap()));
        let v = arms::make(name, take).unwrap_or_else(|| panic!("nobody has made {name}"));
        let hz = arms::rate(name);
        let secs = v.len() as f32 / hz;
        let top = v.iter().map(|x| x.unsigned_abs()).max().unwrap();
        println!("{name}:{take}  {secs:.2} s  top {top}");
        let (ox, oy) = ((n % cols) * (w + 6), (n / cols) * (h + 6));
        let show = 2.2f32;
        for y in 0..h {
            let f = 60.0 * (13000.0f32 / 60.0).powf(1.0 - y as f32 / h as f32);
            if f > hz * 0.46 { continue; }
            let g = (std::f32::consts::PI * f / hz).tan();
            let q = 0.08;
            let a1 = 1.0 / (1.0 + g * (g + q));
            let (mut s1, mut s2) = (0.0f32, 0.0f32);
            let mut acc = vec![0.0f32; w];
            let mut cnt = vec![1.0f32; w];
            for (i, x) in v.iter().enumerate() {
                let c = *x as f32 / 32768.0 - s2;
                let v1 = a1 * s1 + g * a1 * c;
                let v2 = s2 + g * a1 * s1 + g * g * a1 * c;
                (s1, s2) = (2.0 * v1 - s1, 2.0 * v2 - s2);
                let k = (i as f32 / hz / show * w as f32) as usize;
                if k < w { acc[k] += (v1 * q).powi(2); cnt[k] += 1.0; }
            }
            for k in 0..w {
                let d = 10.0 * (acc[k] / cnt[k]).max(1e-12).log10();
                let m = ((d + 78.0) / 50.0).clamp(0.0, 1.0);
                let p = ((oy + y) * full + ox + k) * 3;
                px[p] = (255.0 * m) as u8; px[p + 1] = (255.0 * m * m) as u8; px[p + 2] = (120.0 * (1.0 - m) * m * 4.0 + 20.0) as u8;
            }
        }
    }
    let mut out = format!("P6\n{} {}\n255\n", full, (h + 6) * rows).into_bytes();
    out.extend(px);
    std::fs::write(&a[0], out).unwrap();
}
