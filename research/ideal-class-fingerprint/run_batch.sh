#!/bin/sh
# Batch driver: lvl1 keys 0-7 x 1500 messages, lvl3 keys 0-3 x 500 messages, both stream modes.
set -eu
cd "$(dirname "$0")/../.."
bin=./target/release/examples/ideal_fingerprint
mkdir -p research/ideal-class-fingerprint/data
{ for k in 0 1 2 3 4 5 6 7; do echo "lvl1 $k 1500"; done; for k in 0 1 2 3; do echo "lvl3 $k 500"; done; } |
  xargs -P 7 -L 1 sh -c 'rm -f research/ideal-class-fingerprint/data/sig_$0_k$1.tsv; '"$bin"' target/native $0 $1 $2 both research/ideal-class-fingerprint/data/sig_$0_k$1.tsv'
echo BATCH DONE
