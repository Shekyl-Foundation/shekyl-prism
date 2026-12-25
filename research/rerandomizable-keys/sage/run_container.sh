#!/bin/sh
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
#
# Run one step of the Sage reference in the Sage image the repository
# pins (scripts/sage/run_container.sh), by digest, and keep its log and
# provenance under research/rerandomizable-keys/target/<run>/ even if
# the invoking client disconnects.
#
#   sage/run_container.sh RUN STEP [WORKERS]
#
# STEP is one of:
#   toy          the toy-prime tests (toy.py)
#   keys         write vectors/keys.tsv
#   refusals     write vectors/refusals.tsv
#   checks       the five-set tests on full points
#   vectors      write vectors/<set>.tsv, 6 tweaks a key
#   agree-N      N tweaks a key into target/<run>/walks/<set>.tsv
set -eu
run=${1:?usage: run_container.sh RUN STEP [WORKERS]}
step=${2:?usage: run_container.sh RUN STEP [WORKERS]}
workers=${3:-1}
case "$run" in *[!a-zA-Z0-9_-]*|'') echo 'invalid run name' >&2; exit 2;; esac
case "$workers" in *[!0-9]*|'') echo 'invalid worker count' >&2; exit 2;; esac
root=$(CDPATH= cd -- "$(dirname "$0")/../../.." && pwd)
here=research/rerandomizable-keys
image=sagemath/sagemath@sha256:4f5589eb6c565949a006f8665de2876b8414410daf5ac554f4434a15d4f3d528
case "$step" in
    toy) command="toy.py $workers";;
    keys) command="agree.py keys";;
    refusals) command="agree.py refusals";;
    checks) command="agree.py checks $workers";;
    vectors) command="agree.py walks 6 ../vectors $workers";;
    agree-*)
        count=${step#agree-}
        case "$count" in *[!0-9]*|'') echo 'invalid count' >&2; exit 2;; esac
        command="agree.py walks $count ../target/$run/walks $workers";;
    *) echo 'unknown step' >&2; exit 2;;
esac
mkdir -p "$root/$here/target"
mkdir "$root/$here/target/$run"
(
    cd "$root"
    git rev-parse HEAD
    printf '%s\n' "$image"
    printf 'step %s, workers %s\n' "$step" "$workers"
    sha256sum "$here"/sage/*.py scripts/challenge_scalar.py
) > "$root/$here/target/$run/provenance.txt"
exec docker run --rm --cpus="$workers" --user "$(id -u):$(id -g)" --entrypoint /bin/sh \
    -e HOME=/tmp -e PYTHONUNBUFFERED=1 -e "RERAND_RUN=$run" -e "RERAND_COMMAND=$command" \
    -v "$root:/workspace" -w "/workspace/$here/sage" "$image" \
    -c 'sage -python $RERAND_COMMAND > "../target/$RERAND_RUN/run.log" 2>&1; status=$?; printf "%s\n" "$status" > "../target/$RERAND_RUN/status"; exit "$status"'
