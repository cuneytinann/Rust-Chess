
// Test harness for the golfed engines. run.sh cuts main() off l1.rs or l2.rs
// and appends this file, so the engine functions are tested unchanged.
//   probe < edge.txt          every legal move per FEN, and the board, check and end after it
//   probe perft "<FEN>" <d>   perft move count

fn put(s: &mut P, i: usize, v: i32) {
    s[i] = v;
}

fn from_fen(fen: &str) -> P {
    let f: Vec<&str> = fen.split_whitespace().collect();
    let mut s: P = [0; std::mem::size_of::<P>() / 4];
    let (mut rank, mut file) = (7, 0);
    for ch in f[0].chars() {
        match ch {
            '/' => { rank -= 1; file = 0; }
            '1'..='8' => file += ch as i32 - 48,
            _ => {
                let k = "pkqnrb".find(ch.to_ascii_lowercase()).unwrap() as i32 + 1;
                s[(rank * 16 + file) as usize] = k + if ch.is_ascii_lowercase() { 8 } else { 0 };
                file += 1;
            }
        }
    }
    s[9] = if f[1] == "b" { 8 } else { 0 };
    let has = |c| f[2].contains(c);
    if s.len() > 128 {
        // L1: every square counts as touched, except the home squares of a right still held
        for q in 0..120 { put(&mut s, 128 + q, 1); }
        for (c, king, rook) in [('K', 4, 7), ('Q', 4, 0), ('k', 116, 119), ('q', 116, 112)] {
            if has(c) { put(&mut s, 128 + king, 0); put(&mut s, 128 + rook, 0); }
        }
    } else {
        // L2: s[10] holds the rights already lost
        s[10] = 240;
        for (c, bit) in [('K', 16), ('Q', 32), ('k', 64), ('q', 128)] {
            if has(c) { s[10] &= !bit; }
        }
    }
    let e = f[3].as_bytes();
    s[8] = if f[3] == "-" { 8 } else { (e[0] - b'a') as i32 + (e[1] - b'1') as i32 * 16 };
    s
}

// The moves main() would accept: (from, to, promotion piece, promotion letter).
fn moves(s: &P) -> Vec<(i32, i32, i32, &'static str)> {
    let mut v = vec![];
    for i in 0..120 {
        for f in 0..120 {
            if l(s, i, f) {
                if s[i as usize] & 7 == 1 && f % 112 < 8 {
                    v.extend([(i, f, 3, "q"), (i, f, 4, "n"), (i, f, 5, "r"), (i, f, 6, "b")]);
                } else {
                    v.push((i, f, 3, ""));
                }
            }
        }
    }
    v
}

// The move as main() plays it.
fn play(s: &P, i: i32, f: i32, p: i32) -> P {
    let mut n = *s;
    n[10] |= c(i) | c(f);
    u(&mut n, i, f, p);
    n[9] ^= 8;
    n
}

fn perft(s: &P, d: u32) -> u64 {
    if d == 0 { return 1; }
    moves(s).iter().map(|&(i, f, p, _)| perft(&play(s, i, f, p), d - 1)).sum()
}

fn end_state(s: &P) -> String {
    let end = if !moves(s).is_empty() { "-" } else if h(s) { "mate" } else { "stalemate" };
    format!("{}:{}", h(s) as i32, end)
}

fn placement(s: &P) -> String {
    let mut o = String::new();
    for rank in (0..8).rev() {
        let mut empty = 0;
        for file in 0..8 {
            let v = s[rank * 16 + file];
            if v == 0 { empty += 1; continue; }
            if empty > 0 { o += &empty.to_string(); empty = 0; }
            o.push(b"-PKQNRB..pkqnrb"[v as usize] as char);
        }
        if empty > 0 { o += &empty.to_string(); }
        if rank > 0 { o.push('/'); }
    }
    o
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() == 4 && a[1] == "perft" {
        println!("{}", perft(&from_fen(&a[2]), a[3].parse().unwrap()));
        return;
    }
    let name = |q: i32| format!("{}{}", (b'a' + (q % 16) as u8) as char, q / 16 + 1);
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        if line.is_empty() || line.starts_with('#') { continue; }
        let s = from_fen(&line);
        let mut out = vec![end_state(&s).replacen(':', "|", 1)];
        for (i, f, p, letter) in moves(&s) {
            let n = play(&s, i, f, p);
            out.push(format!("{}{}{}:{}:{}", name(i), name(f), letter, placement(&n), end_state(&n)));
        }
        println!("{}", out.join(" "));
    }
}
