#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""Memcheck with the secret values marked undefined (x86-64): part 4.

For each process the probe prints where its secret values are; vgdb
marks every byte of them undefined and reads the V bits back to prove
it; the probe then runs. A branch or an address that depends on a
marked value is a Memcheck error, and each is classed from its stack,
inline frames included:

  exit-verdict  inside `fixed::exit_verdict`: the verdict (SPEC.md B.9, W3).
  exit-row8     inside `fixed::exit_row_8`: row 8's exit and everything
                under it, the verifier's search on the derived key.
  startup       before the probe's `main`: the C library and the Rust
                runtime starting, in a static binary. Nothing is marked yet.
  harness       in the probe, outside the region.
  FINDING       anything else in a fixed mode or a `prim` mode.
  variable      any error of the `variable` mode, which is part 2's walk
                and branches on the tweak by design. They are listed by
                site: the map from B.9's rows to the code.

The run counts only if both leaky controls are flagged at every set and
the `variable` mode is flagged at every set.

Usage: run_memcheck.py BINARY CASES.tsv OUTDIR JOBS WHAT[,WHAT]
  WHAT: baseline, prims, controls, fixed-off, fixed-variable, variable

`baseline` is one `fixed-off` process a set with nothing marked: what it
reports is what a process reports of itself, and no error of it may be
inside a region.
"""
import json
import re
import subprocess
import sys
import tempfile
import threading
import xml.etree.ElementTree as ET
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

SETS = ["p248", "p324", "p376", "p500", "p664"]
PRIMS = ["mul", "square", "invert", "sqrt", "is_square", "is_zero", "equals", "select",
         "cond_swap", "cond_negate", "encode", "less", "add_sub_negate"]
PRIM_VALUES = 20


def one(binary, mode, name, key, case):
    unmarked = mode == "baseline"
    mode = "fixed-off" if unmarked else mode
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        prefix = f"--vgdb-prefix={tmp}/vgdb"
        xml = tmp / "out.xml"
        resume = tmp / "resume"
        cmd = ["valgrind", "--tool=memcheck", "--vgdb-poll=1000", prefix, "--xml=yes",
               f"--xml-file={xml}", "--num-callers=60", "--read-inline-info=yes",
               "--track-origins=no", "--error-limit=no", str(binary), mode, name, str(key), case, str(resume)]
        with subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True) as proc:
            try:
                regions = []
                # A plain readline under a watchdog: a select on the pipe
                # would not see a line the reader has already buffered.
                watchdog = threading.Timer(300, proc.kill)
                watchdog.start()
                while True:
                    line = proc.stdout.readline()
                    if not line:
                        raise RuntimeError("the probe did not announce its regions")
                    line = line.strip()
                    if line == "READY":
                        break
                    m = re.fullmatch(r"REGION (0x[0-9a-f]+) (\d+)", line)
                    if not m:
                        raise RuntimeError(f"unexpected line {line!r}")
                    regions.append((m[1], int(m[2])))
                watchdog.cancel()
                if not regions:
                    raise RuntimeError("no region")
                mon = ["vgdb", prefix, f"--pid={proc.pid}", "--cmd-time-out=60", "--max-invoke-ms=0"]
                marked = 0
                for address, length in [] if unmarked else regions:
                    r = subprocess.run([*mon, "-c", f"make_memory undefined {address} {length}",
                                        "-c", f"get_vbits {address} {length}"],
                                       capture_output=True, text=True, timeout=120)
                    if r.returncode or "".join(r.stdout.split()).lower() != "ff" * length:
                        raise RuntimeError(f"marking failed: {r.stdout[-200:]} {r.stderr[-300:]}")
                    marked += length
                resume.touch()
                proc.communicate(timeout=3600)
            finally:
                if proc.poll() is None:
                    proc.kill()
                    proc.communicate()
        if proc.returncode != 0:
            raise RuntimeError(f"probe exit {proc.returncode}: {mode} {name} {key} {case}")
        root = ET.parse(xml).getroot()
    errors = []
    for err in root.iter("error"):
        frames = [{"fn": f.findtext("fn") or "?", "file": f.findtext("file") or "",
                   "line": f.findtext("line") or ""}
                  for f in err.find("stack").iter("frame")]
        errors.append({"kind": err.findtext("kind"), "frames": frames})
    return {"marked": marked, "errors": errors}


def classify(mode, err):
    fns = [f["fn"] for f in err["frames"]]
    if mode == "variable":
        return "variable"
    if any("exit_verdict" in fn for fn in fns):
        return "exit-verdict"
    if any("exit_row_8" in fn for fn in fns):
        return "exit-row8"
    if mode.startswith("control"):
        return "control"
    if mode == "baseline" and any("region_" in fn for fn in fns):
        return "BASELINE-IN-REGION"
    if not any("ct_probe" in fn for fn in fns):
        return "startup"
    if not any("region_" in fn for fn in fns):
        return "harness"
    return "FINDING"


OURS = ("walk.rs", "xonly.rs", "order.rs", "stream.rs", "mod.rs", "field.rs", "ct_probe.rs")


def site(err, depth=1):
    """The innermost frames in this crate's sources, or the top frame."""
    top = err["frames"][0]
    ours = [f for f in err["frames"] if f["file"] in OURS]
    if not ours:
        return f"{top['fn']} {top['file']}:{top['line']}"
    shown = ours[:depth]
    if top is not ours[0]:
        shown = [top] + shown
    return " < ".join(f"{short(f['fn'])} {f['file']}:{f['line']}" for f in shown)


