# rust-golfstack-trying

**Chess with the full rules of movement in golfed Rust: FideLite L1 in 1797 bytes of source, L2 in 2217.**
Every move FIDE allows, no move it forbids, and the same screen, byte for byte, as the FideLite JavaScript arbiter.

Golfed means written for the fewest bytes, not for reading. Golfstack: the behaviour is pinned by a reference program, only the size may move, and every step is measured in bytes.

| Version | Rules | Rust source | WebAssembly engine |
|---|---|---|---|
| **L1** | all moves, check, castling, en passant, promotion to any piece, mate, stalemate | **1797 B** `l1.rs` | **1490 B** `wasm/l1.wasm` |
| **L2** (noblocked) | L1 + fivefold repetition, 75-move rule, dead position by material | **2217 B** `l2.rs` | **2151 B** `wasm/l2.wasm` |

What the columns mean:
- **Rust source:** the whole program. It reads moves from stdin, draws the board and ends the game. This is the number the project is about: raw bytes, as `wc -c` counts them.
- **WebAssembly engine:** only the rules, compiled from `wasm/l1.rs` and `wasm/l2.rs` (written out, not golfed). No input and no drawing: `wasm/shell.cjs` does that and is not counted. The two columns measure different things, so don't compare them with each other.

The rule set is [FideLite](https://fidelite.art) ([GitHub](https://github.com/cuneytinann/FideLite)): chess rules in levels, each with a JavaScript arbiter. L2 here is FideLite L2 without its blocked-position detector, called "noblocked" below.

**Quick start:**
```
rustc -O l2.rs
./l2
```
then type `e2e4` and press Enter. On Windows the program is `l2.exe`; the screen uses ANSI escape codes, which Windows Terminal supports.
Plain `rustc`, no Cargo, no dependencies. Needs Rust 1.65 or newer (`let ... else`); tested with 1.97.0 in editions 2015 (the default), 2021 and 2024. One warning is expected in every edition (`L` is not snake case).

## What you see

```

   B#   M=1   R=1

   r n b - k b n r 8
   p p p p - p p p 7
   - - - - - - - - 6
   - - - - p - - - 5
   - - - - - - P q 4
   - - - - - P - - 3
   P P P P P - - P 2
   R N B Q K B N R 1
   a b c d e f g h
```
(L2 after `f2f3 e7e5 g2g4 d8h4`.)

- The screen is cleared and the board drawn again after every line, from the side of the player to move: it turns around when Black is to move.
- `PKQNRB` White, `pkqnrb` Black, `-` empty square.
- Top line: `C!` when the player to move is in check. L2 also shows `M=`, halfmoves since the last capture or pawn move, and `R=`, how many times the current position has occurred.
- Input: `e2e4`; promotion `e7e8n` (`r`, `b`, `n`; queen if no letter or any other letter); upper case works too. An illegal or unreadable line is ignored and the board is drawn again.
- The game ends with a code in the top line, and the program exits:

| Code | Meaning | L1 | L2 |
|---|---|---|---|
| `W#` | White checkmated Black | ✓ | ✓ |
| `B#` | Black checkmated White | ✓ | ✓ |
| `SM` | stalemate | ✓ | ✓ |
| `DP` | dead position: no pawns, and what is left can't mate (kings only, one knight, or bishops all on one square colour) | – | ✓ |
| `5R` | the same position for the fifth time | – | ✓ |
| `75` | 75 moves by each side (150 halfmoves) without a capture or pawn move | – | ✓ |

The order of the checks is FideLite's: mate and stalemate first, then `DP`, `5R`, `75`.
In L2 "the same position" follows FIDE: same pieces, same player to move, same castling rights, and an en passant square counts only if an en passant capture is really legal.

L1 has no counter and no repetition. For castling it keeps a ledger of touched squares: once anything moves from or to the king's or a rook's starting square, castling on that side is gone. That is the FIDE rule, also when a rook is captured at home.

## Verification

`test/run.sh [games]` needs `rustc` and `node`. It builds `l1.rs`, `l2.rs` and `test/oracle.rs`, and two test builds in which `main()` of `l1.rs` and `l2.rs` is replaced by `test/probe.rs` (the engine functions stay unchanged). The committed `.wasm` files are used as they are.

The judges:
- `test/ref/L1_nonbrowser.cjs`: FideLite L1, terminal build, unchanged.
- `test/ref/L2_noblocked.cjs`: FideLite L2, terminal build, with the blocked-position detector removed and the dead-position test cut down to the material part. Made for these tests; not part of FideLite.
- `test/oracle.rs`: a readable L2 implementation. It judges perft and the edge positions, and plays the random games.

The checks:
1. **perft** on the six [chessprogramming.org](https://www.chessprogramming.org/Perft_Results) test positions, with three move generators: `oracle.rs` and the functions of `l1.rs` and `l2.rs`.
2. **Edge positions:** `test/edge.txt`, 284 positions in 29 groups: en passant pinned, as the only move, answering a check, giving check, double check, mate or stalemate; promotion to each piece giving mate or stalemate, and to queen, knight or bishop giving double check; castling through, into or out of check, legal with b1 or the rook attacked, giving check, mate or stalemate; double check; mate; stalemate. For every legal move, the board, check, mate and stalemate after it must be the same as `oracle.rs` gives. The positions were also checked against python-chess when the file was made.
3. **Random games:** `oracle` plays random games with illegal moves and random promotion letters mixed in. Every screen of `l1`, `l2`, `l1.wasm` and `l2.wasm` must equal the reference's, byte for byte.
4. **Targeted games:** `test/sequences.txt`, 23 games: castling after a rook moved, with a piece in the way, after a rook was captured, on both sides; en passant then underpromotion; a king walking from f8 to h8 and from f1 to h1; fivefold repetition; fool's mate; garbage input; castling and en passant giving check; en passant giving double check; promotion to each piece giving mate; promotion giving double check and stalemate; promotion letters in upper case, missing or unknown.

Last run, `test/run.sh 300`:

| Check | Result |
|---|---|
| perft, 6 positions (depths 3 to 5), 3 move generators | 6/6 |
| edge positions | 284/284 for `l1.rs` and `l2.rs` |
| L2, random games | 300/300 for `l2` and `l2.wasm`. Endings: DP 195, B# 33, SM 27, 75 27, W# 18 |
| L2, random games with knight shuffles | 150/150 for both. Endings: DP 91, SM 19, 75 16, B# 12, W# 12 |
| L1, random games until mate or stalemate | 300/300 for `l1` and `l1.wasm`. Endings: B# 33, SM 28, W# 18, cut at 1200 plies 221 |
| targeted games | 23/23 |

Random play almost never repeats a position five times, so `5R` comes from the targeted games; the `R=` count itself is compared on every screen of every L2 game.

`oracle.rs` (17 KB) is a test tool, not a readable edition of the golfed code: it stores the state differently and adds perft, FEN, the probe and the random game generator.

## Reading the golfed code

There is no expanded version; this map is meant to do that job.

**The whole position is one array.** In L2, `type P=[i32;120]` is a 0x88 board, square = rank * 16 + file, a1 = 0, h8 = 119. The cells right of the board hold the state:

| Cell | L1 | L2 |
|---|---|---|
| `s[8]` | en passant square (8 = none) | same |
| `s[9]` | player to move: 0 White, 8 Black | same |
| `s[10]` | – | castling rights lost so far (bits 4 to 7) |
| `s[128 + square]` | touched-square ledger (L1 uses `[i32;249]`) | – |

Because the position is a `Copy` array, a trial move is `let mut n=*s` and repetition is `v.iter().filter(|x|**x==s).count()` over a `Vec` of past positions.

Piece codes: 1 pawn, 2 king, 3 queen, 4 knight, 5 rook, 6 bishop; Black adds 8. The screen alphabet is `b"-PKQNRB..pkqnrb"[code]`.

**Functions:**

| fn | Job |
|---|---|
| `c(i)` | castling-right bits lost when square `i` is touched (L2 only) |
| `w(s,j,f,t)` | every square from `j` up to `f`, step `t`, is empty (recursive) |
| `h(s)` | the player to move is in check |
| `g(s,i,f,m)` | the piece on `i` may go to `f`, king safety aside; `m>0` asks for attacks only (pawns capture, kings don't castle) |
| `u(s,i,f,p)` | make the move, `p` = promotion piece; in L2 it returns true for a quiet move, for the 75-move counter |
| `l(s,i,f)` | fully legal: own piece on `i`, not own piece on `f`, `g` allows it, own king not in check afterwards |
| `main` | set up, draw, read a line, play it, decide the result |

**Formulas** (most were found by brute-force search over all square differences):

| Expression | What it does |
|---|---|
| `d*d%765%128==68` | knight move: true exactly for d = ±14, ±18, ±31, ±33 |
| `d.signum()*(15..18).find(\|x\|d%x==0).unwrap_or(1)` | direction of a move: 15 or 17 diagonal, 16 along a file, 1 along a rank |
| `(k+k*4%t)&1>0` | can piece `k` slide in direction `t` (queen 3, rook 5, bishop 6) |
| `20-b(i)*4` | pawn step: +16 for White (code 1), -16 for Black (code 9) |
| `i%96<24` | pawn on its starting rank (2 for White, 7 for Black) |
| `f%112<8` | promotion rank |
| `(p-s[9]-1)>>3==0` | piece `p` belongs to the player to move; an empty square fails |
| `(i\|f)&!119==0` | both squares are on the board |
| `0x54623645>>x*4&15` | back rank R N B Q K B N R, one hex digit per file |
| `0x10030002>>i%112*4&15` | castling bits per file: a 2, e 3, h 1; shifted for colour |
| `f+(d*3>>2)`, `m+(d*5>>2)` | the rook's square for castling, and where `u` takes the rook from |
| `k[j]+k[j+1]*16-881` | typed square to number: `'a' + '1'*16` is 881, so `a1` is 0 |
| `w+(w&56)^7<<4-s[9]/2` | screen cell to square, turned around for Black |
| `k%2*5+k/3*4`, bishops `o\|=i%15%2+1` | dead-position score; dead when `o<5&&o!=3` |

**Rust golf tricks used:**
- do-while: `while{draw;z==""}{read and play}`.
- `let Some(Ok(k))=L.next()else{break};` ends cleanly at the end of input.
- Real newline and ESC bytes inside string literals, one byte each instead of `\n` and `\x1b`. That is why `.gitattributes` keeps the `.rs` files byte-exact on every OS.
- In Rust `&` binds tighter than `==` and `<` (not so in C), so `j&136<1` needs no parentheses.
- `i as u8%112` folds negative squares into range instead of a bounds check.
- `+"qqqq"` pads every input line: indexing can't panic, and no promotion letter means queen.
- `s.iter().zip(0..)` gives `i32` square numbers without casts; the closure `|q:i32|s[q as usize]` hides the rest.
- Inline format arguments: `{n}`.
- `n=(n+1)*u(...)as i32`: the quiet-move bool resets the counter by multiplying.

**Tried and dropped:**

| Idea | Result |
|---|---|
| Black as negative piece codes | +33 B, measured: emptiness tests become `==0` and `!=0` |
| letters as board cells | +194 B in FideLite's JavaScript; not repeated in Rust |
| 10x12 mailbox instead of 0x88 | about +115 B, estimated. The formulas were found (knight `d*d%257%40==24`, slider `k>>t*t/7%2&1`), the program was not written |
| L1 castling ledger as a flag bit in the piece codes | about -4 B, estimated; not done yet |

**Size before speed.** After every move the program tries all 120 x 120 square pairs to see whether a legal move is left, and each check test scans the board again. Slow in principle; instant for two people at one keyboard.

**A bug found on the way.** L1 used a 248-cell array at first. A king walking from f8 to h8 (an ordinary king move) was also tried as castling, the castling test read cell 248, and the program panicked. The array has 249 cells now, at the same byte count, and the `king-to-h8-from-f8` game keeps it fixed.

## The WebAssembly engines

`wasm/l1.rs` and `wasm/l2.rs` hold the same logic as the golfed programs, written out as `#![no_std]` libraries. Reads go through `get_unchecked` and writes through raw pointers, so bounds checks and their panic code are left out. The L2 engine keeps its repetition history in a fixed buffer, only since the last capture or pawn move (at most 151 positions).

| Export | L1 | L2 |
|---|---|---|
| `n()` | new game | new game |
| `b(i)` | read cell `i`: board 0 to 119, player to move at 9 | same, player to move at 129 |
| `c()` | 1 if the player to move is in check | same |
| `z(k)` | – | `z(0)` halfmove counter, `z(1)` repetition count |
| `m(from,to,promo)` | 0 illegal, 1 game goes on, 2 mate, 3 stalemate | also 4 dead position, 5 fivefold, 6 75-move rule |

Squares are 0x88 numbers (rank * 16 + file): `e2` is 20, `e4` is 52. Promotion: 3 queen, 4 knight, 5 rook, 6 bishop. Board cells use the piece codes above, Black + 8.

```js
const x = (await WebAssembly.instantiate(bytes)).instance.exports;
x.n();
x.m(20, 52, 3); // e2e4, returns 1
```

Play in a terminal: `node wasm/shell.cjs wasm/l2.wasm`.
Build: `rustup target add wasm32-unknown-unknown`, then `wasm/build.sh`.

**About the wasm sizes.** They were measured with rustc 1.97.0 and a `core` library built from the 1.97.0 sources (`RUSTC_BOOTSTRAP=1 SYSROOT=<dir> wasm/build.sh`). The official prebuilt target may give slightly different numbers. No `wasm-opt` pass was used.

**Why the source is the main number.** Nothing in the `.wasm` bytes says they came from Rust (symbols and the producers section are stripped), and the same engine could be compiled from C or Zig. The claim lives in the `.rs` files.

## Logo

`logo.html` is the logo in 173 bytes of HTML: a toothed ring around an R, a homage to the Rust logo, drawn from scratch.

Rust and the Rust logo are trademarks of the Rust Foundation. This project is not affiliated with or endorsed by the Rust Project or the Rust Foundation.

## License

MIT (see `LICENSE`). The files in `test/ref/` come from FideLite (MIT).

---

# Türkçe

**Tüm hareket kurallarıyla satranç, golflenmiş Rust ile: FideLite L1 1797 bayt kaynak, L2 2217 bayt.**
FIDE'nin izin verdiği her hamle var, yasakladığı hiçbiri yok; ekran, FideLite JavaScript hakemininkiyle bayt bayt aynı.

Golflenmiş: okunmak için değil, en az bayt için yazılmış. Golfstack: davranışı bir referans program sabitler, yalnız boyut değişir, her adım bayt olarak ölçülür.

| Sürüm | Kurallar | Rust kaynağı | WebAssembly motoru |
|---|---|---|---|
| **L1** | bütün hamleler, şah, rok, geçerken alma, her taşa terfi, mat, pat | **1797 B** `l1.rs` | **1490 B** `wasm/l1.wasm` |
| **L2** (noblocked) | L1 + beşli tekrar, 75 hamle kuralı, malzemeye göre ölü pozisyon | **2217 B** `l2.rs` | **2151 B** `wasm/l2.wasm` |

Sütunlar:
- **Rust kaynağı:** programın tamamı. Hamleleri stdin'den okur, tahtayı çizer, oyunu bitirir. Projenin asıl ölçüsü bu: `wc -c`'nin saydığı ham bayt.
- **WebAssembly motoru:** yalnız kurallar; `wasm/l1.rs` ve `wasm/l2.rs`'ten derlenir (açık yazılmış, golflenmemiş). Girdi ve çizim yok: onları `wasm/shell.cjs` yapar ve sayılmaz. İki sütun farklı şeyleri ölçer, birbiriyle kıyaslanmamalı.

Kural seti [FideLite](https://fidelite.art) ([GitHub](https://github.com/cuneytinann/FideLite)): seviyelere ayrılmış satranç kuralları, her seviyenin bir JavaScript hakemi var. Buradaki L2, FideLite L2'nin kilitli pozisyon dedektörü olmayan hâli; aşağıda "noblocked" deniyor.

**Hızlı başlangıç:**
```
rustc -O l2.rs
./l2
```
sonra `e2e4` yazıp Enter. Windows'ta program `l2.exe`; ekran ANSI kaçış kodları kullanır, Windows Terminal bunları destekler.
Düz `rustc`; Cargo yok, bağımlılık yok. Rust 1.65 ya da üstü gerekir (`let ... else`); 1.97.0 ile 2015 (varsayılan), 2021 ve 2024 sürümlerinde denendi. Her sürümde bir uyarı beklenir (`L` snake case değil).

## Ekranda ne var

(Yukarıdaki örnek: L2, `f2f3 e7e5 g2g4 d8h4` sonrası.)

- Her satırdan sonra ekran temizlenir ve tahta, sırası gelen oyuncunun tarafından yeniden çizilir: sıra Siyah'tayken tahta döner.
- `PKQNRB` Beyaz, `pkqnrb` Siyah, `-` boş kare.
- Üst satır: sırası gelen oyuncu şahtaysa `C!`. L2 ayrıca `M=` (son taş alma ya da piyon hamlesinden beri yarım hamle) ve `R=` (bu konumun kaçıncı kez oluştuğu) gösterir.
- Girdi: `e2e4`; terfi `e7e8n` (`r`, `b`, `n`; harf yoksa ya da başka bir harfse vezir); büyük harf de olur. Yasa dışı ya da okunamayan satır yok sayılır, tahta yeniden çizilir.
- Oyun üst satırda bir kodla biter ve program kapanır:

| Kod | Anlamı | L1 | L2 |
|---|---|---|---|
| `W#` | Beyaz mat etti | ✓ | ✓ |
| `B#` | Siyah mat etti | ✓ | ✓ |
| `SM` | pat | ✓ | ✓ |
| `DP` | ölü pozisyon: piyon yok ve kalanlar mat edemez (yalnız şahlar, tek at ya da hepsi aynı renk karede filler) | – | ✓ |
| `5R` | aynı konum beşinci kez | – | ✓ |
| `75` | taş alınmadan ve piyon oynamadan iki taraf da 75 hamle (150 yarım hamle) | – | ✓ |

Denetim sırası FideLite'ınki: önce mat ve pat, sonra `DP`, `5R`, `75`.
L2'de "aynı konum" FIDE'ye göre: aynı taşlar, aynı sıra, aynı rok hakları; geçerken alma karesi yalnız geçerken alma gerçekten yasalsa sayılır.

L1'de sayaç ve tekrar yok. Rok için dokunulan kareleri bir defterde tutar: şahın ya da bir kalenin başlangıç karesinden ya da karesine herhangi bir taş hareket edince o taraftaki rok gider. FIDE kuralı bu; kale yerinde alındığında da.

## Doğrulama

`test/run.sh [oyun sayısı]` için `rustc` ve `node` gerekir. `l1.rs`, `l2.rs` ve `test/oracle.rs`'i derler; ayrıca `l1.rs` ile `l2.rs`'in `main()`'inin yerine `test/probe.rs` konmuş iki test derlemesi yapar (motor fonksiyonları değişmez). Depodaki `.wasm` dosyaları olduğu gibi kullanılır.

Hakemler:
- `test/ref/L1_nonbrowser.cjs`: FideLite L1, terminal sürümü, değiştirilmeden.
- `test/ref/L2_noblocked.cjs`: FideLite L2, terminal sürümü; kilitli pozisyon dedektörü çıkarılmış, ölü pozisyon denetimi malzeme kısmına indirilmiş. Bu testler için yapıldı; FideLite'ın parçası değil.
- `test/oracle.rs`: L2'nin okunabilir bir uygulaması. perft'i ve uç konumları denetler, rastgele oyunları oynar.

Denetimler:
1. **perft:** altı [chessprogramming.org](https://www.chessprogramming.org/Perft_Results) test konumunda üç hamle üreteciyle: `oracle.rs` ve `l1.rs` ile `l2.rs`'in fonksiyonları.
2. **Uç konumlar:** `test/edge.txt`, 29 grupta 284 konum: bağlı, tek hamle olan, şahı karşılayan, şah, çifte şah, mat ya da pat veren geçerken alma; her taşa mat ya da pat veren terfi, vezire, ata ya da file çifte şah veren terfi; şahtan, şahın içinden ya da şaha giren rok, b1 ya da kale saldırı altındayken yasal rok, şah, mat ya da pat veren rok; çifte şah; mat; pat. Her yasal hamleden sonraki tahta, şah, mat ve pat `oracle.rs`'inkiyle aynı olmalı. Konumlar dosya hazırlanırken python-chess'le de denetlendi.
3. **Rastgele oyunlar:** `oracle`, araya yasa dışı hamleler ve rastgele terfi harfleri katarak rastgele oyunlar oynar. `l1`, `l2`, `l1.wasm` ve `l2.wasm`'ın her ekranı referansınkiyle bayt bayt aynı olmalı.
4. **Hedefli oyunlar:** `test/sequences.txt`, 23 oyun: kale oynadıktan sonra, arada taş varken, kale alındıktan sonra ve iki yana rok; geçerken alma sonra alt terfi; şahın f8'den h8'e ve f1'den h1'e yürümesi; beşli tekrar; aptal matı; anlamsız girdi; şah veren rok ve geçerken alma; çifte şah veren geçerken alma; her taşa mat veren terfi; çifte şah ve pat veren terfi; büyük harfli, eksik ya da bilinmeyen terfi harfi.

Son koşu, `test/run.sh 300`:

| Denetim | Sonuç |
|---|---|
| perft, 6 konum (derinlik 3–5), 3 hamle üreteci | 6/6 |
| uç konumlar | `l1.rs` ve `l2.rs` için 284/284 |
| L2, rastgele oyunlar | `l2` ve `l2.wasm` için 300/300. Bitişler: DP 195, B# 33, SM 27, 75 27, W# 18 |
| L2, at gidip gelmeli rastgele oyunlar | ikisi için 150/150. Bitişler: DP 91, SM 19, 75 16, B# 12, W# 12 |
| L1, mat ya da pata kadar rastgele oyunlar | `l1` ve `l1.wasm` için 300/300. Bitişler: B# 33, SM 28, W# 18, 1200 yarım hamlede kesilen 221 |
| hedefli oyunlar | 23/23 |

Rastgele oyunda bir konum neredeyse hiç beş kez tekrarlanmaz; `5R` hedefli oyunlardan gelir. `R=` sayısı ise her L2 oyununun her ekranında karşılaştırılır.

`oracle.rs` (17 KB) bir test aracı, golflenmiş kodun okunabilir sürümü değil: durumu farklı tutar; perft, FEN, probe ve rastgele oyun üreteci ekler.

## Golflenmiş kodu okumak

Açılmış bir sürüm yok; bu harita onun işini görsün diye.

**Bütün konum tek bir dizi.** L2'de `type P=[i32;120]` 0x88 tahta: kare = sıra * 16 + sütun, a1 = 0, h8 = 119. Tahtanın sağındaki hücreler durumu tutar:

| Hücre | L1 | L2 |
|---|---|---|
| `s[8]` | geçerken alma karesi (8 = yok) | aynı |
| `s[9]` | sıra: 0 Beyaz, 8 Siyah | aynı |
| `s[10]` | – | şimdiye kadar kaybedilen rok hakları (bit 4–7) |
| `s[128 + kare]` | dokunulan kareler defteri (L1 `[i32;249]` kullanır) | – |

Konum `Copy` bir dizi olduğu için deneme hamlesi `let mut n=*s`, tekrar sayısı da geçmiş konumların `Vec`'i üzerinde `v.iter().filter(|x|**x==s).count()`.

Taş kodları: 1 piyon, 2 şah, 3 vezir, 4 at, 5 kale, 6 fil; Siyah'a 8 eklenir. Ekran alfabesi `b"-PKQNRB..pkqnrb"[kod]`.

**Fonksiyonlar:**

| fn | İşi |
|---|---|
| `c(i)` | `i` karesine dokunulunca kaybedilen rok hakkı bitleri (yalnız L2) |
| `w(s,j,f,t)` | `j`'den `f`'ye `t` adımla bütün kareler boş (özyinelemeli) |
| `h(s)` | sırası gelen oyuncu şahta |
| `g(s,i,f,m)` | `i`'deki taş `f`'ye gidebilir, şahın güvenliği hariç; `m>0` yalnız saldırıyı sorar (piyon çapraz alır, şah rok yapmaz) |
| `u(s,i,f,p)` | hamleyi yap, `p` = terfi taşı; L2'de 75 hamle sayacı için sessiz hamlede true döner |
| `l(s,i,f)` | tam yasal: `i`'de kendi taşı, `f`'de kendi taşı yok, `g` izin veriyor, sonrasında kendi şahı şahta değil |
| `main` | kur, çiz, satır oku, oyna, sonucu belirle |

**Formüller** (çoğu bütün kare farkları üzerinde kaba kuvvet aramayla bulundu):

| İfade | Ne yapar |
|---|---|
| `d*d%765%128==68` | at hamlesi: yalnız d = ±14, ±18, ±31, ±33 için doğru |
| `d.signum()*(15..18).find(\|x\|d%x==0).unwrap_or(1)` | hamlenin yönü: 15 ya da 17 çapraz, 16 sütun boyunca, 1 sıra boyunca |
| `(k+k*4%t)&1>0` | `k` taşı `t` yönünde kayabilir mi (vezir 3, kale 5, fil 6) |
| `20-b(i)*4` | piyon adımı: Beyaz (kod 1) için +16, Siyah (kod 9) için -16 |
| `i%96<24` | piyon başlangıç sırasında (Beyaz 2, Siyah 7) |
| `f%112<8` | terfi sırası |
| `(p-s[9]-1)>>3==0` | `p` taşı sırası gelen oyuncunun; boş kare tutmaz |
| `(i\|f)&!119==0` | iki kare de tahtada |
| `0x54623645>>x*4&15` | arka sıra R N B Q K B N R, sütun başına bir onaltılık hane |
| `0x10030002>>i%112*4&15` | sütun başına rok bitleri: a 2, e 3, h 1; renge göre kaydırılır |
| `f+(d*3>>2)`, `m+(d*5>>2)` | rokta kalenin karesi ve `u`'nun kaleyi aldığı kare |
| `k[j]+k[j+1]*16-881` | yazılan kareyi sayıya çevirir: `'a' + '1'*16` 881'dir, böylece `a1` 0 olur |
| `w+(w&56)^7<<4-s[9]/2` | ekran hücresinden kareye, Siyah için ters |
| `k%2*5+k/3*4`, filler `o\|=i%15%2+1` | ölü pozisyon puanı; `o<5&&o!=3` ise ölü |

**Kullanılan Rust golf hileleri:**
- do-while: `while{çiz;z==""}{oku ve oyna}`.
- `let Some(Ok(k))=L.next()else{break};` girdi bitince temiz çıkar.
- Dize içinde gerçek satır sonu ve ESC baytı: `\n` ve `\x1b` yerine birer bayt. `.gitattributes` bu yüzden `.rs` dosyalarını her işletim sisteminde bayt bayt korur.
- Rust'ta `&`, `==` ve `<`'den sıkı bağlanır (C'de öyle değil); `j&136<1` paranteze gerek duymaz.
- `i as u8%112` sınır denetimi yerine negatif kareleri aralığa katlar.
- `+"qqqq"` her girdi satırını doldurur: dizinleme panik yapamaz, terfi harfi yoksa vezir olur.
- `s.iter().zip(0..)` dönüşüm yapmadan `i32` kare numaraları verir; `|q:i32|s[q as usize]` kapanışı gerisini gizler.
- Satır içi biçim argümanları: `{n}`.
- `n=(n+1)*u(...)as i32`: sessiz hamle bool'u sayacı çarparak sıfırlar.

**Denenip bırakılanlar:**

| Fikir | Sonuç |
|---|---|
| Siyah için negatif taş kodları | +33 B, ölçüldü: boşluk denetimleri `==0` ve `!=0` olur |
| tahta hücresinde harf | FideLite'ın JavaScript'inde +194 B; Rust'ta denenmedi |
| 0x88 yerine 10x12 posta kutusu | yaklaşık +115 B, tahmin. Formüller bulundu (at `d*d%257%40==24`, kayan taş `k>>t*t/7%2&1`), program yazılmadı |
| L1 rok defterini taş kodlarında bir bit olarak tutmak | yaklaşık -4 B, tahmin; henüz yapılmadı |

**Önce boyut, sonra hız.** Her hamleden sonra program, yasal hamle kaldı mı diye 120 x 120 kare çiftinin hepsini dener ve her şah denetimi tahtayı yeniden tarar. İlke olarak yavaş; tek klavyede iki kişi için anında.

**Yolda bulunan bir hata.** L1 önce 248 hücrelik dizi kullanıyordu. f8'den h8'e yürüyen şah (sıradan bir şah hamlesi) rok olarak da deneniyor, rok denetimi 248. hücreyi okuyor ve program panik yapıyordu. Dizi şimdi aynı bayt sayısıyla 249 hücre; `king-to-h8-from-f8` oyunu bunu sabit tutuyor.

## WebAssembly motorları

`wasm/l1.rs` ve `wasm/l2.rs`, golflenmiş programlarla aynı mantığı `#![no_std]` kütüphaneleri olarak açık yazılmış hâliyle tutar. Okumalar `get_unchecked`, yazmalar ham işaretçilerle yapılır; sınır denetimleri ve panik kodları dışarıda kalır. L2 motoru tekrar geçmişini sabit bir tamponda, yalnız son taş alma ya da piyon hamlesinden beri tutar (en fazla 151 konum).

| Dışa aktarılan | L1 | L2 |
|---|---|---|
| `n()` | yeni oyun | yeni oyun |
| `b(i)` | `i` hücresini oku: tahta 0–119, sıra 9'da | aynı, sıra 129'da |
| `c()` | sırası gelen oyuncu şahtaysa 1 | aynı |
| `z(k)` | – | `z(0)` yarım hamle sayacı, `z(1)` tekrar sayısı |
| `m(nereden,nereye,terfi)` | 0 yasa dışı, 1 oyun sürüyor, 2 mat, 3 pat | ayrıca 4 ölü pozisyon, 5 beşli tekrar, 6 75 hamle kuralı |

Kareler 0x88 numaraları (sıra * 16 + sütun): `e2` 20, `e4` 52. Terfi: 3 vezir, 4 at, 5 kale, 6 fil. Tahta hücreleri yukarıdaki taş kodlarını kullanır, Siyah + 8. Örnek kod yukarıda.

Terminalde oynamak: `node wasm/shell.cjs wasm/l2.wasm`.
Derlemek: `rustup target add wasm32-unknown-unknown`, sonra `wasm/build.sh`.

**Wasm boyutları.** rustc 1.97.0 ve 1.97.0 kaynaklarından derlenmiş bir `core` ile ölçüldü (`RUSTC_BOOTSTRAP=1 SYSROOT=<dizin> wasm/build.sh`). Resmi hazır hedef birkaç bayt farklı sonuç verebilir. `wasm-opt` kullanılmadı.

**Asıl ölçü neden kaynak.** `.wasm` baytlarında Rust'tan geldiklerini gösteren bir şey yok (semboller ve producers bölümü çıkarıldı); aynı motor C ya da Zig'den de derlenebilir. İddia `.rs` dosyalarında.

## Logo

`logo.html`, 173 baytlık HTML ile logo: bir R'nin çevresinde dişli bir halka; Rust logosuna saygı olarak sıfırdan çizildi.

Rust ve Rust logosu Rust Foundation'ın ticari markalarıdır. Bu proje Rust Project ya da Rust Foundation ile bağlantılı değildir ve onların onayını taşımaz.

## Lisans

MIT (bkz. `LICENSE`). `test/ref/` içindeki dosyalar FideLite'tan gelir (MIT).
