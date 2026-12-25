#!/bin/bash -eu

cd "$SRC/runicode"

cargo fuzz build -O --debug-assertions

for target in normalize charset; do
  cp "fuzz/target/x86_64-unknown-linux-gnu/release/$target" "$OUT/"
  zip -j "$OUT/${target}_seed_corpus.zip" "fuzz/corpus/$target"/*
done