def short(fn):
    fn = re.sub(r"<[^<>]*>", "", fn)
    fn = re.sub(r"<[^<>]*>", "", fn)
    return fn.split("::")[-1] if "::" in fn else fn


def main():
    binary, cases, outdir = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
    jobs, what = int(sys.argv[4]), sys.argv[5].split(",")
    outdir.mkdir(parents=True, exist_ok=True)
    rows = [l.split("\t")[:3] for l in cases.read_text().splitlines() if l and not l.startswith("#")]
    tasks = []
    for w in what:
        if w == "prims":
            tasks += [(f"prim-{op}", name, 0, f"v{v}") for name in SETS for op in PRIMS for v in range(PRIM_VALUES)]
        elif w == "baseline":
            tasks += [("baseline", name, 0, "t0") for name in SETS]
        elif w == "controls":
            tasks += [(mode, name, 0, "1") for name in SETS for mode in ("control-branch", "control-index")]
        else:
            # A walk mode with no walk at a set would report nothing and
            # pass: refuse it.
            missing = [name for name in SETS if not any(r[0] == name for r in rows)]
            if missing:
                raise SystemExit(f"{cases}: no walk at {missing} for mode {w}")
            tasks += [(w, name, key, case) for name, key, case in rows]
    results = {}

    def work(t):
        return t, one(binary, *t)

    done = 0
    with ThreadPoolExecutor(jobs) as pool:
        for t, res in pool.map(work, tasks):
            mode = t[0]
            results[" ".join(map(str, t))] = {
                "marked": res["marked"],
                "errors": [dict(kind=e["kind"], cls=classify(mode, e), site=site(e, 3 if mode == "variable" else 2),
                                frames=e["frames"][:12]) for e in res["errors"]]}
            done += 1
            if done % 500 == 0:
                print(f"... {done} of {len(tasks)}", flush=True)
    tag = "_".join(what)
    (outdir / f"memcheck_{tag}.json").write_text(json.dumps(results, indent=0))

    ok = True
    runs, summary, flagged = {}, {}, {}
    for key, res in results.items():
        mode, name = key.split()[:2]
        runs[(name, mode)] = runs.get((name, mode), 0) + 1
        kinds = {(e["cls"], e["kind"], e["site"]) for e in res["errors"]}
        for k in kinds:
            summary[(name, mode, *k)] = summary.get((name, mode, *k), 0) + 1
        if mode == "control-branch":
            flagged[(name, mode)] = any(e["kind"] == "UninitCondition" and "control_branch" in e["site"] for e in res["errors"])
        elif mode == "control-index":
            flagged[(name, mode)] = any(e["kind"] == "UninitValue" and "control_index" in e["site"] for e in res["errors"])
        elif mode == "variable":
            # Every process has errors of the start-up and of the harness:
            # only an error with the watched region on its stack counts.
            flagged[(name, mode)] = flagged.get((name, mode), True) and any(
                e["kind"] in ("UninitCondition", "UninitValue") and any("region_" in f["fn"] for f in e["frames"])
                for e in res["errors"])
    for (name, mode), n in sorted(runs.items()):
        print(f"processes {name} {mode}: {n}")
    for k, n in sorted(summary.items()):
        print(f"{k[0]} {k[1]:16} {k[2]:12} {k[3]:16} {n:5} processes  {k[4]}")
    for (name, mode), hit in sorted(flagged.items()):
        print(f"must be flagged: {name} {mode}: {'flagged' if hit else 'MISSED'}")
        ok &= hit
    if any(k[2] == "BASELINE-IN-REGION" for k in summary):
        print("an unmarked process reported an error inside a region: fix the harness")
        ok = False
    findings = sum(n for k, n in summary.items() if k[2] == "FINDING")
    print("findings (processes x sites):", findings)
    print("the controls and the variable mode in this call:", "all flagged" if ok else "A CONTROL WAS MISSED: fix the harness")
    return 0 if ok else 1


sys.exit(main())
