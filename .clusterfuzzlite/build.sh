#!/bin/bash -eu

cd "$SRC/radixty"

cargo fuzz build -O --debug-assertions

for target in encode decode; do
  cp "fuzz/target/x86_64-unknown-linux-gnu/release/$target" "$OUT/"
  zip -j "$OUT/${target}_seed_corpus.zip" "fuzz/corpus/$target"/*
done
