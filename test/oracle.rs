// L2 noblocked: FideLite L2 rules without the blocked-position detector.
// Readable test oracle. The golfed programs must print exactly what this prints.
//
// Board: 0x88 layout, square = rank*16 + file, White at the bottom (rank 0).
// Piece codes as in FideLite: 1 pawn, 2 king, 3 queen, 4 knight, 5 rook, 6 bishop;
// +8 for White. Side to move: t = 8 White, t = 0 Black.
//
// Usage:
//   oracle                       play: moves from stdin (e2e4, e7e8n)
//   oracle perft "<FEN>" <d>     perft move count
//   oracle random <seed> <mode>  random test game (mode bits: 1 knight shuffles, 2 stop only on mate/stalemate)
//   oracle probe < edge.txt      every legal move per FEN, and what follows it (see probe())

use std::io::BufRead;

type Board = [i32; 128];

const NONE: i32 = 8; // no en passant square (same value as FideLite)

fn on(sq: i32) -> bool {
    sq >= 0 && sq < 128 && sq & 8 == 0
}

fn at(b: &Board, sq: i32) -> i32 {
    if on(sq) { b[sq as usize] } else { -1 }
}

// FideLite's C(): castling-right bits. h1=1, a1=2, e1=3; <<2 for Black.
fn castle_bits(sq: i32) -> i32 {
    let base = match sq % 112 { 0 => 2, 4 => 3, 7 => 1, _ => 0 };
    if sq < 8 { base } else if sq >= 112 && sq < 120 { base << 2 } else { 0 }
}

const KNIGHT: [i32; 8] = [14, 18, 31, 33, -14, -18, -31, -33];
const KING: [i32; 8] = [1, 15, 16, 17, -1, -15, -16, -17];
const ROOK: [i32; 4] = [1, 16, -1, -16];
const BISHOP: [i32; 4] = [15, 17, -15, -17];

// Does a piece of colour `by` (8 or 0) attack square `sq`?
fn attacked(b: &Board, sq: i32, by: i32) -> bool {
    let pawn = 1 + by;
    let fwd = if by == 8 { -16 } else { 16 }; // an attacking pawn comes from this side
    if at(b, sq + fwd - 1) == pawn || at(b, sq + fwd + 1) == pawn {
        return true;
    }
    for &d in &KNIGHT {
        if at(b, sq + d) == 4 + by { return true; }
    }
    for &d in &KING {
        if at(b, sq + d) == 2 + by { return true; }
    }
    for (dirs, a, c) in [(&ROOK, 5, 3), (&BISHOP, 6, 3)] {
        for &d in dirs.iter() {
            let mut s = sq + d;
            while on(s) {
                let p = b[s as usize];
                if p != 0 {
                    if p == a + by || p == c + by { return true; }
                    break;
                }
                s += d;
            }
        }
    }
    false
}

fn king_sq(b: &Board, t: i32) -> i32 {
    (0..128).find(|&i| on(i) && b[i as usize] == 2 + t).unwrap()
}

fn in_check(b: &Board, t: i32) -> bool {
    attacked(b, king_sq(b, t), 8 ^ t)
}

struct Pos {
    b: Board,
    t: i32, // side to move
    e: i32, // en passant square or NONE
    c: i32, // castling rights
}

impl Pos {
    // Is the move shaped right, ignoring king safety (FideLite's G).
    fn shape_ok(&self, i: i32, f: i32) -> bool {
        let b = &self.b;
        let t = self.t;
        let kind = b[i as usize] & 7;
        let d = f - i;
        let target = b[f as usize];
        let clear = |step: i32| {
            let mut s = i + step;
            while s != f {
                if !on(s) || b[s as usize] != 0 { return false; }
                s += step;
            }
            true
        };
        match kind {
            1 => {
                let fwd = if t == 8 { 16 } else { -16 };
                if d == fwd {
                    return target == 0;
                }
                let start = if t == 8 { i >> 4 == 1 } else { i >> 4 == 6 };
                if d == 2 * fwd {
                    return start && target == 0 && b[(i + fwd) as usize] == 0;
                }
                if d == fwd - 1 || d == fwd + 1 {
                    return target != 0 || f == self.e;
                }
                false
            }
            4 => KNIGHT.contains(&d),
            2 => {
                if KING.contains(&d) {
                    return true;
                }
                if d == 2 || d == -2 {
                    let s = d / 2;
                    let rook = if s == 1 { i + 3 } else { i - 4 };
                    return self.c & castle_bits(rook) != 0
                        && !attacked(b, i, 8 ^ t)
                        && !attacked(b, i + s, 8 ^ t)
                        && {
                            let mut q = i + s;
                            let mut ok = true;
                            while q != rook {
                                if b[q as usize] != 0 { ok = false; }
                                q += s;
                            }
                            ok
                        };
                }
                false
            }
            _ => {
                let dirs: &[i32] = match kind {
                    5 => &ROOK,
                    6 => &BISHOP,
                    _ => &KING, // queen
                };
                dirs.iter().any(|&s| {
                    // is f on the ray from i in direction s?
                    let mut q = i + s;
                    while on(q) {
                        if q == f { return clear(s); }
                        q += s;
                    }
                    false
                })
            }
        }
    }

