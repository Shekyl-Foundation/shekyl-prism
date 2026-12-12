#!/bin/sh
# Fresh replication batch: message indices from 100000, lvl1 keys 0-7 x 1000, lvl3 keys 0-3 x 400, both modes.
set -eu
cd "$(dirname "$0")/../.."
bin=./target/release/examples/ideal_fingerprint
{ for k in 0 1 2 3 4 5 6 7; do echo "lvl1 $k 1000"; done; for k in 0 1 2 3; do echo "lvl3 $k 400"; done; } |
  FP_START=100000 xargs -P 7 -L 1 sh -c 'rm -f research/ideal-class-fingerprint/data_rep/sig_$0_k$1.tsv; '"$bin"' target/native $0 $1 $2 both research/ideal-class-fingerprint/data_rep/sig_$0_k$1.tsv'
echo REP DONE
