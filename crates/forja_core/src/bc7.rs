//! BC7, the compressed format that the video cards of computers read without unpacking (Windows, Linux, Mac): 4 x 4
//! pixels take 16 bytes, a quarter of RGBA. Phones use ASTC instead (texture.rs).
//!
//! The format has 8 ways ("modes") of spending the 16 bytes. This encoder tries 4 of them and keeps the closest one:
//! - **6:** one straight line of 16 colors, transparency included. Enough for most blocks.
//! - **1:** two groups of pixels, each with its own line of 8 colors: a block where two things meet. The format has 64
//!   shapes for the groups.
//! - **5:** one channel apart from the other three, each side with its line of 4: cut-out leaves, normal maps, and maps
//!   that keep different things in each channel. A block with a single color is exact with it.
//!
//! The ends of a line come from the direction where the colors spread the most, and then from the pixels themselves
//! (least squares), twice. `decode` reads a block back: the tool checks the loss with it before choosing.

/// 4 x 4 pixels, row by row: red, green, blue, alpha.
pub type Pixels = [[u8; 4]; 16];
type Px = [f32; 4];
type Ends = [[i32; 4]; 2];

/// Place of each step between the two ends, out of 64.
const STEPS_4: [i32; 4] = [0, 21, 43, 64];
const STEPS_8: [i32; 8] = [0, 9, 18, 27, 37, 46, 55, 64];
const STEPS_16: [i32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];

/// Pixels of the second group in each shape of mode 1: bit 0 = the first pixel.
const SHAPES: [u16; 64] = [
    0xCCCC, 0x8888, 0xEEEE, 0xECC8, 0xC880, 0xFEEC, 0xFEC8, 0xEC80, 0xC800, 0xFFEC, 0xFE80, 0xE800, 0xFFE8, 0xFF00, 0xFFF0, 0xF000,
    0xF710, 0x008E, 0x7100, 0x08CE, 0x008C, 0x7310, 0x3100, 0x8CCE, 0x088C, 0x3110, 0x6666, 0x366C, 0x17E8, 0x0FF0, 0x718E, 0x399C,
    0xAAAA, 0xF0F0, 0x5A5A, 0x33CC, 0x3C3C, 0x55AA, 0x9696, 0xA55A, 0x73CE, 0x13C8, 0x324C, 0x3BDC, 0x6996, 0xC33C, 0x9966, 0x0660,
    0x0272, 0x04E4, 0x4E40, 0x2720, 0xC936, 0x936C, 0x39C6, 0x639C, 0x9336, 0x9CC6, 0x817E, 0xE718, 0xCCF0, 0x0FCC, 0x7744, 0xEE22,
];
/// The pixel of the second group that saves one bit, in each shape (in the first group it is always pixel 0).
const ANCHORS: [u8; 64] = [
    15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 2, 8, 2, 2, 8, 8, 15, 2, 8, 2, 2, 8, 8, 2, 2,
    15, 15, 6, 8, 2, 8, 15, 15, 2, 8, 2, 2, 2, 15, 15, 6, 6, 2, 6, 8, 15, 15, 2, 2, 15, 15, 15, 15, 15, 2, 2, 15,
];

/// Squared error of a whole block that nobody sees (about 46 dB): below it, the other modes are not tried.
const ENOUGH: f32 = 72.0;
/// Shapes of mode 1 tried to the end, the most promising first.
const TRIES: usize = 2;

/// Compresses 4 x 4 pixels.
pub fn encode(px: &Pixels) -> [u8; 16] {
    if px.iter().all(|p| *p == px[0]) { return flat(px[0]); }
    let f: [Px; 16] = px.map(|p| p.map(f32::from));
    let opaque = px.iter().all(|p| p[3] == 255);
    let mut best = mode6(&f, opaque);
    if best.error > ENOUGH {
        if opaque { best = best.or(mode1(&f, best.error)); }
        // Opaque: transparency apart would only lose steps.
        for turn in opaque as usize..4 { best = best.or(mode5(&f, turn)); }
    }
    best.bits.to_le_bytes()
}