    // Make the move, return the new en passant square (FideLite's U).
    fn apply(&mut self, i: i32, f: i32, promo: i32) -> i32 {
        let t = self.t;
        let p = self.b[i as usize];
        let kind = p - t;
        let pawn = kind == 1;
        let last_rank = f < 8 || f >= 112;
        if pawn && f == self.e {
            self.b[(f ^ 16) as usize] = 0;
        }
        self.b[f as usize] = if pawn && last_rank { promo | t } else { p };
        self.b[i as usize] = 0;
        if kind == 2 && (f - i == 2 || f - i == -2) {
            let rook = if f > i { i + 3 } else { i - 4 };
            let mid = (i + f) >> 1;
            self.b[mid as usize] = self.b[rook as usize];
            self.b[rook as usize] = 0;
        }
        if pawn && (f - i == 32 || f - i == -32) { (i + f) >> 1 } else { NONE }
    }

    // FideLite's L: fully legal (own king not left in check).
    fn legal(&self, i: i32, f: i32) -> bool {
        if !on(i) || !on(f) {
            return false;
        }
        let p = self.b[i as usize];
        let q = self.b[f as usize];
        if p == 0 || p & 8 != self.t {
            return false;
        }
        if q != 0 && q & 8 == self.t {
            return false;
        }
        if !self.shape_ok(i, f) {
            return false;
        }
        let mut n = Pos { b: self.b, t: self.t, e: self.e, c: self.c };
        n.apply(i, f, 3);
        !in_check(&n.b, self.t)
    }

    fn squares() -> impl Iterator<Item = i32> {
        (0..128).filter(|&s| on(s))
    }

    fn has_move(&self) -> bool {
        Pos::squares().any(|i| Pos::squares().any(|f| self.legal(i, f)))
    }
}

fn start() -> Pos {
    let mut b = [0; 128];
    let back = [5, 4, 6, 3, 2, 6, 4, 5];
    for x in 0..8 {
        b[x] = back[x] + 8;
        b[16 + x] = 9;
        b[96 + x] = 1;
        b[112 + x] = back[x];
    }
    Pos { b, t: 8, e: NONE, c: 15 }
}

// Result code (empty string: game goes on). Same order as FideLite.
fn verdict(p: &Pos, reps: usize, n: i32) -> &'static str {
    if !p.has_move() {
        return if in_check(&p.b, p.t) { if p.t == 8 { "B#" } else { "W#" } } else { "SM" };
    }
    // Dead position, material branch only: no pawns and no mating material left.
    // o: square-colour bit for bishops (|=), queen/rook +9, knight +4 (same order as FideLite).
    let mut o = 0;
    let mut pawns = false;
    for i in Pos::squares() {
        let k = p.b[i as usize] & 7;
        if k == 6 {
            o |= (i % 15) % 2 + 1;
        } else if k > 2 {
            o += if k % 2 == 1 { 9 } else { 4 };
        } else if k == 1 {
            pawns = true;
        }
    }
    if !pawns && (o == 0 || 4 % o == 0) {
        return "DP";
    }
    if reps > 4 {
        return "5R";
    }
    if n > 149 {
        return "75";
    }
    ""
}

fn draw(p: &Pos, z: &str, n: i32, r: usize) {
    let mut s = String::from("\x1b[2J\x1b[H\n\n   ");
    s += if !z.is_empty() { z } else if in_check(&p.b, p.t) { "C!" } else { "" };
    s += &format!("   M={}   R={}\n\n   ", n, r);
    for w in Pos::squares() {
        let d = w ^ (7 << (p.t / 2));
        s.push(b"-pkqnrb..PKQNRB"[p.b[d as usize] as usize] as char);
        if w % 8 > 6 {
            s += &format!(" {}\n   ", (d >> 4) + 1);
        } else {
            s.push(' ');
        }
    }
    s += if p.t == 8 { "a b c d e f g h" } else { "h g f e d c b a" };
    println!("{}\n", s);
}

