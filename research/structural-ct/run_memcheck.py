#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""Memcheck secret-taint run of the structural-ct probe (x86-64).

For each case the probe prints its secret buffer; vgdb marks every byte
undefined (and reads the V bits back to prove it); the probe then runs.
Every Memcheck error is classified from its stack (inline frames included):

  exit-admit   inside `SecretBit::declassify` / `SecretInt::declassify`
               called from `GuardedIdeal::admit`: the documented admission
               verdict (SIGNER_SPEC 2.1.3), expected once per process.
  harness      the probe's own `if let Some(key)` on that verdict.
  FINDING      a secret-dependent branch or address inside admit/intersection.
  FINDING-decode  one inside prism-int code inlined into the probe's own
               decoding of the buffer (not in admit/intersection).

The run is void unless both leaky controls are flagged: `control-branch`
(UninitCondition in control_branch) and `control-index` (UninitValue in
control_index), for every set.
Usage: run_memcheck.py BINARY CASEDIR OUTDIR [JOBS]
"""
import json
import re
import select
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

SETS = ["p248", "p324", "p376", "p500", "p664"]
WIDTH = {"p248": 11, "p324": 14, "p376": 16, "p500": 21, "p664": 27}


def one(binary, mode, name, casefile, index):
    expected = 27 * (8 * WIDTH[name] + 1)
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        prefix = f"--vgdb-prefix={tmp}/vgdb"
        xml = tmp / "out.xml"
        resume = tmp / "resume"
        cmd = ["valgrind", "--tool=memcheck", "--vgdb-poll=1000", prefix, "--xml=yes",
               f"--xml-file={xml}", "--num-callers=50", "--read-inline-info=yes",
               "--track-origins=no", str(binary), mode, name, str(casefile), f"{index:06d}", str(resume)]
        with subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True) as proc:
            try:
                if not select.select([proc.stdout], [], [], 120)[0]:
                    raise RuntimeError("probe did not announce its buffer")
                ready = proc.stdout.readline().strip()
                m = re.fullmatch(r"(0x[0-9a-f]+) (\d+)", ready)
                if not m or int(m[2]) != expected:
                    raise RuntimeError(f"unexpected buffer {ready!r}")
                mon = ["vgdb", prefix, f"--pid={proc.pid}", "--cmd-time-out=30", "--max-invoke-ms=0"]
                r = subprocess.run([*mon, "-c", f"make_memory undefined {m[1]} {expected}",
                                    "-c", f"get_vbits {m[1]} {expected}"],
                                   capture_output=True, text=True, timeout=60)
                if r.returncode or "".join(r.stdout.split()).lower() != "ff" * expected:
                    raise RuntimeError(f"marking failed: {r.stderr[-300:]}")
                resume.touch()
                proc.communicate(timeout=1800)
            finally:
                if proc.poll() is None:
                    proc.kill()
                    proc.communicate()
        if proc.returncode != 0:
            raise RuntimeError(f"probe exit {proc.returncode}")
        root = ET.parse(xml).getroot()
    errors = []
    for err in root.iter("error"):
        frames = [{"fn": f.findtext("fn") or "?", "file": f.findtext("file") or "",
                   "line": f.findtext("line") or "", "ip": f.findtext("ip")}
                  for f in err.find("stack").iter("frame")]
        errors.append({"kind": err.findtext("kind"), "count": 1, "frames": frames})
    return errors


def classify(err):
    fns = [f["fn"] for f in err["frames"]]
    in_lib = [f for f in err["frames"] if "GuardedIdeal" in f["fn"]
              and ("admit" in f["fn"] or "intersection" in f["fn"])]
    if any("admit" in f["fn"] and f["file"] == "mod.rs" and f["line"] == "235" for f in in_lib):
        return "exit-admit"
    if in_lib:
        return "FINDING"
    top = err["frames"][0]
    if top["file"] == "main.rs":
        return "harness"
    if any(f["fn"].startswith(("read<", "decode<")) or "structural_ct::decode" in f["fn"] for f in err["frames"]):
        return "FINDING-decode"
    return "FINDING"


def site(err):
    for f in err["frames"]:
        if f["file"] and not f["file"].startswith("/rustc"):
            return f"{f['fn']} {f['file']}:{f['line']}"
    return err["frames"][0]["fn"]


def main():
    binary, casedir, outdir = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
    jobs = int(sys.argv[4]) if len(sys.argv) > 4 else 6
    outdir.mkdir(parents=True, exist_ok=True)
    tasks = []
    for name in SETS:
        tasks.append(("control-branch", name, "-", 0))
        tasks.append(("control-index", name, "-", 1))
        for kind in ("corpus", "trace"):
            f = casedir / f"{kind}_{name}.tsv"
            for i, line in enumerate(f.read_text().splitlines()):
                for mode in ("admit", "inter"):
                    tasks.append((mode, name, f, i))
    results = {}

    def work(t):
        mode, name, f, i = t
        return t, one(binary, mode, name, f if f != "-" else "-", i)

    with ThreadPoolExecutor(jobs) as pool:
        for (mode, name, f, i), errs in pool.map(work, tasks):
            key = f"{mode} {name} {Path(str(f)).name} {i}"
            results[key] = [dict(e, cls=classify(e), site=site(e)) for e in errs]
    (outdir / "memcheck.json").write_text(json.dumps(results, indent=1))
    controls_ok = True
    summary = {}
    for key, errs in results.items():
        mode, name = key.split()[:2]
        if mode == "control-branch":
            hit = any(e["kind"] == "UninitCondition" and "control_branch" in e["site"] for e in errs)
            controls_ok &= hit
            print(f"control {key}: {'flagged' if hit else 'MISSED'}")
            continue
        if mode == "control-index":
            hit = any(e["kind"] == "UninitValue" and "control_index" in e["site"] for e in errs)
            controls_ok &= hit
            print(f"control {key}: {'flagged' if hit else 'MISSED'}")
            continue
        for e in errs:
            k = (name, mode, e["cls"], e["kind"], e["site"])
            summary[k] = summary.get(k, 0) + 1
    runs = {}
    for key in results:
        mode, name = key.split()[:2]
        runs[(name, mode)] = runs.get((name, mode), 0) + 1
    print("processes per set and mode:", {f"{a} {b}": n for (a, b), n in sorted(runs.items())})
    for k, n in sorted(summary.items()):
        print(f"{k[0]} {k[1]:7} {k[2]:10} {k[3]:16} {n:4} processes  {k[4]}")
    findings = sum(n for k, n in summary.items() if k[2].startswith("FINDING"))
    print("controls:", "all flagged" if controls_ok else "VOID: a control was missed")
    print("findings:", findings)
    return 0 if controls_ok and findings == 0 else 1


sys.exit(main())
