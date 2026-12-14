// L2 noblocked rules engine as a no_std WebAssembly module. Same logic as ../l2.rs.
// Exports: n() new game, b(i) read cell i, c() side to move in check,
// z(0) halfmove counter, z(1) repetition count of the current position,
// m(from, to, promo) make a move: 0 illegal, 1 game goes on, 2 mate, 3 stalemate,
// 4 dead position, 5 fivefold repetition, 6 75-move rule.
// Cells: 0..127 0x88 board, 128 en passant square (8 = none), 129 side to move
// (0 White, 8 Black), 130 lost castling rights.
#![no_std]
#[panic_handler]
fn ph(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
type P = [i8; 131];
static mut S: P = [0; 131];
// Repetition history: only since the last irreversible move (at most 151 positions).
static mut H: [P; 152] = [[0; 131]; 152];
static mut Z: [i32; 3] = [0; 3]; // halfmove counter, repetition count, history length
fn v(s: &P, q: i32) -> i32 {
    unsafe { *s.get_unchecked(q as usize) as i32 }
}
fn cr(i: i32) -> i32 {
    if i as u8 % 112 < 8 { (0x10030002 >> i % 112 * 4 & 15) << i / 56 } else { 0 }
}
fn w(s: &P, j: i32, f: i32, t: i32) -> bool {
    j == f || j & 136 < 1 && v(s, j) < 1 && w(s, j + t, f, t)
}
fn h(s: &P) -> bool {
    let t = v(s, 129);
    (0..120).any(|q| v(s, q) == 2 + t && (0..120).any(|j| (v(s, j) + t - 9) >> 3 == 0 && g(s, j, q, true)))
}
fn g(s: &P, i: i32, f: i32, m: bool) -> bool {
    let (k, d, p) = (v(s, i) & 7, f - i, 20 - v(s, i) * 4);
    let t = d.signum() * (15..18).find(|x| d % x == 0).unwrap_or(1);
    match k {
        1 => (d - p).abs() == 1 && (m || v(s, f) > 0 || f == v(s, 128)) || !m && (d == p || d == 2 * p && i % 96 < 24) && w(s, i + p, f + p, p),
        4 => d * d % 765 % 128 == 68,
        2 => d == t || !m && d * d == 4 && {
            let r = f + (d * 3 >> 2);
            cr(r) & !v(s, 130) > 0 && !h(s) && l(s, i, i + t) && w(s, i + t, r, t)
        },
        _ => (k + k * 4 % t) & 1 > 0 && w(s, i + t, f, t),
    }
}
// Make the move (side to move unchanged); return true for a quiet move (no capture, not a pawn).
fn u(s: &mut P, i: i32, f: i32, p: i32) -> bool {
    let (d, m) = (f - i, i + f >> 1);
    let (iu, fu, mu) = (i as usize, f as usize, m as usize);
    unsafe {
        let o = s.as_mut_ptr();
        let k = *o.add(iu) & 7;
        let q = *o.add(fu) < 1 && k != 1;
        *o.add(130) |= (cr(i) | cr(f)) as i8;
        if k == 1 && f as i8 == *o.add(128) {
            *o.add(fu ^ 16) = 0
        }
        *o.add(fu) = if k == 1 && fu % 112 < 8 { p as i8 | *o.add(129) } else { *o.add(iu) };
        *o.add(iu) = 0;
        if k == 2 && d * d == 4 {
            let r = (m + (d * 5 >> 2)) as usize;
            *o.add(mu) = *o.add(r);
            *o.add(r) = 0
        }
        *o.add(128) = if k == 1 && d * d > 999 { m as i8 } else { 8 };
        q
    }
}
fn l(s: &P, i: i32, f: i32) -> bool {
    (i | f) & !119 == 0 && (v(s, i) - v(s, 129) - 1) >> 3 == 0 && (v(s, f) - v(s, 129) - 1) >> 3 != 0 && g(s, i, f, false) && {
        let mut n = *s;
        u(&mut n, i, f, 3);
        !h(&n)
    }
}
#[no_mangle]
pub unsafe extern "C" fn n() {
    for x in 0..8 {
        S[x] = (0x54623645 >> x * 4 & 15) as i8;
        S[x + 16] = 1;
        S[x + 96] = 9;
        S[x + 112] = S[x] + 8;
    }
    S[128] = 8;
    H[0] = S;
    Z = [0, 1, 1];
}
#[no_mangle]
pub unsafe extern "C" fn b(i: i32) -> i32 {
    v(&*&raw const S, i)
}
#[no_mangle]
pub unsafe extern "C" fn c() -> i32 {
    h(&*&raw const S) as i32
}
#[no_mangle]
pub unsafe extern "C" fn z(k: i32) -> i32 {
    Z[k as usize & 1]
}
#[no_mangle]
pub unsafe extern "C" fn m(i: i32, f: i32, p: i32) -> i32 {
    let s = &mut *&raw mut S;
    if !l(s, i, f) {
        return 0;
    }
    let q = u(s, i, f, p);
    Z[0] = if q { Z[0] + 1 } else { 0 };
    s[129] ^= 8;
    let e = v(s, 128);
    if !(0..120).any(|j| v(s, j) == 1 + v(s, 129) && l(s, j, e)) {
        s[128] = 8
    }
    // history restarts after an irreversible move
    if Z[0] == 0 {
        Z[2] = 0
    }
    H[Z[2] as usize % 152] = *s;
    Z[2] += 1;
    Z[1] = (0..Z[2] as usize).filter(|&x| (0..131).all(|y| H[x % 152][y] == s[y])).count() as i32;
    if !(0..120).any(|i| (0..120).any(|f| l(s, i, f))) {
        return if h(s) { 2 } else { 3 };
    }
    let mut o = 0;
    for i in 0..120 {
        let k = v(s, i) & 7;
        if k > 5 { o |= i % 15 % 2 + 1 } else { o += k % 2 * 5 + k / 3 * 4 }
    }
    if o < 5 && o != 3 { 4 } else if Z[1] > 4 { 5 } else if Z[0] > 149 { 6 } else { 1 }
}