fn parse_sq(c: &[u8]) -> Option<i32> {
    let (x, y) = (c[0] as i32 - 97, c[1] as i32 - 49);
    if (0..8).contains(&x) && (0..8).contains(&y) { Some(y * 16 + x) } else { None }
}

fn play() {
    let mut p = start();
    let mut n = 0;
    let mut seen: Vec<(Board, i32, i32, i32)> = vec![(p.b, p.e, p.t, p.c)];
    let mut r = 1;
    let mut z = "";
    draw(&p, z, n, r);
    for line in std::io::stdin().lock().lines() {
        let k = line.unwrap().to_lowercase();
        let k = k.as_bytes();
        if k.len() >= 4 {
            if let (Some(i), Some(f)) = (parse_sq(&k[0..2]), parse_sq(&k[2..4])) {
                if p.legal(i, f) {
                    let quiet = p.b[f as usize] == 0 && p.b[i as usize] & 6 != 0;
                    n = if quiet { n + 1 } else { 0 };
                    p.c &= !castle_bits(i) & !castle_bits(f);
                    let promo = match k.get(4) { Some(b'r') => 5, Some(b'b') => 6, Some(b'n') => 4, _ => 3 };
                    let e = p.apply(i, f, promo);
                    p.t ^= 8;
                    p.e = e;
                    let pawn = 1 + p.t;
                    let can_ep = Pos::squares().any(|j| p.b[j as usize] == pawn && p.legal(j, e));
                    if !can_ep {
                        p.e = NONE;
                    }
                    let key = (p.b, p.e, p.t, p.c);
                    seen.push(key);
                    r = seen.iter().filter(|x| **x == key).count();
                    z = verdict(&p, r, n);
                }
            }
        }
        draw(&p, z, n, r);
        if !z.is_empty() {
            break;
        }
    }
}

// --- perft (tests only) ---

fn from_fen(fen: &str) -> Pos {
    let f: Vec<&str> = fen.split_whitespace().collect();
    let mut b = [0; 128];
    let (mut rank, mut file) = (7, 0);
    for ch in f[0].chars() {
        match ch {
            '/' => { rank -= 1; file = 0; }
            '1'..='8' => file += ch as i32 - 48,
            _ => {
                let k = "pkqnrb".find(ch.to_ascii_lowercase()).unwrap() as i32 + 1;
                b[(rank * 16 + file) as usize] = k + if ch.is_ascii_uppercase() { 8 } else { 0 };
                file += 1;
            }
        }
    }
    let t = if f[1] == "w" { 8 } else { 0 };
    let mut c = 0;
    for ch in f[2].chars() {
        c |= match ch { 'K' => 1, 'Q' => 2, 'k' => 4, 'q' => 8, _ => 0 };
    }
    let e = if f[3] == "-" { NONE } else { parse_sq(f[3].as_bytes()).unwrap() };
    Pos { b, t, e, c }
}

fn perft(p: &Pos, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    let mut total = 0;
    for i in Pos::squares() {
        for f in Pos::squares() {
            if !p.legal(i, f) {
                continue;
            }
            let promos: &[i32] =
                if p.b[i as usize] & 7 == 1 && (f < 8 || f >= 112) { &[3, 4, 5, 6] } else { &[3] };
            for &pr in promos {
                let mut q = Pos { b: p.b, t: p.t, e: p.e, c: p.c };
                q.c &= !castle_bits(i) & !castle_bits(f);
                q.e = q.apply(i, f, pr);
                q.t ^= 8;
                total += perft(&q, depth - 1);
            }
        }
    }
    total
}

// --- probe (tests only): every legal move, and the board, check and end after it ---
// One line per FEN: "check|end" for the position, then "move:board:check:end" per legal move.
// Same format as probe.rs, so the outputs can be compared byte for byte.

fn placement(b: &Board) -> String {
    let mut o = String::new();
    for rank in (0..8).rev() {
        let mut empty = 0;
        for file in 0..8 {
            let v = b[rank * 16 + file];
            if v == 0 {
                empty += 1;
                continue;
            }
            if empty > 0 {
                o += &empty.to_string();
                empty = 0;
            }
            o.push(b"-pkqnrb..PKQNRB"[v as usize] as char);
        }
        if empty > 0 { o += &empty.to_string(); }
        if rank > 0 { o.push('/'); }
    }
    o
}

