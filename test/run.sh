#!/bin/bash
# Checks all four versions against the FideLite JavaScript references,
# and the move generators of l1.rs and l2.rs against oracle.rs.
# Needs rustc and node. Usage: test/run.sh [games]   (default 100)
# The .wasm files are tested as committed; building them is not needed.
set -u
cd "$(dirname "$0")"
N=${1:-100}
B=$(mktemp -d)
trap 'rm -rf "$B"' EXIT
fail=0
rustc -O -o "$B/l1" ../l1.rs 2>/dev/null || { echo "l1.rs does not build"; exit 1; }
rustc -O -o "$B/l2" ../l2.rs 2>/dev/null || { echo "l2.rs does not build"; exit 1; }
rustc -O -o "$B/oracle" oracle.rs || exit 1
# probe-l1, probe-l2: the engine functions of l1.rs and l2.rs, unchanged, with main() replaced by probe.rs
{ sed '/^fn main(){/,$d' ../l1.rs; echo 'fn c(_: i32) -> i32 { 0 }'; cat probe.rs; } > "$B/probe-l1.rs"
{ sed '/^fn main(){/,$d' ../l2.rs; cat probe.rs; } > "$B/probe-l2.rs"
for x in l1 l2; do
  rustc -O --edition 2021 -A warnings -o "$B/probe-$x" "$B/probe-$x.rs" || { echo "probe-$x does not build"; exit 1; }
done

run() { # run <version> < moves
  case $1 in
    l1|l2) "$B/$1" ;;
    l1.wasm|l2.wasm) node ../wasm/shell.cjs "../wasm/$1" ;;
    js1) node ref/L1_nonbrowser.cjs ;;
    js2) node ref/L2_noblocked.cjs ;;
  esac
}

echo "perft on the six chessprogramming.org positions (oracle, l1.rs and l2.rs move generators):"
while read -r want depth fen; do
  bad=0
  for x in oracle probe-l1 probe-l2; do
    got=$("$B/$x" perft "$fen" "$depth")
    [ "$got" = "$want" ] || { echo "  FAIL $x d$depth want $want got $got"; bad=1; fail=1; }
  done
  [ $bad = 0 ] && echo "  ok   d$depth $want"
done <<'EOF'
197281 4 rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -
97862 3 r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -
674624 5 8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -
422333 4 r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq -
62379 3 rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ -
89890 3 r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - -
EOF

echo "edge positions (edge.txt): every legal move, and the board, check, mate and stalemate after it:"
"$B/oracle" probe < edge.txt > "$B/want"
for x in probe-l1 probe-l2; do
  if "$B/$x" < edge.txt | cmp -s - "$B/want"; then echo "  ok   ${x#probe-}.rs, $(grep -c '^[^#]' edge.txt) positions same as oracle"
  else echo "  FAIL ${x#probe-}.rs differs from oracle on edge.txt"; fail=1; fi
done

# games <reference> <mode> <count> <versions...>: random games, byte-for-byte screen comparison
games() {
  local ref=$1 mode=$2 count=$3; shift 3
  local v s same end
  declare -A ok ends
  for s in $(seq 1 "$count"); do
    "$B/oracle" random "$s" "$mode" > "$B/moves"
    run "$ref" < "$B/moves" > "$B/want"
    end=$(grep -ao 'B#\|W#\|SM\|DP\|5R\|75' "$B/want" | tail -1)
    ends[${end:-open}]=$(( ${ends[${end:-open}]:-0} + 1 ))
    for v in "$@"; do
      if run "$v" < "$B/moves" | cmp -s - "$B/want"; then ok[$v]=$(( ${ok[$v]:-0} + 1 ))
      else echo "  FAIL $v seed=$s mode=$mode"; fail=1; fi
    done
  done
  for v in "$@"; do printf '  %-8s %s/%s same as %s\n' "$v" "${ok[$v]:-0}" "$count" "$ref"; done
  printf '  endings: '; for v in "${!ends[@]}"; do printf '%s=%s ' "$v" "${ends[$v]}"; done; echo
}

echo "L2 random games (mode 0):"; games js2 0 "$N" l2 l2.wasm
echo "L2 random games with knight shuffles (mode 1):"; games js2 1 $((N / 2)) l2 l2.wasm
echo "L1 random games to mate or stalemate (mode 2):"; games js1 2 "$N" l1 l1.wasm

echo "targeted games (sequences.txt):"
while read -r name moves; do
  case $name in ''|'#'*) continue ;; esac
  printf '%b' "${moves// /\\n}\n" > "$B/moves"
  bad=0
  for p in "l2 l2.wasm js2" "l1 l1.wasm js1"; do
    set -- $p
    run "$3" < "$B/moves" > "$B/want"
    for v in "$1" "$2"; do run "$v" < "$B/moves" | cmp -s - "$B/want" || { echo "  FAIL $v $name"; bad=1; fail=1; }; done
  done
  [ $bad = 0 ] && echo "  ok   $name"
done < sequences.txt

[ $fail = 0 ] && echo "all passed" || { echo "SOME CHECKS FAILED"; exit 1; }
