// L1 rules engine as a no_std WebAssembly module. Same logic as ../l1.rs.
// Exports: n() new game, b(i) read cell i, c() side to move in check,
// m(from, to, promo) make a move: 0 illegal, 1 game goes on, 2 mate, 3 stalemate.
// Cells: 0..119 0x88 board, 8 en passant square (8 = none), 9 side to move
// (0 White, 8 Black), 128 + square: touched-square ledger for castling.
#![no_std]
#[panic_handler]
fn ph(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
type P = [i8; 249];
static mut S: P = [0; 249];
fn v(s: &P, q: i32) -> i32 {
    unsafe { *s.get_unchecked(q as usize) as i32 }
}
fn w(s: &P, j: i32, f: i32, t: i32) -> bool {
    j == f || j & 136 < 1 && v(s, j) < 1 && w(s, j + t, f, t)
}
fn h(s: &P) -> bool {
    let t = v(s, 9);
    (0..120).any(|q| v(s, q) == 2 + t && (0..120).any(|j| (v(s, j) + t - 9) >> 3 == 0 && g(s, j, q, true)))
}
fn g(s: &P, i: i32, f: i32, m: bool) -> bool {
    let (k, d, p) = (v(s, i) & 7, f - i, 20 - v(s, i) * 4);
    let t = d.signum() * (15..18).find(|x| d % x == 0).unwrap_or(1);
    match k {
        1 => (d - p).abs() == 1 && (m || v(s, f) > 0 || f == v(s, 8)) || !m && (d == p || d == 2 * p && i % 96 < 24) && w(s, i + p, f + p, p),
        4 => d * d % 765 % 128 == 68,
        2 => d == t || !m && d * d == 4 && {
            let r = f + (d * 3 >> 2);
            v(s, i + 128) | v(s, r + 128) < 1 && !h(s) && l(s, i, i + t) && w(s, i + t, r, t)
        },
        _ => (k + k * 4 % t) & 1 > 0 && w(s, i + t, f, t),
    }
}
fn u(s: &mut P, i: i32, f: i32, p: i32) {
    let (d, m) = (f - i, i + f >> 1);
    let (i, f, m) = (i as usize, f as usize, m as usize);
    unsafe {
        let o = s.as_mut_ptr();
        let k = *o.add(i) & 7;
        *o.add(i + 128) = 1;
        *o.add(f + 128) = 1;
        if k == 1 && f as i8 == *o.add(8) {
            *o.add(f ^ 16) = 0
        }
        *o.add(f) = if k == 1 && f % 112 < 8 { p as i8 | *o.add(9) } else { *o.add(i) };
        *o.add(i) = 0;
        if k == 2 && d * d == 4 {
            let r = (m as i32 + (d * 5 >> 2)) as usize;
            *o.add(m) = *o.add(r);
            *o.add(r) = 0
        }
        *o.add(8) = if k == 1 && d * d > 999 { m as i8 } else { 8 }
    }
}
fn l(s: &P, i: i32, f: i32) -> bool {
    (i | f) & !119 == 0 && (v(s, i) - v(s, 9) - 1) >> 3 == 0 && (v(s, f) - v(s, 9) - 1) >> 3 != 0 && g(s, i, f, false) && {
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
pub unsafe extern "C" fn m(i: i32, f: i32, p: i32) -> i32 {
    let s = &mut *&raw mut S;
    if !l(s, i, f) {
        return 0;
    }
    u(s, i, f, p);
    s[9] ^= 8;
    if (0..120).any(|i| (0..120).any(|f| l(s, i, f))) { 1 } else if h(s) { 2 } else { 3 }
}