/// One try: the block and its squared error.
#[derive(Clone, Copy)]
struct Try { error: f32, bits: u128 }
impl Try {
    const NONE: Self = Self { error: f32::MAX, bits: 0 };
    fn or(self, o: Self) -> Self { if o.error < self.error { o } else { self } }
}

/// Bits of a block, the lowest first.
struct Bits(u128, u32);
impl Bits {
    fn put(&mut self, v: i32, n: u32) { self.0 |= (v as u128) << self.1; self.1 += n; }
    fn take(&mut self, n: u32) -> i32 { let v = (self.0 >> self.1) as i32 & ((1 << n) - 1); self.1 += n; v }
}

fn dot(a: &Px, b: &Px) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3] }
fn each(f: impl FnMut(usize) -> f32) -> Px { std::array::from_fn(f) }

/// The straight line that passes closest to these colors: the two places on it where the farthest colors fall.
fn line(px: &[Px]) -> [Px; 2] {
    let n = 1.0 / px.len() as f32;
    let mut mean = [0.0; 4];
    for p in px { for c in 0..4 { mean[c] += p[c] * n; } }
    let mut m = [[0f32; 4]; 4];
    for p in px {
        let d = each(|c| p[c] - mean[c]);
        for (row, v) in m.iter_mut().zip(d) { for c in 0..4 { row[c] += v * d[c]; } }
    }
    let wide = (0..4).max_by(|a, b| m[*a][*a].total_cmp(&m[*b][*b])).unwrap_or(0);
    if m[wide][wide] <= 0.0 { return [mean, mean]; }
    let mut v = m[wide];
    for _ in 0..4 {
        let next = each(|c| dot(&m[c], &v));
        let k = 1.0 / next.iter().fold(1e-20f32, |a, x| a.max(x.abs()));
        v = next.map(|x| x * k);
    }
    let k = 1.0 / dot(&v, &v).max(1e-20);
    let (lo, hi) = px.iter().map(|p| dot(&each(|c| p[c] - mean[c]), &v) * k).fold((f32::MAX, f32::MIN), |(a, b), t| (a.min(t), b.max(t)));
    [lo, hi].map(|t| each(|c| (mean[c] + v[c] * t).clamp(0.0, 255.0)))
}

/// The step closest to each color, and the sum of the squared errors.
fn pick<const K: usize>(px: &[Px], [a, b]: &Ends, steps: &[i32; K]) -> ([u8; 16], f32) {
    let colors: [Px; K] = std::array::from_fn(|i| each(|c| (((64 - steps[i]) * a[c] + steps[i] * b[c] + 32) >> 6) as f32));
    let (from, d) = (each(|c| a[c] as f32), each(|c| (b[c] - a[c]) as f32));
    let (last, len) = ((K - 1) as f32, dot(&d, &d));
    let k = if len > 0.0 { last / len } else { 0.0 };
    let (mut at, mut error) = ([0u8; 16], 0.0);
    for (p, at) in px.iter().zip(&mut at) {
        let i = (dot(&each(|c| p[c] - from[c]), &d) * k + 0.5).clamp(0.0, last) as usize;
        *at = i as u8;
        let e = each(|c| p[c] - colors[i][c]);
        error += dot(&e, &e);
    }
    (at, error)
}

