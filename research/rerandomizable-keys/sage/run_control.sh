#!/bin/sh
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

# One run of section F's positive control: the mover in the pinned Sage
# image, the judge on the host, joined by two named pipes.
#
#     run_control.sh SET VECTOR TWEAK KIND DERIVED [STEPS]
#
# The five arguments are a line of ../vectors/control_plan.tsv. The run's
# folder is ../target/control/VECTOR-TWEAK8, with the mover's log, the
# exit status, the provenance and, for a whole run, result.tsv and
# steps.tsv. The judge must be built first: cargo build --release in
# ../rust. It runs on the host because a program built there does not
# load in the image; the mover reaches it through the pipes and shares
# no code with it.
set -eu
set_name=$1
vector=$2
tweak=$3
kind=$4
derived=$5
steps=${6:-}
for word in "$set_name" "$vector" "$tweak" "$kind" "$derived" "$steps"; do
    case "$word" in *[!a-zA-Z0-9_]*) echo 'invalid argument' >&2; exit 2;; esac
done
root=$(CDPATH= cd -- "$(dirname "$0")/../../.." && pwd)
here=research/rerandomizable-keys
image=sagemath/sagemath@sha256:4f5589eb6c565949a006f8665de2876b8414410daf5ac554f4434a15d4f3d528
judge="$root/$here/rust/target/release/judge"
[ -x "$judge" ] || { echo 'build the judge first: cargo build --release in rust/' >&2; exit 2; }
name="$vector-$(printf '%s' "$tweak" | cut -c1-8)"
[ -z "$steps" ] || name="$name-first-$steps"
folder="$root/$here/target/control/$name"
mkdir -p "$root/$here/target/control"
mkdir "$folder"
(
    cd "$root"
    git rev-parse HEAD
    printf '%s\n' "$image"
    printf 'run %s %s %s %s %s %s\n' "$set_name" "$vector" "$tweak" "$kind" "$derived" "$steps"
    sha256sum "$here"/sage/control.py "$here"/sage/walk.py scripts/challenge_scalar.py "$judge"
) > "$folder/provenance.txt"
mkfifo "$folder/to_judge" "$folder/from_judge"
"$judge" "$set_name" < "$folder/to_judge" > "$folder/from_judge" &
judge_pid=$!
inside="/workspace/$here/target/control/$name"
status=0
docker run --rm --cpus=1 --user "$(id -u):$(id -g)" --entrypoint /bin/sh \
    -e HOME=/tmp -e PYTHONUNBUFFERED=1 \
    -e "CONTROL_ARGUMENTS=run $set_name $vector $tweak $kind $derived $inside $inside/to_judge $inside/from_judge $steps" \
    -v "$root:/workspace" -w "/workspace/$here/sage" "$image" \
    -c 'sage -python control.py $CONTROL_ARGUMENTS' > "$folder/run.log" 2>&1 || status=$?
printf '%s\n' "$status" > "$folder/status"
kill "$judge_pid" 2>/dev/null || true
wait "$judge_pid" 2>/dev/null || true
rm -f "$folder/to_judge" "$folder/from_judge"
exit "$status"