fn end_state(p: &Pos) -> String {
    let check = in_check(&p.b, p.t);
    let end = if p.has_move() { "-" } else if check { "mate" } else { "stalemate" };
    format!("{}:{}", check as i32, end)
}

fn probe() {
    let name = |s: i32| format!("{}{}", (b'a' + (s & 7) as u8) as char, (s >> 4) + 1);
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let p = from_fen(&line);
        let mut out = vec![end_state(&p).replacen(':', "|", 1)];
        for i in Pos::squares() {
            for f in Pos::squares() {
                if !p.legal(i, f) {
                    continue;
                }
                let promos: &[(i32, &str)] = if p.b[i as usize] & 7 == 1 && (f < 8 || f >= 112) {
                    &[(3, "q"), (4, "n"), (5, "r"), (6, "b")]
                } else {
                    &[(3, "")]
                };
                for &(pr, letter) in promos {
                    let mut q = Pos { b: p.b, t: p.t, e: p.e, c: p.c };
                    q.c &= !castle_bits(i) & !castle_bits(f);
                    q.e = q.apply(i, f, pr);
                    q.t ^= 8;
                    out.push(format!("{}{}{}:{}:{}", name(i), name(f), letter, placement(&q.b), end_state(&q)));
                }
            }
        }
        println!("{}", out.join(" "));
    }
}

// Random game generator (tests only): prints moves as text, one per line.
// Illegal moves and random promotion letters are mixed in.
// mode 1: likes knight moves back and forth, to force repetitions.
fn random_game(seed: u64, mode: u32) {
    let mut x = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1;
    let mut rnd = move |m: u64| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x % m
    };
    let name = |s: i32| format!("{}{}", (b'a' + (s & 7) as u8) as char, (s >> 4) + 1);
    let mut p = start();
    let mut n = 0;
    let mut seen = vec![(p.b, p.e, p.t, p.c)];
    for _ in 0..1200 {
        let mut moves = vec![];
        for i in Pos::squares() {
            for f in Pos::squares() {
                if p.legal(i, f) {
                    moves.push((i, f));
                }
            }
        }
        if moves.is_empty() {
            break;
        }
        if rnd(10) == 0 {
            let a = (rnd(8) as i32) * 16 + rnd(8) as i32;
            let b = (rnd(8) as i32) * 16 + rnd(8) as i32;
            if !p.legal(a, b) {
                println!("{}{}", name(a), name(b)); // illegal: must be ignored
            }
        }
        let knights: Vec<_> = moves.iter().copied().filter(|&(i, _)| p.b[i as usize] & 7 == 4).collect();
        let (i, f) = if mode & 1 == 1 && !knights.is_empty() && rnd(4) > 0 {
            knights[rnd(knights.len() as u64) as usize]
        } else {
            moves[rnd(moves.len() as u64) as usize]
        };
        let suffix = ["", "q", "r", "b", "n", "x"][rnd(6) as usize];
        println!("{}{}{}", name(i), name(f), suffix);
        // advance the same state
        let quiet = p.b[f as usize] == 0 && p.b[i as usize] & 6 != 0;
        n = if quiet { n + 1 } else { 0 };
        p.c &= !castle_bits(i) & !castle_bits(f);
        let promo = match suffix { "r" => 5, "b" => 6, "n" => 4, _ => 3 };
        let e = p.apply(i, f, promo);
        p.t ^= 8;
        p.e = e;
        let pawn = 1 + p.t;
        if !Pos::squares().any(|j| p.b[j as usize] == pawn && p.legal(j, e)) {
            p.e = NONE;
        }
        let key = (p.b, p.e, p.t, p.c);
        seen.push(key);
        let r = seen.iter().filter(|k| **k == key).count();
        let v = verdict(&p, r, n);
        // mode 2: stop only on mate/stalemate (for L1 tests)
        if !v.is_empty() && (mode & 2 == 0 || v == "SM" || v.ends_with('#')) {
            break;
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() == 4 && a[1] == "perft" {
        println!("{}", perft(&from_fen(&a[2]), a[3].parse().unwrap()));
    } else if a.len() == 4 && a[1] == "random" {
        random_game(a[2].parse().unwrap(), a[3].parse().unwrap());
    } else if a.len() == 2 && a[1] == "probe" {
        probe();
    } else {
        play();
    }
}