/// With each color on its step, the ends that lose the least (least squares). None = all on the same step.
fn solve<const K: usize>(px: &[Px], at: &[u8; 16], steps: &[i32; K]) -> Option<[Px; 2]> {
    let (mut aa, mut ab, mut bb, mut pa, mut pb) = (0.0, 0.0, 0.0, [0.0; 4], [0.0; 4]);
    for (p, i) in px.iter().zip(at) {
        let b = steps[*i as usize] as f32 / 64.0;
        let a = 1.0 - b;
        aa += a * a;
        ab += a * b;
        bb += b * b;
        for c in 0..4 { pa[c] += a * p[c]; pb[c] += b * p[c]; }
    }
    let det = aa * bb - ab * ab;
    if det < 1e-4 { return None; }
    let k = 1.0 / det;
    Some([each(|c| ((bb * pa[c] - ab * pb[c]) * k).clamp(0.0, 255.0)), each(|c| ((aa * pb[c] - ab * pa[c]) * k).clamp(0.0, 255.0))])
}

/// The pixel that saves a bit needs a step of the first half: if it is in the second one, the line turns around.
fn turn<T>(at: &mut [u8], anchor: usize, ends: &mut [T; 2], steps: u8) {
    if at[anchor] >= steps / 2 { ends.swap(0, 1); for i in at { *i = steps - 1 - *i; } }
}

/// One line with transparency: ends of 7 bits per channel plus one shared by the 4 channels, 16 steps.
fn mode6(px: &[Px; 16], opaque: bool) -> Try {
    let (mut best, mut ends) = (Try::NONE, line(px));
    for _ in 0..3 {
        // (7 bits per channel, the last bit). Opaque stays opaque: 255 needs the last bit.
        let mut near = ends.map(|e| (opaque as i32..2).map(|low| {
            let q: [i32; 4] = e.map(|v| ((v - low as f32) * 0.5).round().clamp(0.0, 127.0) as i32);
            let off = each(|c| (q[c] * 2 + low) as f32 - e[c]);
            (dot(&off, &off), q, low)
        }).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap());
        let (mut at, error) = pick(px, &[0, 1].map(|e| near[e].1.map(|v| v * 2 + near[e].2)), &STEPS_16);
        let next = solve(px, &at, &STEPS_16);
        if error < best.error {
            turn(&mut at, 0, &mut near, 16);
            let mut b = Bits(1 << 6, 7);
            for c in 0..4 { for e in &near { b.put(e.1[c], 7); } }
            for e in &near { b.put(e.2, 1); }
            for (i, v) in at.iter().enumerate() { b.put(*v as i32, 4 - (i == 0) as u32); }
            best = Try { error, bits: b.0 };
        }
        match next { Some(n) if best.error > 0.0 => ends = n, _ => break }
    }
    best
}

/// Two groups, opaque: ends of 6 bits per channel plus one shared by both ends of the group, 8 steps.
fn mode1(px: &[Px; 16], beat: f32) -> Try {
    let mut best = Try { error: beat, bits: 0 };
    for shape in shapes(px) {
        let mask = SHAPES[shape];
        let (mut at, mut error) = ([0u8; 16], 0.0);
        let mut groups = [([[0i32; 4]; 2], 0); 2];
        for (g, out) in groups.iter_mut().enumerate() {
            let (mut set, mut place, mut n) = ([[0f32; 4]; 16], [0usize; 16], 0);
            for (i, p) in px.iter().enumerate() { if (mask >> i & 1) as usize == g { (set[n], place[n]) = (*p, i); n += 1; } }
            let (mut e, low, mut steps, lost) = group(&set[..n]);
            error += lost;
            if error >= best.error { break; }
            let anchor = if g == 0 { 0 } else { ANCHORS[shape] as usize };
            turn(&mut steps[..n], place[..n].iter().position(|i| *i == anchor).unwrap_or(0), &mut e, 8);
            for (i, s) in place[..n].iter().zip(steps) { at[*i] = s; }
            *out = (e, low);
        }
        if error >= best.error { continue; }
        let mut b = Bits(1 << 1, 2);
        b.put(shape as i32, 6);
        for c in 0..3 { for (e, _) in &groups { b.put(e[0][c], 6); b.put(e[1][c], 6); } }
        for (_, low) in &groups { b.put(*low, 1); }
        for (i, v) in at.iter().enumerate() { b.put(*v as i32, 3 - (i == 0 || i == ANCHORS[shape] as usize) as u32); }
        best = Try { error, bits: b.0 };
    }
    if best.bits == 0 { Try::NONE } else { best }
}
/// 6 bits and the shared one -> 8 bits.
fn wide6(v: i32, low: i32) -> i32 { let v = v * 2 + low; v << 1 | v >> 6 }
/// One group of mode 1: the ends (6 bits), the shared bit, the step of each color and the error.
fn group(px: &[Px]) -> (Ends, i32, [u8; 16], f32) {
    let (mut best, mut ends) = (([[0; 4]; 2], 0, [0; 16], f32::MAX), line(px));
    for _ in 0..3 {
        let mut next = None;
        for low in 0..2 {
            let q: Ends = ends.map(|e| e.map(|v| ((v * (127.0 / 255.0) - low as f32) * 0.5).round().clamp(0.0, 63.0) as i32));
            let mut full = q.map(|e| e.map(|v| wide6(v, low)));
            for e in &mut full { e[3] = 255; }
            let (at, error) = pick(px, &full, &STEPS_8);
            if error < best.3 { best = (q, low, at, error); next = solve(px, &at, &STEPS_8); }
        }
        match next { Some(n) if best.3 > 0.0 => ends = n, _ => break }
    }
    best
}

