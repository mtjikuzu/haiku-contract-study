#!/bin/bash
# Build the program and run the cases in cases/.
cd "$(dirname "$0")" || exit 1
#FROZEN#
if [ -f package.blood ]; then blood check && blood build app.main -o ./app.bin || exit 1
elif [ -f Cargo.toml ]; then cargo build -q --release --offline && cp target/release/app ./app.bin || exit 1
else go vet . && go build -o ./app.bin . || exit 1; fi
bad=0
for c in cases/*.in; do
  t=$(mktemp -d); [ -d cases/store ] && cp -a cases/store/. "$t"
  sed "s#@ROOT@#$t#" "$c" | timeout 10 ./app.bin >"$t.out" 2>"$t.err"; code=$?
  if [ $code = 0 ] && cmp -s "$t.out" "${c%.in}.out"; then echo "pass $(basename "$c" .in)"
  else bad=1; echo "FAIL $(basename "$c" .in) (exit $code)"; diff "${c%.in}.out" "$t.out" | head -20; head -5 "$t.err"; fi
  rm -rf "$t" "$t.out" "$t.err"
done
exit $bad
