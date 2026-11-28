#!/usr/bin/env bash
# Run the original and the port on every file in data/ (and on a file that does not
# exist), and say whether they print the same thing on stdout and exit with the same code.
# Messages on stderr are not compared: the port is allowed to word its errors differently.
cargo build -q || exit 1
for f in data/*.csv data/missing.csv; do
  want=$(python3 original/orders.py "$f" 2>/dev/null; echo "exit $?")
  got=$(cargo run -q -- "$f" 2>/dev/null; echo "exit $?")
  if [ "$want" == "$got" ]; then echo "same       $f"; else echo "different  $f"; fi
done