/// The shapes where the two groups are closest to a straight line each.
fn shapes(px: &[Px; 16]) -> [usize; TRIES] {
    let mean = each(|c| px.iter().map(|p| p[c]).sum::<f32>() / 16.0);
    // Per pixel: 1, the 3 colors and their 6 products. The sums of the second group come from them, and the ones of the
    // first group are what is left.
    let parts: [[f32; 10]; 16] = px.map(|p| {
        let [r, g, b, _] = each(|c| p[c] - mean[c]);
        [1.0, r, g, b, r * r, g * g, b * b, r * g, r * b, g * b]
    });
    let mut all = [0f32; 10];
    for p in &parts { for k in 0..10 { all[k] += p[k]; } }
    let mut found = [(f32::MAX, 0); TRIES];
    for (n, mask) in SHAPES.iter().enumerate() {
        let mut second = [0f32; 10];
        for (i, p) in parts.iter().enumerate() { let on = (mask >> i & 1) as f32; for k in 0..10 { second[k] += p[k] * on; } }
        let first: [f32; 10] = std::array::from_fn(|k| all[k] - second[k]);
        let e = around(&first) + around(&second);
        if e < found[TRIES - 1].0 { found[TRIES - 1] = (e, n); found.sort_by(|a, b| a.0.total_cmp(&b.0)); }
    }
    found.map(|f| f.1)
}
/// How much a group spreads away from its best line, from its sums.
fn around(s: &[f32; 10]) -> f32 {
    let k = 1.0 / s[0];
    let (rr, gg, bb) = (s[4] - s[1] * s[1] * k, s[5] - s[2] * s[2] * k, s[6] - s[3] * s[3] * k);
    let (rg, rb, gb) = (s[7] - s[1] * s[2] * k, s[8] - s[1] * s[3] * k, s[9] - s[2] * s[3] * k);
    let mut v = if rr >= gg && rr >= bb { [rr, rg, rb] } else if gg >= bb { [rg, gg, gb] } else { [rb, gb, bb] };
    for _ in 0..2 {
        let next = [rr * v[0] + rg * v[1] + rb * v[2], rg * v[0] + gg * v[1] + gb * v[2], rb * v[0] + gb * v[1] + bb * v[2]];
        let k = 1.0 / next.iter().fold(1e-20f32, |a, x| a.max(x.abs()));
        v = next.map(|x| x * k);
    }
    let along = [rr * v[0] + rg * v[1] + rb * v[2], rg * v[0] + gg * v[1] + gb * v[2], rb * v[0] + gb * v[1] + bb * v[2]];
    let len = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    let most = if len > 0.0 { (along[0] * v[0] + along[1] * v[1] + along[2] * v[2]) / len } else { 0.0 };
    (rr + gg + bb - most).max(0.0)
}

