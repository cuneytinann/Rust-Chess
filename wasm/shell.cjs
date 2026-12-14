// Terminal shell for the wasm engines: reads moves from stdin and prints the
// same screen as ../l1.rs or ../l2.rs. The module decides every rule; this
// file only parses input and draws the board.
// Usage: node shell.cjs l1.wasm   or   node shell.cjs l2.wasm
const fs = require('fs');
const x = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2])), {}).exports;
const L2 = 'z' in x; // only the L2 engine exports z()
const T = L2 ? 129 : 9; // cell that holds the side to move
x.n();
let z = '';
const draw = () => {
  const t = x.b(T);
  let o = '\x1b[2J\x1b[H\n\n   ' + (z || (x.c() ? 'C!' : ''));
  if (L2) o += '   M=' + x.z(0) + '   R=' + x.z(1);
  o += '\n\n   ';
  for (let w = 0; w < 64; w++) {
    const d = (w + (w & 56)) ^ (7 << (4 - t / 2));
    o += '-PKQNRB..pkqnrb'[x.b(d)] + ' ';
    if (w % 8 > 6) o += ((d >> 4) + 1) + '\n   ';
  }
  console.log(o + (t ? 'h g f e d c b a' : 'a b c d e f g h') + '\n');
};
draw();
const rl = require('readline').createInterface({ input: process.stdin });
rl.on('line', line => {
  if (z) return;
  const k = line.toLowerCase() + 'qqqq';
  const q = j => k.charCodeAt(j) + k.charCodeAt(j + 1) * 16 - 881;
  const r = x.m(q(0), q(2), { r: 5, b: 6, n: 4 }[k[4]] || 3);
  if (r > 1) z = [, , x.b(T) ? 'W#' : 'B#', 'SM', 'DP', '5R', '75'][r];
  draw();
  if (z) rl.close();
});