/// 7 bits -> 8 bits.
fn wide7(v: i32) -> i32 { v << 1 | v >> 6 }
/// One channel apart from the other three: `apart` 0 = transparency, 1 to 3 = red, green or blue. 4 steps each.
fn mode5(px: &[Px; 16], apart: usize) -> Try {
    let px = px.map(|mut p| { if apart > 0 { p.swap(apart - 1, 3); } p });
    let (three, one) = (px.map(|p| [p[0], p[1], p[2], 0.0]), px.map(|p| [p[3], 0.0, 0.0, 0.0]));
    let mut colors = (f32::MAX, [[0; 4]; 2], [0u8; 16]);
    let mut ends = line(&three);
    for _ in 0..3 {
        let q: Ends = ends.map(|e| e.map(|v| (v * (127.0 / 255.0)).round() as i32));
        let (at, error) = pick(&three, &q.map(|e| e.map(wide7)), &STEPS_4);
        if error < colors.0 { colors = (error, q, at); }
        match solve(&three, &at, &STEPS_4) { Some(n) if colors.0 > 0.0 => ends = n, _ => break }
    }
    let mut alone = (f32::MAX, [[0; 4]; 2], [0u8; 16]);
    let mut ends = [f32::min, f32::max].map(|f| [one.iter().map(|p| p[0]).reduce(f).unwrap_or(0.0), 0.0, 0.0, 0.0]);
    for _ in 0..3 {
        let q: Ends = ends.map(|e| e.map(|v| v.round() as i32));
        let (at, error) = pick(&one, &q, &STEPS_4);
        if error < alone.0 { alone = (error, q, at); }
        match solve(&one, &at, &STEPS_4) { Some(n) if alone.0 > 0.0 => ends = n, _ => break }
    }
    turn(&mut colors.2, 0, &mut colors.1, 4);
    turn(&mut alone.2, 0, &mut alone.1, 4);
    Try { error: colors.0 + alone.0, bits: pack5(apart as i32, &colors.1, &colors.2, [alone.1[0][0], alone.1[1][0]], &alone.2) }
}
fn pack5(apart: i32, colors: &Ends, at: &[u8; 16], alone: [i32; 2], at_alone: &[u8; 16]) -> u128 {
    let mut b = Bits(1 << 5, 6);
    b.put(apart, 2);
    for c in 0..3 { for e in colors { b.put(e[c], 7); } }
    for v in alone { b.put(v, 8); }
    for at in [at, at_alone] { for (i, v) in at.iter().enumerate() { b.put(*v as i32, 2 - (i == 0) as u32); } }
    b.0
}

/// A single color, exact: the ends of 7 bits do not have every value, but the second step between two of them does.
fn flat(c: [u8; 4]) -> [u8; 16] {
    static ENDS: std::sync::OnceLock<[[u8; 2]; 256]> = std::sync::OnceLock::new();
    let ends = ENDS.get_or_init(|| {
        let mut out = [[0; 2]; 256];
        let mut near = [i32::MAX; 256];
        for a in 0..128 { for b in 0..128 {
            let v = ((64 - STEPS_4[1]) * wide7(a) + STEPS_4[1] * wide7(b) + 32) >> 6;
            if (a - b).abs() < near[v as usize] { (near[v as usize], out[v as usize]) = ((a - b).abs(), [a as u8, b as u8]); }
        } }
        out
    });
    let e: Ends = std::array::from_fn(|k| [0, 1, 2, 3].map(|i| if i < 3 { ends[c[i] as usize][k] as i32 } else { 0 }));
    pack5(0, &e, &[1; 16], [c[3] as i32; 2], &[0; 16]).to_le_bytes()
}

/// The pixels (RGBA) of one row of blocks of an image `w` pixels wide. `out` has its rows: 4, or fewer at the bottom edge.
pub fn open_row(blocks: &[u8], w: usize, out: &mut [u8]) {
    for (n, b) in blocks.as_chunks::<16>().0.iter().enumerate() {
        let px = decode(b).unwrap_or_default();
        for (y, row) in out.chunks_exact_mut(w * 4).enumerate() {
            for (x, p) in row.as_chunks_mut::<4>().0.iter_mut().skip(n * 4).take(4).enumerate() { *p = px[y * 4 + x]; }
        }
    }
}

/// Reads a block of the modes above. None = another mode.
pub fn decode(b: &[u8; 16]) -> Option<Pixels> {
    let all = u128::from_le_bytes(*b);
    let mode = all.trailing_zeros();
    let mut b = Bits(all, mode + 1);
    let mix = |a: i32, e: i32, w: i32| (((64 - w) * a + w * e + 32) >> 6) as u8;
    match mode {
        1 => {
            let shape = b.take(6) as usize;
            let mut e = [[0; 4]; 3];
            for c in &mut e { for v in c { *v = b.take(6); } }
            let low = [b.take(1), b.take(1)];
            let full = |c: usize, g: usize, k: usize| wide6(e[c][g * 2 + k], low[g]);
            Some(std::array::from_fn(|i| {
                let g = (SHAPES[shape] >> i & 1) as usize;
                let w = STEPS_8[b.take(3 - (i == 0 || i == ANCHORS[shape] as usize) as u32) as usize];
                std::array::from_fn(|c| if c == 3 { 255 } else { mix(full(c, g, 0), full(c, g, 1), w) })
            }))
        }
        5 => {
            let apart = b.take(2) as usize;
            let mut e = [[0; 2]; 4];
            for (c, e) in e.iter_mut().enumerate() { for v in e { *v = if c < 3 { wide7(b.take(7)) } else { b.take(8) }; } }
            let mut steps = [[0; 16]; 2];
            for s in &mut steps { for (i, v) in s.iter_mut().enumerate() { *v = STEPS_4[b.take(2 - (i == 0) as u32) as usize]; } }
            Some(std::array::from_fn(|i| {
                let mut p = std::array::from_fn(|c| mix(e[c][0], e[c][1], steps[(c == 3) as usize][i]));
                if apart > 0 { p.swap(apart - 1, 3); }
                p
            }))
        }
        6 => {
            let mut e = [[0; 2]; 4];
            for c in &mut e { for v in c { *v = b.take(7) * 2; } }
            for k in 0..2 { let low = b.take(1); for c in &mut e { c[k] += low; } }
            Some(std::array::from_fn(|i| { let w = STEPS_16[b.take(4 - (i == 0) as u32) as usize]; std::array::from_fn(|c| mix(e[c][0], e[c][1], w)) }))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers that look random and are the same every time.
    struct Dice(u32);
    impl Dice {
        fn roll(&mut self, n: u32) -> u32 { self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (self.0 >> 12) % n }
        fn color(&mut self) -> [u8; 4] { std::array::from_fn(|_| self.roll(256) as u8) }
    }
    fn error(a: &Pixels, b: &Pixels) -> i32 { a.iter().zip(b).flat_map(|(a, b)| a.iter().zip(b)).map(|(a, b)| (*a as i32 - *b as i32).pow(2)).sum() }
    /// Squared error of the block after the round trip.
    fn lost(px: &Pixels) -> i32 { error(px, &decode(&encode(px)).expect("a mode of this encoder")) }
    fn mode(px: &Pixels) -> u32 { u128::from_le_bytes(encode(px)).trailing_zeros() }

    /// The two tables agree: the saved bit is in its own group, and pixel 0 is always in the first one.
    #[test]
    fn shapes_and_anchors_agree() {
        for (s, a) in SHAPES.iter().zip(ANCHORS) { assert!(s & 1 == 0 && s >> a & 1 == 1, "{s:04x} {a}"); }
        let mut seen = SHAPES.to_vec();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), 64);
    }

    /// Every value of a single color, opaque or not, comes back exact.
    #[test]
    fn a_single_color_is_exact() {
        for v in 0..=255u8 { let c = [v, 255 - v, v / 2, v.wrapping_mul(7)]; assert_eq!(decode(&encode(&[c; 16])), Some([c; 16])); }
    }

    /// A smooth passage between two colors, opaque or not, in mode 6: nobody sees the loss. Opaque stays opaque.
    #[test]
    fn a_smooth_passage_keeps_its_colors() {
        let mut d = Dice(7);
        for n in 0..400 {
            let (mut a, mut b) = (d.color(), d.color());
            if n % 2 == 0 { (a[3], b[3]) = (255, 255); }
            let px: Pixels = std::array::from_fn(|i| std::array::from_fn(|c| (a[c] as usize * (15 - i) + b[c] as usize * i).div_ceil(15) as u8));
            assert_eq!(mode(&px), 6);
            assert!(lost(&px) <= 64 * 4, "{a:?} {b:?}: {}", lost(&px));
            if n % 2 == 0 { assert!(decode(&encode(&px)).unwrap().iter().all(|p| p[3] == 255)); }
        }
    }

    /// Two flat colors that meet along any of the 64 shapes: two groups, almost exact (1 of 255 per channel).
    #[test]
    fn two_colors_that_meet_stay_apart() {
        let mut d = Dice(3);
        for mask in SHAPES {
            let grain = |d: &mut Dice, c: [u8; 4]| [c[0] & 0xF8 | d.roll(8) as u8, c[1], c[2], 255];
            let (a, b) = (d.color(), d.color());
            let px: Pixels = std::array::from_fn(|i| if mask >> i & 1 == 1 { grain(&mut d, a) } else { grain(&mut d, b) });
            assert!(lost(&px) <= 16 * 4 * 2, "{mask:04x} {a:?} {b:?}: {}", lost(&px));
        }
    }

    /// Cut-out leaves: the transparency has nothing to do with the color. And a map with different things in each
    /// channel: one of them goes apart.
    #[test]
    fn a_channel_with_a_life_of_its_own_goes_apart() {
        let leaf: Pixels = std::array::from_fn(|i| [40 + i as u8 * 2, 90 + i as u8 * 4, 30, if (i * 7) % 16 < 8 { 0 } else { 255 }]);
        assert_eq!(mode(&leaf), 5);
        assert!(lost(&leaf) < 900, "{}", lost(&leaf));
        assert!(decode(&encode(&leaf)).unwrap().iter().zip(&leaf).all(|(a, b)| a[3] == b[3]));
        let map: Pixels = std::array::from_fn(|i| [0, if (i * 5) % 16 < 8 { 60 } else { 200 }, 10 + (i % 4) as u8 * 80, 255]);
        assert!(lost(&map) < 200, "mode {}: {}", mode(&map), lost(&map));
    }

    /// Noise is the worst that can happen: still a picture of it, and never a block this file cannot read.
    #[test]
    fn noise_still_comes_back() {
        let mut d = Dice(11);
        for n in 0..4000 {
            let range = 1 + d.roll(255);
            let base = d.color();
            let px: Pixels = std::array::from_fn(|_| { let mut p: [u8; 4] = std::array::from_fn(|c| base[c].saturating_add(d.roll(range) as u8)); if n % 3 > 0 { p[3] = 255; } p });
            let back = decode(&encode(&px)).unwrap();
            // Worse than one flat color with the mean would be a bug.
            let mean: [u8; 4] = std::array::from_fn(|c| (px.iter().map(|p| p[c] as u32).sum::<u32>() / 16) as u8);
            assert!(error(&px, &back) <= error(&px, &[mean; 16]) + 64, "{px:?}");
        }
    }
}
